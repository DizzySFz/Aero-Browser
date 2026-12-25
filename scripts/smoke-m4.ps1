param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [string]$OutDir = "$PSScriptRoot\..\docs\prints"
)
# Fumaça M4: certificado inválido (badssl.com), pedido de permissão e protocolo externo
# em páginas locais, com captura da janela real e contagem de processos órfãos.
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class WinShot4 {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out RECT pvAttribute, int cbAttribute);
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint nFlags);
    public static IntPtr FindWindowForPid(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p != pid || !IsWindowVisible(h)) return true;
            var sb = new StringBuilder(128);
            GetClassName(h, sb, sb.Capacity);
            string cls = sb.ToString();
            if (cls.Contains("Tao") || cls.Contains("Event")) return true;
            RECT r; GetWindowRect(h, out r);
            if ((r.Right - r.Left) >= 500 && (r.Bottom - r.Top) >= 380) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
"@
[WinShot4]::SetProcessDPIAware() | Out-Null

$repo = (Resolve-Path "$PSScriptRoot\..").Path
$work = Join-Path $repo "tmp-bench\m4"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
$site = Join-Path $work "site"
New-Item -ItemType Directory -Force -Path $site | Out-Null
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

[System.IO.File]::WriteAllText((Join-Path $site "permissao.html"), @"
<!doctype html><html lang="pt-BR"><meta charset="utf-8"><title>Teste de permissao</title>
<body style="font:16px Segoe UI;padding:40px">Pedindo localizacao...
<script>navigator.geolocation.getCurrentPosition(function(){document.title='permitido'},function(e){document.title='negado:'+e.code});</script></body></html>
"@, $utf8NoBom)
[System.IO.File]::WriteAllText((Join-Path $site "protocolo.html"), @"
<!doctype html><html lang="pt-BR"><meta charset="utf-8"><title>Teste de protocolo</title>
<body style="font:16px Segoe UI;padding:40px">Abrindo mailto...
<script>setTimeout(function(){location.href='mailto:teste@exemplo.com?subject=Aero'},600);</script></body></html>
"@, $utf8NoBom)
[System.IO.File]::WriteAllText((Join-Path $site "proibido.html"), @"
<!doctype html><html lang="pt-BR"><meta charset="utf-8"><title>Teste de protocolo proibido</title>
<body style="font:16px Segoe UI;padding:40px">Tentando ms-msdt...
<script>setTimeout(function(){location.href='ms-msdt:/id PCWDiagnostic'},600);</script></body></html>
"@, $utf8NoBom)

$port = 8794
$srv = Start-Process -FilePath "python" -ArgumentList "-I -m http.server $port --bind 127.0.0.1 -d `"$site`"" -PassThru -WindowStyle Hidden
Start-Sleep -Milliseconds 900

function Get-AeroTree {
    $all = Get-CimInstance Win32_Process
    $roots = @($all | Where-Object { $_.Name -eq "aero.exe" })
    $ids = New-Object System.Collections.Generic.HashSet[int]
    foreach ($r in $roots) { [void]$ids.Add([int]$r.ProcessId) }
    $changed = $true
    while ($changed) {
        $changed = $false
        foreach ($p in $all) {
            if ($ids.Contains([int]$p.ParentProcessId) -and -not $ids.Contains([int]$p.ProcessId)) { [void]$ids.Add([int]$p.ProcessId); $changed = $true }
        }
    }
    return $ids.Count
}

$results = @()
function Run-Shot([string]$Name, [string]$Url, [int]$WaitMs) {
    $prof = Join-Path $work "perfil-$Name"
    $log = Join-Path $work "log-$Name.txt"
    $ready = Join-Path $work "pronto-$Name.txt"
    $p = Start-Process -FilePath $AeroExe -ArgumentList "--user-data-dir `"$prof`" --theme claro --log-local --bench-ready-file `"$ready`" --url $Url" -PassThru -RedirectStandardOutput $log
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $hwnd = [IntPtr]::Zero
    while ($sw.ElapsedMilliseconds -lt 15000) {
        $p.Refresh(); if ($p.HasExited) { break }
        $c = [WinShot4]::FindWindowForPid([uint32]$p.Id)
        if ($c -ne [IntPtr]::Zero) { $hwnd = $c; break }
        Start-Sleep -Milliseconds 100
    }
    if ($hwnd -eq [IntPtr]::Zero) { throw "sem janela para $Name" }
    # Espera o Aero declarar a página pronta (carregou ou falhou) antes de capturar.
    while (-not (Test-Path $ready) -and $sw.ElapsedMilliseconds -lt 30000) { Start-Sleep -Milliseconds 150 }
    Start-Sleep -Milliseconds $WaitMs
    # PrintWindow com PW_RENDERFULLCONTENT captura a própria janela mesmo atrás de outras,
    # sem roubar o foco do usuário.
    $rect = New-Object WinShot4+RECT
    [WinShot4]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
    $w = [math]::Max(1, $rect.Right - $rect.Left); $h = [math]::Max(1, $rect.Bottom - $rect.Top)
    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $hdc = $g.GetHdc()
    [WinShot4]::PrintWindow($hwnd, $hdc, 2) | Out-Null
    $g.ReleaseHdc($hdc)
    $bmp.Save((Join-Path $OutDir "$Name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    [WinShot4]::PostMessage($hwnd, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
    $sw2 = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $sw2.ElapsedMilliseconds -lt 5000) { Start-Sleep -Milliseconds 80; $p.Refresh() }
    $forced = $false
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; $forced = $true }
    Start-Sleep -Milliseconds 1500
    $orfaos = Get-AeroTree
    $logTxt = if (Test-Path $log) { Get-Content $log -Raw } else { "" }
    $script:results += [ordered]@{
        caso = $Name; url = $Url; pronto_ms = $(if (Test-Path $ready) { [int](Get-Content $ready) } else { $null }); captura = "docs/prints/$Name.png"; largura = $w; altura = $h
        fechou_sozinho = -not $forced; codigo_saida = $(if ($p.HasExited) { $p.ExitCode } else { $null })
        processos_aero_restantes = $orfaos
        log_certificado_cancelado = ($logTxt -match "certificado inv")
    }
    Write-Output "OK $Name orfaos=$orfaos forcado=$forced"
}

try {
    Run-Shot "m4-cert-expirado" "https://expired.badssl.com/" 1500
    Run-Shot "m4-cert-autoassinado" "https://self-signed.badssl.com/" 1500
    Run-Shot "m4-cert-nome-errado" "https://wrong.host.badssl.com/" 1500
    Run-Shot "m4-cert-valido" "https://badssl.com/" 2000
    Run-Shot "m4-permissao" "http://127.0.0.1:$port/permissao.html" 2500
    Run-Shot "m4-protocolo" "http://127.0.0.1:$port/protocolo.html" 2500
    Run-Shot "m4-protocolo-proibido" "http://127.0.0.1:$port/proibido.html" 2000
} finally {
    Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue
}
$json = $results | ConvertTo-Json -Depth 4
[System.IO.File]::WriteAllText((Join-Path $repo "docs\smoke-m4-dados.json"), $json, $utf8NoBom)
Write-Output "DONE_SMOKE_M4"
