param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [int]$Repetitions = 3,
    [int]$WaitSeconds = 14,
    [int]$Port = 8766,
    [string]$OutJson = "$PSScriptRoot\..\docs\benchmark-m2-dados.json"
)

$ErrorActionPreference = "Stop"

Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class AeroBenchM2Win {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder sb, int n);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint msg, IntPtr w, IntPtr l);
    public static bool CloseMain(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid) {
                var c = new StringBuilder(128); GetClassNameW(h, c, 128);
                if (c.ToString() == "Window Class") { found = h; return false; }
            }
            return true;
        }, IntPtr.Zero);
        if (found == IntPtr.Zero) return false;
        return PostMessageW(found, 0x0010, IntPtr.Zero, IntPtr.Zero);
    }
}
"@

function Get-ProcessTreePids([int]$RootPid) {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId -ErrorAction SilentlyContinue
    if (-not $all) { return @($RootPid) }
    $result = New-Object System.Collections.Generic.HashSet[int]
    $queue = New-Object System.Collections.Generic.Queue[int]
    $result.Add($RootPid) | Out-Null
    $queue.Enqueue($RootPid)
    while ($queue.Count -gt 0) {
        $curr = $queue.Dequeue()
        foreach ($proc in $all) {
            if ($proc.ParentProcessId -eq $curr -and -not $result.Contains([int]$proc.ProcessId)) {
                $result.Add([int]$proc.ProcessId) | Out-Null
                $queue.Enqueue([int]$proc.ProcessId) | Out-Null
            }
        }
    }
    return @($result)
}

function Measure-Tree([int]$RootPid) {
    $pids = Get-ProcessTreePids -RootPid $RootPid
    $ws = 0.0; $pm = 0.0; $details = @()
    foreach ($p in $pids) {
        try {
            $gp = Get-Process -Id $p -ErrorAction Stop
            $ws += $gp.WorkingSet64 / 1MB
            $pm += $gp.PrivateMemorySize64 / 1MB
            $details += [pscustomobject]@{
                pid = $p
                name = $gp.ProcessName
                ws_mb = [math]::Round($gp.WorkingSet64 / 1MB, 2)
                pm_mb = [math]::Round($gp.PrivateMemorySize64 / 1MB, 2)
            }
        } catch {}
    }
    return [pscustomobject]@{
        count = $details.Count
        ws_mb = [math]::Round($ws, 2)
        pm_mb = [math]::Round($pm, 2)
        processes = $details
    }
}

function Get-Median([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    $n = $sorted.Count
    if ($n -eq 0) { return 0 }
    if ($n % 2 -eq 1) { return [math]::Round($sorted[[int][math]::Floor($n / 2)], 2) }
    return [math]::Round(($sorted[($n / 2) - 1] + $sorted[$n / 2]) / 2.0, 2)
}

$AeroExe = (Resolve-Path $AeroExe).Path
$tmpRoot = Join-Path $env:TEMP "aero-bench-m2"
New-Item -ItemType Directory -Force -Path $tmpRoot | Out-Null

# Página local de teste: 3 rastreadores conhecidos + 2 blocos de anúncio cosméticos.
$siteDir = Join-Path $tmpRoot "site"
New-Item -ItemType Directory -Force -Path $siteDir | Out-Null
$html = @'
<!doctype html><html><head><meta charset="utf-8"><title>Teste M2 Aero</title>
<script src="https://www.google-analytics.com/analytics.js"></script>
<script src="https://www.googletagmanager.com/gtm.js?id=GTM-M2BENCH"></script>
<script src="https://connect.facebook.net/signals/config/123456"></script>
<style>body{font-family:"Segoe UI",sans-serif;margin:32px;background:#f5f5f7;color:#1d1d1f}
.card{background:#fff;border-radius:14px;padding:24px;max-width:720px;margin:0 auto;box-shadow:0 2px 12px rgba(0,0,0,.08)}
h1{font-size:24px;margin:0 0 8px}p{color:#555;margin:0}</style>
</head><body>
<div class="ad-banner" style="width:640px;height:90px;background:#e53935;color:#fff;font-size:24px;line-height:90px;text-align:center;margin:0 auto 16px;">AN&Uacute;NCIO QUE DEVERIA SUMIR (.ad-banner)</div>
<div class="adsbygoogle" style="width:640px;height:90px;background:#8e24aa;color:#fff;font-size:24px;line-height:90px;text-align:center;margin:0 auto 16px;">AN&Uacute;NCIO QUE DEVERIA SUMIR (.adsbygoogle)</div>
<div class="card"><h1>P&aacute;gina de teste M2 &mdash; bloqueio real do Aero</h1>
<p>Se voc&ecirc; v&ecirc; esta p&aacute;gina sem os dois blocos coloridos acima, a filtragem cosm&eacute;tica est&aacute; ativa. Tr&ecirc;s requisi&ccedil;&otilde;es de rastreadores desta p&aacute;gina foram bloqueadas pelo motor adblock embutido.</p></div>
</body></html>
'@
[System.IO.File]::WriteAllText((Join-Path $siteDir "teste.html"), $html, (New-Object System.Text.UTF8Encoding($false)))

$srv = Start-Process -FilePath "python" -ArgumentList @("-m", "http.server", "$Port", "--bind", "127.0.0.1", "--directory", $siteDir) -PassThru -WindowStyle Hidden
Start-Sleep -Milliseconds 1200

function Run-Aero([string]$Kind, [int]$Tabs, [bool]$Suspend) {
    $prof = Join-Path $tmpRoot "prof-$Kind-$([guid]::NewGuid().ToString('N'))"
    New-Item -ItemType Directory -Force -Path $prof | Out-Null
    $ready = Join-Path $tmpRoot "ready-$([guid]::NewGuid().ToString('N')).txt"
    $argList = @("--url", "`"http://127.0.0.1:$Port/teste.html?aba=1`"", "--user-data-dir", "`"$prof`"", "--bench-ready-file", "`"$ready`"")
    for ($k = 2; $k -le $Tabs; $k++) {
        $argList += "--extra-url"
        $argList += "`"http://127.0.0.1:$Port/teste.html?aba=$k`""
    }
    if ($Tabs -gt 1) {
        $argList += "--eager-tabs"
        $argList += "--bench-suspend-sec"
        $argList += "2"
        if (-not $Suspend) { $argList += "--bench-no-suspend" }
    }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $AeroExe -ArgumentList ($argList -join " ") -PassThru
    while (-not (Test-Path $ready) -and $sw.ElapsedMilliseconds -lt 20000 -and -not $proc.HasExited) { Start-Sleep -Milliseconds 50 }
    $openMs = if (Test-Path $ready) { [double](Get-Content $ready -Raw).Trim() } else { -1 }
    $readySeen = Test-Path $ready
    Remove-Item $ready -ErrorAction SilentlyContinue
    Start-Sleep -Seconds $WaitSeconds
    $m = Measure-Tree -RootPid $proc.Id
    $treePids = Get-ProcessTreePids -RootPid $proc.Id
    [AeroBenchM2Win]::CloseMain([uint32]$proc.Id) | Out-Null
    $swClose = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $proc.HasExited -and $swClose.ElapsedMilliseconds -lt 5000) { Start-Sleep -Milliseconds 100; $proc.Refresh() }
    $closeMs = if ($proc.HasExited) { $swClose.ElapsedMilliseconds } else { -1 }
    # O Aero grava dados.json ao fechar; ler só depois do encerramento limpo.
    $blocked = 0
    $history = 0
    $dados = Join-Path $prof "dados.json"
    if (Test-Path $dados) {
        try {
            $j = Get-Content $dados -Raw | ConvertFrom-Json
            if ($j.privacy_stats) { $blocked = ($j.privacy_stats | Measure-Object -Property blocked_trackers -Sum).Sum }
            if ($j.history) { $history = @($j.history).Count }
        } catch {}
    }
    $swTree = [System.Diagnostics.Stopwatch]::StartNew()
    while ($swTree.ElapsedMilliseconds -lt 5000) {
        $anyAlive = $false
        foreach ($tp in $treePids) { if (Get-Process -Id $tp -ErrorAction SilentlyContinue) { $anyAlive = $true; break } }
        if (-not $anyAlive) { break }
        Start-Sleep -Milliseconds 100
    }
    $orphans = 0
    foreach ($tp in $treePids) {
        if (Get-Process -Id $tp -ErrorAction SilentlyContinue) { $orphans++; Stop-Process -Id $tp -Force -ErrorAction SilentlyContinue }
    }
    return [pscustomobject]@{
        cenario = $Kind
        abas = $Tabs
        suspensao = $Suspend
        open_ms = $openMs
        ready_seen = $readySeen
        ws_mb = $m.ws_mb
        pm_mb = $m.pm_mb
        proc_count = $m.count
        close_ms = $closeMs
        orphan_count = $orphans
        blocked_total = [int]$blocked
        history_count = $history
        processes = $m.processes
    }
}

$results = @()
try {
    for ($r = 1; $r -le $Repetitions; $r++) {
        Write-Host "Rodada $r/$Repetitions..."
        $results += Run-Aero "1-aba-ativa" 1 $true
        $results += Run-Aero "10-abas-sem-suspensao" 10 $false
        $results += Run-Aero "10-abas-com-suspensao" 10 $true
    }
} finally {
    try { Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue } catch {}
}

$cenarios = @("1-aba-ativa", "10-abas-sem-suspensao", "10-abas-com-suspensao")
$summary = @()
foreach ($c in $cenarios) {
    $rs = @($results | Where-Object { $_.cenario -eq $c })
    $summary += [pscustomobject]@{
        cenario = $c
        repeticoes = $rs.Count
        abertura_ms_mediana = [math]::Round((Get-Median ([double[]]($rs | ForEach-Object { $_.open_ms }))), 1)
        ws_mb_mediana = [math]::Round((Get-Median ([double[]]($rs | ForEach-Object { $_.ws_mb }))), 2)
        pm_mb_mediana = [math]::Round((Get-Median ([double[]]($rs | ForEach-Object { $_.pm_mb }))), 2)
        processos_mediana = [math]::Round((Get-Median ([double[]]($rs | ForEach-Object { $_.proc_count }))), 1)
        bloqueados_mediana = [math]::Round((Get-Median ([double[]]($rs | ForEach-Object { $_.blocked_total }))), 1)
        historico_mediana = [math]::Round((Get-Median ([double[]]($rs | ForEach-Object { $_.history_count }))), 1)
        orfaos_total = ($rs | Measure-Object -Property orphan_count -Sum).Sum
    }
}

$out = [pscustomobject]@{
    data = (Get-Date).ToString("yyyy-MM-ddTHH:mm:ss")
    maquina = [pscustomobject]@{
        so = [System.Environment]::OSVersion.VersionString
        cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
        ram_gb = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 2)
    }
    pagina_teste = "http://127.0.0.1:$Port/teste.html?aba=N (3 rastreadores + 2 divs .ad-banner/.adsbygoogle)"
    espera_segundos = $WaitSeconds
    resumo = $summary
    rodadas = $results
}
$json = $out | ConvertTo-Json -Depth 8
[System.IO.File]::WriteAllText($OutJson, $json, (New-Object System.Text.UTF8Encoding($false)))

Write-Host ""
$summary | Format-Table -AutoSize | Out-String | Write-Host
Write-Host "JSON salvo em $OutJson"
