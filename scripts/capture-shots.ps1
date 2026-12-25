param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [string]$OutDir = "$PSScriptRoot\..\docs\prints"
)

$ErrorActionPreference = "Stop"
[WinShot]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WinShot {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out RECT pvAttribute, int cbAttribute);
}
"@

# Perfil temporario com dados locais reais de demonstracao (NUNCA mexe no perfil do usuario)
$demoProf = "$PSScriptRoot\..\tmp-bench\prints-profile"
if (Test-Path $demoProf) { Remove-Item $demoProf -Recurse -Force }
New-Item -ItemType Directory -Force -Path $demoProf | Out-Null

$dados = @{
    next_id = 12
    bookmarks = @(
        @{ id = 1; title = "GitHub"; url = "https://github.com/"; folder = "Favoritos"; color = "#24292F" },
        @{ id = 2; title = "Rust"; url = "https://www.rust-lang.org/"; folder = "Favoritos"; color = "#D95F26" },
        @{ id = 3; title = "YouTube"; url = "https://www.youtube.com/"; folder = "Favoritos"; color = "#E53935" },
        @{ id = 4; title = "DuckDuckGo"; url = "https://duckduckgo.com/"; folder = "Favoritos"; color = "#DE5833" },
        @{ id = 5; title = "MDN Web Docs"; url = "https://developer.mozilla.org/"; folder = "Favoritos"; color = "#007AFF" },
        @{ id = 6; title = "Wikipedia"; url = "https://pt.wikipedia.org/"; folder = "Favoritos"; color = "#5E5CE6" }
    )
    reading_list = @(
        @{ id = 7; title = "Guia de performance em Rust"; url = "https://doc.rust-lang.org/book/"; excerpt = ""; added_at = "2026-12-23"; read = $false },
        @{ id = 8; title = "WebView2 Documentacao Oficial"; url = "https://learn.microsoft.com/microsoft-edge/webview2/"; excerpt = ""; added_at = "2026-12-23"; read = $false }
    )
    history = @(
        @{ url = "https://github.com/"; title = "GitHub"; visited_at = "2026-12-23"; visit_count = 14 },
        @{ url = "https://www.rust-lang.org/"; title = "Rust Programming Language"; visited_at = "2026-12-23"; visit_count = 9 },
        @{ url = "https://example.com/"; title = "Example Domain"; visited_at = "2026-12-23"; visit_count = 5 }
    )
    downloads = @(
        @{ id = 9; filename = "manual-webview2.pdf"; url = "https://learn.microsoft.com/microsoft-edge/webview2/"; path = "$env:USERPROFILE\Downloads\manual-webview2.pdf"; received_bytes = 2516582; total_bytes = 2516582; state = "concluido"; dangerous = $false },
        @{ id = 10; filename = "instalador-exemplo.exe"; url = "https://example.com/download"; path = "$env:USERPROFILE\Downloads\instalador-exemplo.exe"; received_bytes = 5976883; total_bytes = 12582912; state = "em-andamento"; dangerous = $true }
    )
    privacy_stats = @(
        @{ domain = "noticias-exemplo.com.br"; blocked_trackers = 18; last_seen = "2026-12-23" },
        @{ domain = "youtube.com"; blocked_trackers = 7; last_seen = "2026-12-23" },
        @{ domain = "github.com"; blocked_trackers = 1; last_seen = "2026-12-23" }
    )
    site_permissions = @()
}
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$jsonDados = $dados | ConvertTo-Json -Depth 6
[System.IO.File]::WriteAllText((Join-Path $demoProf "dados.json"), $jsonDados, $utf8NoBom)

# Imagem de demonstracao para provar o papel de parede proprio (gerada pelo proprio script)
$wpDir = Join-Path $demoProf "wallpaper"
New-Item -ItemType Directory -Force -Path $wpDir | Out-Null
$wpBmp = New-Object System.Drawing.Bitmap(1600, 1000)
$wpG = [System.Drawing.Graphics]::FromImage($wpBmp)
$wpRect = New-Object System.Drawing.Rectangle(0, 0, 1600, 1000)
$wpBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($wpRect, [System.Drawing.Color]::FromArgb(255, 18, 38, 86), [System.Drawing.Color]::FromArgb(255, 116, 46, 132), 32.0)
$wpG.FillRectangle($wpBrush, $wpRect)
$wpBrush.Dispose(); $wpG.Dispose()
$wpBmp.Save((Join-Path $wpDir "parede.jpg"), [System.Drawing.Imaging.ImageFormat]::Jpeg)
$wpBmp.Dispose()

function Capture-AeroShot([string]$Name, [string]$ArgsStr, [int]$WaitMs = 2600, [switch]$KeepConfig) {
    Remove-Item (Join-Path $demoProf "sessao.json") -ErrorAction SilentlyContinue
    if (-not $KeepConfig) { Remove-Item (Join-Path $demoProf "config.json") -ErrorAction SilentlyContinue }
    $p = Start-Process -FilePath $AeroExe -ArgumentList $ArgsStr -PassThru
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while ($sw.ElapsedMilliseconds -lt 12000) {
        $p.Refresh()
        if ($p.MainWindowHandle -ne 0) { break }
        Start-Sleep -Milliseconds 100
    }
    Start-Sleep -Milliseconds $WaitMs
    $hwnd = [IntPtr]::Zero
    $rect = New-Object WinShot+RECT
    $swRect = [System.Diagnostics.Stopwatch]::StartNew()
    while ($swRect.ElapsedMilliseconds -lt 9000) {
        $p.Refresh()
        if ($p.HasExited) { break }
        $cand = $p.MainWindowHandle
        if ($cand -ne [IntPtr]::Zero) {
            $r = New-Object WinShot+RECT
            $hr = [WinShot]::DwmGetWindowAttribute($cand, 9, [ref]$r, [System.Runtime.InteropServices.Marshal]::SizeOf($r))
            if ($hr -ne 0) { [WinShot]::GetWindowRect($cand, [ref]$r) | Out-Null }
            $cw = $r.Right - $r.Left
            $ch = $r.Bottom - $r.Top
            if ($cw -ge 500 -and $ch -ge 380) {
                $hwnd = $cand
                $rect = $r
                break
            }
        }
        Start-Sleep -Milliseconds 250
    }
    if ($hwnd -eq [IntPtr]::Zero) {
        Write-Warning "Sem janela valida para $Name"
        try { Stop-Process -Id $p.Id -Force } catch {}
        return
    }
    [WinShot]::ShowWindow($hwnd, 9) | Out-Null
    # HWND_TOPMOST (-1) com SWP_NOMOVE|SWP_NOSIZE (0x0003) evita que outra janela cubra o Aero na captura
    [WinShot]::SetWindowPos($hwnd, [IntPtr](-1), 0, 0, 0, 0, 0x0003) | Out-Null
    [WinShot]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 900
    $rect = New-Object WinShot+RECT
    # DWMWA_EXTENDED_FRAME_BOUNDS = 9
    $hr = [WinShot]::DwmGetWindowAttribute($hwnd, 9, [ref]$rect, [System.Runtime.InteropServices.Marshal]::SizeOf($rect))
    if ($hr -ne 0) {
        [WinShot]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
    }
    $w = [math]::Max(1, $rect.Right - $rect.Left)
    $h = [math]::Max(1, $rect.Bottom - $rect.Top)
    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($rect.Left, $rect.Top, 0, 0, (New-Object System.Drawing.Size($w, $h)))
    $path = Join-Path $OutDir "$Name.png"
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose()
    $bmp.Dispose()
    Write-Output "SAVED: $Name.png (${w}x${h})"

    try { $p.CloseMainWindow() | Out-Null } catch {}
    $swClose = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $swClose.ElapsedMilliseconds -lt 4000) { Start-Sleep -Milliseconds 100; $p.Refresh() }
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue }
    Start-Sleep -Milliseconds 500
}

function Combine-SideBySide([string]$LeftName, [string]$RightName, [string]$OutName) {
    $lPath = Join-Path $OutDir "$LeftName.png"
    $rPath = Join-Path $OutDir "$RightName.png"
    if (-not (Test-Path $lPath) -or -not (Test-Path $rPath)) { return }
    $l = [System.Drawing.Image]::FromFile($lPath)
    $r = [System.Drawing.Image]::FromFile($rPath)
    $gap = 20
    $w = $l.Width + $r.Width + $gap
    $h = [math]::Max($l.Height, $r.Height)
    $out = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($out)
    $g.Clear([System.Drawing.Color]::FromArgb(24, 24, 28))
    $g.DrawImage($l, 0, 0)
    $g.DrawImage($r, $l.Width + $gap, 0)
    $out.Save((Join-Path $OutDir "$OutName.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $out.Dispose(); $l.Dispose(); $r.Dispose()
    Write-Output "PAIR: $OutName.png"
}

$views = @(
    @{ key = "inicio"; args = "--url aero://nova-aba --extra-url https://example.com/ --extra-url https://github.com/" },
    @{ key = "sidebar"; args = "--url aero://nova-aba --view sidebar" },
    @{ key = "config-geral"; args = "--url aero://nova-aba --view settings" },
    @{ key = "config-abas"; args = "--url aero://nova-aba --view settings-abas" },
    @{ key = "config-privacidade"; args = "--url aero://nova-aba --view settings-privacidade" },
    @{ key = "config-avancado"; args = "--url aero://nova-aba --view settings-avancado" },
    @{ key = "visao-geral"; args = "--url aero://nova-aba --extra-url https://example.com/ --extra-url https://github.com/ --extra-url https://www.rust-lang.org/ --view overview" },
    @{ key = "privacidade"; args = "--url aero://nova-aba --view privacy" },
    @{ key = "downloads"; args = "--url aero://nova-aba --view downloads" },
    @{ key = "menu"; args = "--url aero://nova-aba --view menu" },
    @{ key = "personalizar"; args = "--url aero://nova-aba --view customize" },
    @{ key = "buscar"; args = "--url aero://nova-aba --view find" },
    @{ key = "confirmar"; args = "--url aero://nova-aba --view confirmar" },
    @{ key = "menu-aba"; args = "--url aero://nova-aba --extra-url https://example.com/ --view tabmenu" }
)

foreach ($v in $views) {
    Capture-AeroShot "$($v.key)-claro" "--user-data-dir `"$demoProf`" --theme claro $($v.args)" 2200
    Capture-AeroShot "$($v.key)-escuro" "--user-data-dir `"$demoProf`" --theme escuro $($v.args)" 2200
    Combine-SideBySide "$($v.key)-claro" "$($v.key)-escuro" "par-$($v.key)"
}

$cfgPapel = @{ papel_parede_nova_aba = "custom:parede.jpg:12345" } | ConvertTo-Json
[System.IO.File]::WriteAllText((Join-Path $demoProf "config.json"), $cfgPapel, $utf8NoBom)
Capture-AeroShot "papel-de-parede-proprio" "--user-data-dir `"$demoProf`" --theme claro --url aero://nova-aba" 2200 -KeepConfig
Remove-Item (Join-Path $demoProf "config.json") -ErrorAction SilentlyContinue

Capture-AeroShot "janela-privada" "--private --url aero://nova-aba" 2200
Write-Output "DONE_SHOTS"
