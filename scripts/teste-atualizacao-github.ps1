param(
    [string]$InstaladorAntigo = "$PSScriptRoot\..\tmp-bench\v019\Aero-Setup-x64.exe",
    [string]$OutJson = "$PSScriptRoot\..\docs\teste-atualizacao-github-dados.json"
)
# Atualização real de ponta a ponta contra a release oficial do GitHub:
# instala uma versão de teste antiga, cria um perfil com histórico/sessão, mostra o aviso
# de nova versão na tela, baixa e confere o instalador oficial pelo mesmo código do botão,
# executa com os mesmos parâmetros do botão "Instalar agora" e confere versão e perfil.
# Os dados reais do usuário vão para backup durante o teste e voltam no final.
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path "$PSScriptRoot\..").Path
$work = Join-Path $repo "tmp-bench\teste-atualizacao"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
New-Item -ItemType Directory -Force $work | Out-Null
$dir = Join-Path $work "Aero instalado"
$exe = Join-Path $dir "aero.exe"
$prof = Join-Path $work "perfil-teste"
$dados = Join-Path $env:LOCALAPPDATA "ProjetoAero"
$backup = "$dados.backup-teste-atualizacao"
$r = [ordered]@{ data = (Get-Date).ToString("s") }

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public static class TA {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder sb, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder sb, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  public static IntPtr Find(uint pid){ IntPtr f=IntPtr.Zero; EnumWindows((h,l)=>{ uint p; GetWindowThreadProcessId(h,out p); if(p==pid){ var c=new StringBuilder(128); GetClassNameW(h,c,128); if(c.ToString()=="Window Class"){ f=h; return false; } } return true; }, IntPtr.Zero); return f; }
  public static string Title(uint pid){ var h=Find(pid); if(h==IntPtr.Zero) return ""; var t=new StringBuilder(512); GetWindowTextW(h,t,512); return t.ToString(); }
  public static bool Close(uint pid){ var h=Find(pid); return h!=IntPtr.Zero && PostMessageW(h,0x10,IntPtr.Zero,IntPtr.Zero); }
}
"@
[void][TA]::SetProcessDPIAware()

function Shot([uint32]$ProcId, [string]$Arquivo) {
    $h = [TA]::Find($ProcId); if ($h -eq [IntPtr]::Zero) { return $false }
    $rc = New-Object TA+RECT; [void][TA]::GetWindowRect($h, [ref]$rc)
    $bmp = New-Object Drawing.Bitmap ($rc.R - $rc.L), ($rc.B - $rc.T); $g = [Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc(); [void][TA]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $bmp.Save($Arquivo); $g.Dispose(); $bmp.Dispose(); return $true
}
function Fechar($p) {
    [void][TA]::Close([uint32]$p.Id); $p.WaitForExit(10000) | Out-Null
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
    Start-Sleep 2
}
function Hash($f) { if (Test-Path $f) { (Get-FileHash $f -Algorithm SHA256).Hash } else { $null } }

try {
    if (Test-Path $backup) { throw "Já existe $backup; restaure à mão antes." }
    if (Test-Path $dados) { Rename-Item $dados $backup }

    # 1) Instala a versão antiga de teste
    $p = Start-Process $InstaladorAntigo -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /DIR=`"$dir`"" -PassThru -Wait
    $r.antiga = [ordered]@{ codigo = $p.ExitCode; versao = (Get-Item $exe).VersionInfo.ProductVersion }

    # 2) Perfil com histórico e sessão (duas páginas reais)
    $p = Start-Process $exe -ArgumentList "--user-data-dir `"$prof`" --sem-verificar-atualizacao --url `"https://example.com/`" --extra-url `"https://www.rust-lang.org/`"" -PassThru
    Start-Sleep 12; Fechar $p
    $r.perfil_antes = [ordered]@{ sessao_sha256 = (Hash "$prof\sessao.json"); db_sha256 = (Hash "$prof\aero.db"); config_sha256 = (Hash "$prof\config.json")
        abas_sessao = @((Get-Content "$prof\sessao.json" -Raw | ConvertFrom-Json).tabs | ForEach-Object url) }

    # 3) Aviso de nova versão na tela (verificação automática ao abrir, sem flags de teste)
    $p = Start-Process $exe -ArgumentList "--user-data-dir `"$prof`"" -PassThru
    Start-Sleep 16
    $r.aviso_na_tela = Shot ([uint32]$p.Id) "$repo\docs\prints\atualizacao-disponivel.png"
    Fechar $p
    # Referência do perfil logo antes de atualizar (a abertura acima grava histórico).
    $r.perfil_antes_de_instalar = [ordered]@{ sessao_sha256 = (Hash "$prof\sessao.json"); db_sha256 = (Hash "$prof\aero.db"); config_sha256 = (Hash "$prof\config.json") }

    # 4) Mesmo código do botão "Baixar e instalar": consulta, baixa e confere o SHA-256
    $saida = & $exe --verificar-atualizacao $r.antiga.versao --baixar | Out-String
    $r.download = [ordered]@{ codigo = $LASTEXITCODE; saida = $saida.Trim() }
    $baixado = Join-Path $env:TEMP "AeroAtualizacao\Aero-Setup-x64.exe"
    $r.download.arquivo_existe = Test-Path $baixado
    $r.download.sha256 = Hash $baixado

    # 5) Mesmo comando do botão "Instalar agora"
    $antes = @(Get-Process aero -ErrorAction SilentlyContinue | ForEach-Object Id)
    # Sem -Wait: no Windows PowerShell ele espera também o Aero que o instalador reabre.
    $p = Start-Process $baixado -ArgumentList "/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /ABRIRAERO" -PassThru
    $p.WaitForExit()
    Start-Sleep 8
    $novos = @(Get-Process aero -ErrorAction SilentlyContinue | Where-Object { $antes -notcontains $_.Id })
    $r.instalacao_nova = [ordered]@{ codigo = $p.ExitCode; versao = (Get-Item $exe).VersionInfo.ProductVersion
        mesma_pasta = (Test-Path $exe); aero_reaberto = ($novos.Count -gt 0) }
    foreach ($n in $novos) { Fechar $n }

    # 6) Perfil intacto e restaurado pela versão nova
    $r.perfil_depois_instalar = [ordered]@{ sessao_sha256 = (Hash "$prof\sessao.json"); db_sha256 = (Hash "$prof\aero.db"); config_sha256 = (Hash "$prof\config.json") }
    $ref = $r.perfil_antes_de_instalar
    $r.perfil_identico = ($ref.sessao_sha256 -eq $r.perfil_depois_instalar.sessao_sha256) -and ($ref.db_sha256 -eq $r.perfil_depois_instalar.db_sha256) -and ($ref.config_sha256 -eq $r.perfil_depois_instalar.config_sha256)
    $p = Start-Process $exe -ArgumentList "--user-data-dir `"$prof`" --sem-verificar-atualizacao" -PassThru
    Start-Sleep 12
    $r.nova_abre_sessao = [ordered]@{ titulo = [TA]::Title([uint32]$p.Id) }
    Fechar $p
    $r.nova_abre_sessao.abas = @((Get-Content "$prof\sessao.json" -Raw | ConvertFrom-Json).tabs | ForEach-Object url)

    # 7) Versão nova já atualizada
    $r.verificacao_depois = (& $exe --verificar-atualizacao | Out-String).Trim()

    # 8) Limpeza
    $p = Start-Process (Join-Path $dir "unins000.exe") -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART" -PassThru -Wait
    $r.desinstalado = -not (Test-Path $dir)
    $r.processos_aero_restantes = @(Get-Process aero -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$work*" }).Count
} finally {
    if (Test-Path $backup) {
        if (Test-Path $dados) { Remove-Item $dados -Recurse -Force }
        Rename-Item $backup $dados
    }
    $r.dados_reais_restaurados = (Test-Path (Join-Path $dados "Aero\data\perfil\aero.db")) -and -not (Test-Path $backup)
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    $json = ($r | ConvertTo-Json -Depth 6).Replace($repo.Replace('\', '\\'), '<repo>').Replace($env:USERPROFILE.Replace('\', '\\'), '%USERPROFILE%')
    [IO.File]::WriteAllText($OutJson, $json, $utf8)
    $json
}
