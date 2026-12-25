param(
    [string]$Instalador = "$PSScriptRoot\..\entregas\M5\aero-M5-v0.2.0-instalador.exe",
    [string]$ExeAntigo = "$PSScriptRoot\..\entregas\M4\aero-M4-v0.1.0.exe",
    [string]$OutJson = "$PSScriptRoot\..\docs\teste-instalador-m5-dados.json"
)
# Instala o Aero em pasta de teste (por usuário, silencioso), abre e fecha, testa a
# atualização local verificada (recusa e aceite) e desinstala conferindo a limpeza.
$ErrorActionPreference = "Stop"
$repo = Resolve-Path "$PSScriptRoot\.."
$work = Join-Path $repo "tmp-bench\m5-inst"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
New-Item -ItemType Directory -Force $work | Out-Null
$dir = Join-Path $work "Aero instalado"
$r = [ordered]@{}
$uninstKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{6C1D2B7E-4F3A-4D8B-9A1E-AE20B0A5E001}_is1"
$menu = Join-Path ([Environment]::GetFolderPath("Programs")) "Aero.lnk"

# 1) Instalação silenciosa por usuário
$sw = [Diagnostics.Stopwatch]::StartNew()
$p = Start-Process $Instalador -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /DIR=`"$dir`" /LOG=`"$work\instalar.log`"" -PassThru -Wait
$r.instalar_codigo = $p.ExitCode
$r.instalar_ms = $sw.ElapsedMilliseconds
$exe = Join-Path $dir "aero.exe"
$r.exe_instalado = Test-Path $exe
$r.versao_instalada = if (Test-Path $exe) { (Get-Item $exe).VersionInfo.ProductVersion } else { $null }
$r.desinstalador_registrado_hkcu = Test-Path $uninstKey
$r.atalho_menu_iniciar = Test-Path $menu
$r.servicos_aero = @(Get-Service | Where-Object { $_.Name -like "*aero*" -or $_.DisplayName -like "*Aero*" }).Count
$r.tarefas_agendadas_aero = @(Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object { $_.TaskName -like "*Aero*" }).Count

# 2) Abre o Aero instalado e fecha sozinho
$prof = Join-Path $work "perfil"
$ready = Join-Path $work "pronto.txt"
$p = Start-Process $exe -ArgumentList "--user-data-dir `"$prof`" --bench-ready-file `"$ready`" --auto-close-ms 1500" -PassThru
$p.WaitForExit(40000) | Out-Null
$r.abriu_pronto_ms = if (Test-Path $ready) { [int](Get-Content $ready) } else { $null }
$r.fechou_codigo = $p.ExitCode
Start-Sleep 2
$r.processos_aero_apos_fechar = @(Get-Process aero -ErrorAction SilentlyContinue).Count

# 2b) O M5 apaga, ao abrir, o aero.old.exe deixado por uma troca anterior
Set-Content -Path (Join-Path $dir "aero.old.exe") -Value "sobra" -Encoding ascii
$p = Start-Process $exe -ArgumentList "--user-data-dir `"$prof`" --auto-close-ms 1200" -PassThru
$p.WaitForExit(40000) | Out-Null
Start-Sleep 2
$r.antigo_limpo_na_abertura = -not (Test-Path (Join-Path $dir "aero.old.exe"))

# 3) Atualização local: sem .sha256 (recusa), hash errado (recusa), hash certo (aceita)
$pkg = Join-Path $work "pacote\aero-teste.exe"
New-Item -ItemType Directory -Force (Split-Path $pkg) | Out-Null
Copy-Item $ExeAntigo $pkg
$hashAntes = (Get-FileHash $exe -Algorithm SHA256).Hash
function Aplicar() {
    $o = Join-Path $work "upd-$([guid]::NewGuid().ToString('N')).txt"
    $pp = Start-Process $exe -ArgumentList "--aplicar-atualizacao `"$pkg`"" -PassThru -Wait -RedirectStandardOutput $o
    return @{ codigo = $pp.ExitCode; saida = (Get-Content $o -Raw -Encoding UTF8).Trim() }
}
$a = Aplicar
$r.upd_sem_hash = $a
$r.upd_sem_hash_exe_intacto = ((Get-FileHash $exe -Algorithm SHA256).Hash -eq $hashAntes)
Set-Content -Path "$pkg.sha256" -Value ("0" * 64) -Encoding ascii
$a = Aplicar
$r.upd_hash_errado = $a
$r.upd_hash_errado_exe_intacto = ((Get-FileHash $exe -Algorithm SHA256).Hash -eq $hashAntes)
$hpkg = (Get-FileHash $pkg -Algorithm SHA256).Hash
Set-Content -Path "$pkg.sha256" -Value "$hpkg  aero-teste.exe" -Encoding ascii
$a = Aplicar
$r.upd_hash_certo = $a
$r.upd_exe_trocado = ((Get-FileHash $exe -Algorithm SHA256).Hash -eq $hpkg)
$r.upd_antigo_guardado = Test-Path (Join-Path $dir "aero.old.exe")
# (O pacote de teste é o M4, que não tem a rotina de limpeza; ela é testada no passo 2b.)

# 4) Desinstalação silenciosa (sem /APAGARDADOS: dados do usuário ficam)
$un = Join-Path $dir "unins000.exe"
$p = Start-Process $un -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART" -PassThru -Wait
$r.desinstalar_codigo = $p.ExitCode
Start-Sleep 3
$r.pasta_app_removida = -not (Test-Path $dir)
$r.sobras_na_pasta = if (Test-Path $dir) { @(Get-ChildItem $dir -Recurse | ForEach-Object Name) } else { @() }
$r.desinstalador_removido_hkcu = -not (Test-Path $uninstKey)
$r.atalho_removido = -not (Test-Path $menu)
$r.processos_aero_restantes = @(Get-Process aero -ErrorAction SilentlyContinue).Count

$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText($OutJson, ($r | ConvertTo-Json -Depth 4), $utf8)
$r | ConvertTo-Json -Depth 4
