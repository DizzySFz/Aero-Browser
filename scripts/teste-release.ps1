param(
    [string]$Dist = "$PSScriptRoot\..\dist",
    [string]$OutJson = "$PSScriptRoot\..\docs\teste-release-dados.json",
    [switch]$ApagarDadosTeste
)
# Testes de "pronto para baixar" com os arquivos da release (dist\):
#  1) instalação limpa por usuário em pasta de teste + registro de navegador
#  2) navegação em sites públicos sem login (perfil de teste) + fechamento sem processos
#  3) portátil: extrair, abrir, Perfil ao lado, fechar, apagar pasta
#  4) desinstalação mantendo dados e (com -ApagarDadosTeste) apagando dados
# Os dados reais do usuário em %LOCALAPPDATA%\ProjetoAero são renomeados para backup
# antes do teste de apagar dados e restaurados no final (mesmo se algo falhar).
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path "$PSScriptRoot\..").Path
$Dist = (Resolve-Path $Dist).Path
$work = Join-Path $repo "tmp-bench\teste-release"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
New-Item -ItemType Directory -Force $work | Out-Null
$r = [ordered]@{ data = (Get-Date).ToString("s") }
$setup = Join-Path $Dist "Aero-Setup-x64.exe"
$zip = Join-Path $Dist "Aero-Portable-x64.zip"
$uninstKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{6C1D2B7E-4F3A-4D8B-9A1E-AE20B0A5E001}_is1"
$menu = Join-Path ([Environment]::GetFolderPath("Programs")) "Aero.lnk"
$dados = Join-Path $env:LOCALAPPDATA "ProjetoAero"
$backup = "$dados.backup-teste-release"

Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public static class TR {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder sb, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder sb, int n);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  static IntPtr Find(uint pid){ IntPtr f=IntPtr.Zero; EnumWindows((h,l)=>{ uint p; GetWindowThreadProcessId(h,out p); if(p==pid){ var c=new StringBuilder(128); GetClassNameW(h,c,128); if(c.ToString()=="Window Class"){ f=h; return false; } } return true; }, IntPtr.Zero); return f; }
  public static string Title(uint pid){ var h=Find(pid); if(h==IntPtr.Zero) return ""; var t=new StringBuilder(512); GetWindowTextW(h,t,512); return t.ToString(); }
  public static bool Close(uint pid){ var h=Find(pid); return h!=IntPtr.Zero && PostMessageW(h,0x10,IntPtr.Zero,IntPtr.Zero); }
}
"@

function Get-PidsComando([string]$Texto) {
    @(Get-CimInstance Win32_Process -Property ProcessId, CommandLine | Where-Object { $_.CommandLine -and $_.CommandLine.IndexOf($Texto, [StringComparison]::OrdinalIgnoreCase) -ge 0 } | ForEach-Object { [int]$_.ProcessId })
}

function Abrir-E-Fechar([string]$Exe, [string]$ArgsTxt, [string]$Marcador, [int]$EsperaSeg) {
    $p = Start-Process $Exe -ArgumentList $ArgsTxt -PassThru
    Start-Sleep -Seconds $EsperaSeg
    $titulo = [TR]::Title([uint32]$p.Id)
    $ids = Get-PidsComando $Marcador
    $ok = [TR]::Close([uint32]$p.Id)
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.ElapsedMilliseconds -lt 10000 -and @($ids | Where-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }).Count -gt 0) { Start-Sleep -Milliseconds 150 }
    $rest = @($ids | Where-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue })
    $rest | ForEach-Object { Stop-Process -Id $_ -Force -ErrorAction SilentlyContinue }
    [ordered]@{ titulo = $titulo; processos = $ids.Count; wm_close = $ok; encerrou_ms = $(if ($rest.Count -eq 0) { $sw.ElapsedMilliseconds } else { -1 }); restantes = $rest.Count }
}

try {
    # 1) Instalação limpa
    $dir = Join-Path $work "Aero instalado"
    $p = Start-Process $setup -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /DIR=`"$dir`" /LOG=`"$work\instalar.log`"" -PassThru -Wait
    $exe = Join-Path $dir "aero.exe"
    $r.instalacao = [ordered]@{
        codigo = $p.ExitCode; exe = (Test-Path $exe); versao = $(if (Test-Path $exe) { (Get-Item $exe).VersionInfo.ProductVersion })
        licenca = (Test-Path (Join-Path $dir "LICENSE.txt")); avisos_terceiros = (Test-Path (Join-Path $dir "THIRD_PARTY_NOTICES.md"))
        desinstalador_hkcu = (Test-Path $uninstKey); atalho_menu = (Test-Path $menu)
        navegador_registrado = (Test-Path "HKCU:\Software\Clients\StartMenuInternet\Aero\Capabilities")
        registered_applications = [bool](Get-ItemProperty "HKCU:\Software\RegisteredApplications" -Name Aero -ErrorAction SilentlyContinue)
        comando_url = (Get-ItemProperty "HKCU:\Software\Classes\AeroHTML\shell\open\command" -ErrorAction SilentlyContinue).'(default)'
        assinatura = (Get-AuthenticodeSignature $setup).Status.ToString()
        servicos = @(Get-Service | Where-Object { $_.Name -like "*aero*" -or $_.DisplayName -like "*Aero*" }).Count
        tarefas = @(Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object { $_.TaskName -like "*Aero*" }).Count
    }
    Write-Host "instalacao: $($r.instalacao | ConvertTo-Json -Compress)"

    # 2) Sites públicos sem login, perfil de teste
    $r.sites = [ordered]@{}
    foreach ($s in @(@("google", "https://www.google.com/"), @("youtube", "https://www.youtube.com/"), @("github", "https://github.com/"), @("whatsapp", "https://web.whatsapp.com/"))) {
        $prof = Join-Path $work "perfil-$($s[0])"
        $res = Abrir-E-Fechar $exe "--user-data-dir `"$prof`" --sem-verificar-atualizacao --url `"$($s[1])`"" $prof 14
        $r.sites[$s[0]] = $res
        Write-Host "$($s[0]): $($res | ConvertTo-Json -Compress)"
    }

    # 3) Portátil
    $pdir = Join-Path $work "portatil"
    Expand-Archive $zip -DestinationPath $pdir
    $pexe = Join-Path $pdir "Aero\aero.exe"
    $res = Abrir-E-Fechar $pexe "--sem-verificar-atualizacao --url `"https://github.com/`"" (Join-Path $pdir "Aero") 12
    $r.portatil = [ordered]@{
        arquivos = @(Get-ChildItem (Join-Path $pdir "Aero") -File | ForEach-Object Name)
        abriu = $res; perfil_ao_lado = (Test-Path (Join-Path $pdir "Aero\Perfil\config.json"))
        versao = (Get-Item $pexe).VersionInfo.ProductVersion
    }
    Start-Sleep 2
    Remove-Item $pdir -Recurse -Force
    $r.portatil.pasta_apagada = -not (Test-Path $pdir)
    $r.portatil.processos_restantes = @(Get-PidsComando "\portatil\Aero\").Count
    Write-Host "portatil: $($r.portatil | ConvertTo-Json -Compress -Depth 4)"

    # 4a) Desinstalar mantendo dados (dados reais ficam intocados: não há /APAGARDADOS)
    $haviaDados = Test-Path $dados
    $p = Start-Process (Join-Path $dir "unins000.exe") -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART" -PassThru -Wait
    Start-Sleep 3
    $r.desinstalar_mantendo = [ordered]@{
        codigo = $p.ExitCode; pasta_removida = -not (Test-Path $dir); hkcu_removido = -not (Test-Path $uninstKey)
        atalho_removido = -not (Test-Path $menu); registro_navegador_removido = -not (Test-Path "HKCU:\Software\Clients\StartMenuInternet\Aero")
        dados_usuario_mantidos = ($haviaDados -eq (Test-Path $dados))
        processos = @(Get-Process aero -ErrorAction SilentlyContinue).Count
    }
    Write-Host "desinstalar_mantendo: $($r.desinstalar_mantendo | ConvertTo-Json -Compress)"

    # 4b) Desinstalar apagando dados (só dados de teste)
    if ($ApagarDadosTeste) {
        if (Test-Path $backup) { throw "Já existe $backup; restaure à mão antes de testar." }
        if (Test-Path $dados) { Rename-Item $dados $backup }
        New-Item -ItemType Directory -Force (Join-Path $dados "Aero\data\perfil") | Out-Null
        Set-Content (Join-Path $dados "Aero\data\perfil\teste.txt") "dados de teste" -Encoding ascii
        $p = Start-Process $setup -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /DIR=`"$dir`"" -PassThru -Wait
        $p = Start-Process (Join-Path $dir "unins000.exe") -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /APAGARDADOS" -PassThru -Wait
        Start-Sleep 3
        $r.desinstalar_apagando = [ordered]@{
            codigo = $p.ExitCode; pasta_removida = -not (Test-Path $dir); dados_apagados = -not (Test-Path $dados)
            hkcu_removido = -not (Test-Path $uninstKey); processos = @(Get-Process aero -ErrorAction SilentlyContinue).Count
        }
        Write-Host "desinstalar_apagando: $($r.desinstalar_apagando | ConvertTo-Json -Compress)"
    }
} finally {
    if (Test-Path $backup) {
        if (Test-Path $dados) { Remove-Item $dados -Recurse -Force }
        Rename-Item $backup $dados
        $r.dados_reais_restaurados = (Test-Path $dados) -and -not (Test-Path $backup)
        Write-Host "dados reais restaurados: $($r.dados_reais_restaurados)"
    }
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [IO.File]::WriteAllText($OutJson, ($r | ConvertTo-Json -Depth 6), $utf8)
}
