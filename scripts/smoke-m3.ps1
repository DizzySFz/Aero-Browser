param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe"
)

$ErrorActionPreference = "Stop"
$repo = (Resolve-Path "$PSScriptRoot\..").Path
$tmp = Join-Path $repo "tmp-bench"
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$py = "python"
$checks = [ordered]@{}

function Count-Orphans([string]$profilePath) {
    $needle = $profilePath.ToLowerInvariant()
    $procs = Get-CimInstance Win32_Process -Filter "Name='aero.exe' OR Name='msedgewebview2.exe'"
    $n = 0
    foreach ($pr in $procs) {
        if ($pr.CommandLine -and $pr.CommandLine.ToLowerInvariant().Contains($needle)) { $n++ }
    }
    return $n
}

function Run-Aero([string]$Exe, [string]$ArgsStr, [int]$WaitMs = 15000) {
    $p = Start-Process -FilePath $Exe -ArgumentList $ArgsStr -PassThru
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $sw.ElapsedMilliseconds -lt $WaitMs) { Start-Sleep -Milliseconds 100; $p.Refresh() }
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; return -1 }
    return $p.ExitCode
}

# ==================== 1) Migracao dados.json -> aero.db ====================
$prof1 = Join-Path $tmp "m3-smoke-migracao"
if (Test-Path $prof1) { Remove-Item $prof1 -Recurse -Force }
New-Item -ItemType Directory -Force -Path $prof1 | Out-Null
$legacy = @{
    next_id = 42
    bookmarks = @(
        @{ id = 1; title = "GitHub"; url = "https://github.com/"; folder = "Favoritos"; color = "#24292F" },
        @{ id = 2; title = "Rust"; url = "https://www.rust-lang.org/"; folder = "Trabalho"; color = "#D95F26" }
    )
    reading_list = @(
        @{ id = 3; title = "Rust Book"; url = "https://doc.rust-lang.org/book/"; excerpt = ""; added_at = "2026-12-23"; read = $false }
    )
    history = @(
        @{ url = "https://github.com/"; title = "GitHub"; visited_at = "2026-12-23"; visit_count = 4 },
        @{ url = "https://example.com/"; title = "Example"; visited_at = "2026-12-23"; visit_count = 1 }
    )
    downloads = @(
        @{ id = 4; filename = "manual.pdf"; url = "https://example.com/manual.pdf"; path = "$env:USERPROFILE\Downloads\manual.pdf"; received_bytes = 100; total_bytes = 100; state = "concluido"; dangerous = $false }
    )
    privacy_stats = @(
        @{ domain = "example.com"; blocked_trackers = 3; last_seen = "2026-12-23" }
    )
    site_permissions = @()
}
[System.IO.File]::WriteAllText((Join-Path $prof1 "dados.json"), ($legacy | ConvertTo-Json -Depth 6), $utf8NoBom)
$ec1 = Run-Aero $AeroExe "--user-data-dir `"$prof1`" --url aero://nova-aba --auto-close-ms 1400"
Start-Sleep -Milliseconds 900
$db1 = Join-Path $prof1 "aero.db"
$summary1 = if (Test-Path $db1) { & $py -X utf8 (Join-Path $repo "scripts\check-m3-db.py") $db1 } else { "{}" }
$parsed1 = $summary1 | ConvertFrom-Json
$checks["migracao_exit_code"] = $ec1
$checks["migracao_db_existe"] = Test-Path $db1
$checks["migracao_backup_existe"] = Test-Path (Join-Path $prof1 "dados.json.migrado")
$checks["migracao_legado_renomeado"] = -not (Test-Path (Join-Path $prof1 "dados.json"))
$checks["migracao_db"] = $parsed1
$checks["migracao_orkfos"] = Count-Orphans $prof1

# ==================== 2) Download real com pasta configurada ====================
$prof2 = Join-Path $tmp "m3-smoke-download"
if (Test-Path $prof2) { Remove-Item $prof2 -Recurse -Force }
New-Item -ItemType Directory -Force -Path $prof2 | Out-Null
$dlDir = Join-Path $prof2 "Downloads"
New-Item -ItemType Directory -Force -Path $dlDir | Out-Null
$httpDir = Join-Path $tmp "m3-http"
if (Test-Path $httpDir) { Remove-Item $httpDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $httpDir | Out-Null
$pyFile = Join-Path $httpDir "arquivo.bin"
& $py -X utf8 -c "open(r'$pyFile','wb').write(bytes(range(256))*4096)"
$srcHash = (Get-FileHash $pyFile -Algorithm SHA256).Hash
$html = '<!doctype html><html><head><meta charset="utf-8"><title>Download Aero M3</title></head><body><h1>Teste de download real</h1><p>Pagina local para disparar download de 1 MB.</p><a id="dl" href="/arquivo.bin" download="teste-aero.bin">baixar</a><script>setTimeout(function(){document.getElementById("dl").click();}, 400);</script></body></html>'
[System.IO.File]::WriteAllText((Join-Path $httpDir "auto.html"), $html, $utf8NoBom)
$cfg = @{
    pasta_downloads = $dlDir
    perguntar_onde_salvar = $false
    limpar_downloads_ao_fechar = $false
}
[System.IO.File]::WriteAllText((Join-Path $prof2 "config.json"), ($cfg | ConvertTo-Json), $utf8NoBom)
$server = Start-Process -FilePath $py -ArgumentList "-m http.server 18765 --bind 127.0.0.1 --directory `"$httpDir`"" -WindowStyle Hidden -PassThru
Start-Sleep -Milliseconds 1200
try {
    $ec2 = Run-Aero $AeroExe "--user-data-dir `"$prof2`" --url http://127.0.0.1:18765/auto.html --auto-close-ms 6000"
} finally {
    try { Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue } catch {}
}
Start-Sleep -Milliseconds 900
$db2 = Join-Path $prof2 "aero.db"
$summary2 = if (Test-Path $db2) { & $py -X utf8 (Join-Path $repo "scripts\check-m3-db.py") $db2 } else { "{}" }
$parsed2 = $summary2 | ConvertFrom-Json
$dlFile = Join-Path $dlDir "teste-aero.bin"
$dlHash = if (Test-Path $dlFile) { (Get-FileHash $dlFile -Algorithm SHA256).Hash } else { "" }
$checks["download_exit_code"] = $ec2
$checks["download_arquivo_existe"] = Test-Path $dlFile
$checks["download_arquivo_bytes"] = if (Test-Path $dlFile) { (Get-Item $dlFile).Length } else { 0 }
$checks["download_hash_igual"] = ($dlHash -eq $srcHash)
$checks["download_db"] = $parsed2
$checks["download_orfos"] = Count-Orphans $prof2

# ==================== 3) Limpar lista de downloads ao fechar ====================
$cfg3 = @{
    pasta_downloads = $dlDir
    perguntar_onde_salvar = $false
    limpar_downloads_ao_fechar = $true
}
[System.IO.File]::WriteAllText((Join-Path $prof2 "config.json"), ($cfg3 | ConvertTo-Json), $utf8NoBom)
$ec3 = Run-Aero $AeroExe "--user-data-dir `"$prof2`" --url aero://nova-aba --auto-close-ms 1400"
Start-Sleep -Milliseconds 900
$summary3 = if (Test-Path $db2) { & $py -X utf8 (Join-Path $repo "scripts\check-m3-db.py") $db2 } else { "{}" }
$parsed3 = $summary3 | ConvertFrom-Json
$checks["limpar_exit_code"] = $ec3
$checks["limpar_downloads_count"] = $parsed3.downloads
$checks["limpar_arquivo_preservado"] = Test-Path $dlFile
$checks["limpar_orfos"] = Count-Orphans $prof2

# ==================== 4) Janela privada nao persiste no perfil ====================
$beforePriv = @(Get-ChildItem $env:TEMP -Directory -Filter "aero-privado-*" -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
$ec4 = Run-Aero $AeroExe "--private --url aero://nova-aba --auto-close-ms 1200"
Start-Sleep -Milliseconds 900
$afterPriv = @(Get-ChildItem $env:TEMP -Directory -Filter "aero-privado-*" -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
$novosPriv = @($afterPriv | Where-Object { $beforePriv -notcontains $_ })
$checks["privada_exit_code"] = $ec4
$checks["privada_perfis_temporarios_novos"] = $novosPriv.Count

$outPath = Join-Path $repo "docs\smoke-m3-dados.json"
$jsonOut = $checks | ConvertTo-Json -Depth 8
[System.IO.File]::WriteAllText($outPath, $jsonOut, $utf8NoBom)
Write-Output $jsonOut
