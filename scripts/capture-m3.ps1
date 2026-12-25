param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [string]$OutDir = "$PSScriptRoot\..\docs\prints"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Security
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class WinShot {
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
[WinShot]::SetProcessDPIAware() | Out-Null

$repo = (Resolve-Path "$PSScriptRoot\..").Path
$demoProf = Join-Path $repo "tmp-bench\m3-profile"
if (Test-Path $demoProf) { Remove-Item $demoProf -Recurse -Force }
New-Item -ItemType Directory -Force -Path $demoProf | Out-Null
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

# Perfil legado em dados.json: a primeira abertura deve migrar para aero.db.
$dados = @{
    next_id = 30
    bookmarks = @(
        @{ id = 1; title = "GitHub"; url = "https://github.com/"; folder = "Favoritos"; color = "#24292F" },
        @{ id = 2; title = "Rust"; url = "https://www.rust-lang.org/"; folder = "Favoritos"; color = "#D95F26" },
        @{ id = 3; title = "MDN Web Docs"; url = "https://developer.mozilla.org/"; folder = "Favoritos"; color = "#007AFF" },
        @{ id = 4; title = "Wikipedia"; url = "https://pt.wikipedia.org/"; folder = "Favoritos"; color = "#5E5CE6" }
    )
    reading_list = @(
        @{ id = 5; title = "The Rust Programming Language"; url = "https://doc.rust-lang.org/book/"; excerpt = ""; added_at = "2026-12-23"; read = $false }
    )
    history = @(
        @{ url = "https://github.com/"; title = "GitHub"; visited_at = "2026-12-23"; visit_count = 8 },
        @{ url = "https://www.rust-lang.org/"; title = "Rust Programming Language"; visited_at = "2026-12-23"; visit_count = 5 },
        @{ url = "https://example.com/"; title = "Example Domain"; visited_at = "2026-12-23"; visit_count = 2 }
    )
    downloads = @(
        @{ id = 10; filename = "manual-webview2.pdf"; url = "https://learn.microsoft.com/microsoft-edge/webview2/"; path = "$env:USERPROFILE\Downloads\manual-webview2.pdf"; received_bytes = 2516582; total_bytes = 2516582; state = "concluido"; dangerous = $false },
        @{ id = 11; filename = "pacote-grande.zip"; url = "https://example.com/pacote-grande.zip"; path = "$env:USERPROFILE\Downloads\Aero\pacote-grande.zip"; received_bytes = 5976883; total_bytes = 12582912; state = "em-andamento"; dangerous = $false },
        @{ id = 12; filename = "arquivo-pausado.zip"; url = "https://example.com/arquivo-pausado.zip"; path = "$env:USERPROFILE\Downloads\Aero\arquivo-pausado.zip"; received_bytes = 1205862; total_bytes = 8388608; state = "pausado"; dangerous = $false },
        @{ id = 13; filename = "instalador-exemplo.exe"; url = "https://example.com/download"; path = "$env:USERPROFILE\Downloads\instalador-exemplo.exe"; received_bytes = 0; total_bytes = 0; state = "erro"; dangerous = $true },
        @{ id = 14; filename = "cancelado.bin"; url = "https://example.com/cancelado.bin"; path = "$env:USERPROFILE\Downloads\cancelado.bin"; received_bytes = 0; total_bytes = 1048576; state = "cancelado"; dangerous = $false }
    )
    privacy_stats = @(
        @{ domain = "noticias-exemplo.com.br"; blocked_trackers = 18; last_seen = "2026-12-23" },
        @{ domain = "github.com"; blocked_trackers = 1; last_seen = "2026-12-23" }
    )
    site_permissions = @()
}
[System.IO.File]::WriteAllText((Join-Path $demoProf "dados.json"), ($dados | ConvertTo-Json -Depth 6), $utf8NoBom)

# Configuracao de demonstracao (parcial: AeroConfig usa serde(default)).
$cfg = @{
    tema = "claro"
    pasta_downloads = "$env:USERPROFILE\Downloads\Aero"
    perguntar_onde_salvar = $true
    limpar_downloads_ao_fechar = $false
    salvar_senhas_ativo = $true
    preencher_senhas_auto = $true
}
[System.IO.File]::WriteAllText((Join-Path $demoProf "config.json"), ($cfg | ConvertTo-Json), $utf8NoBom)

function Close-AeroProcess($p) {
    $hwnd = [WinShot]::FindWindowForPid([uint32]$p.Id)
    if ($hwnd -ne [IntPtr]::Zero) { [WinShot]::PostMessage($hwnd, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $p.HasExited -and $sw.ElapsedMilliseconds -lt 4000) { Start-Sleep -Milliseconds 80; $p.Refresh() }
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue }
    Start-Sleep -Milliseconds 400
}

# 1) Migra dados.json -> aero.db e fecha.
$p0 = Start-Process -FilePath $AeroExe -ArgumentList "--user-data-dir `"$demoProf`" --url aero://nova-aba --auto-close-ms 1600" -PassThru
$p0.WaitForExit(15000) | Out-Null
if (-not $p0.HasExited) { Stop-Process -Id $p0.Id -Force -ErrorAction SilentlyContinue }
Start-Sleep -Milliseconds 400

$dbPath = Join-Path $demoProf "aero.db"
if (-not (Test-Path $dbPath)) { throw "aero.db nao foi criado pela migracao" }
if (-not (Test-Path (Join-Path $demoProf "dados.json.migrado"))) { throw "dados.json.migrado nao foi criado" }

# 2) Semeia o cofre com blobs DPAPI reais (usuario atual) e insere no SQLite.
$entropy = [System.Text.Encoding]::UTF8.GetBytes("AeroCofreDPAPI-v1")
$vaultDir = Join-Path $demoProf "vault-seed"
New-Item -ItemType Directory -Force -Path $vaultDir | Out-Null
$manifest = @()
$users = @(
    @{ domain = "github.com"; usuario = "joao@exemplo.com"; senha = "SenhaDemo-M3-github-2026" },
    @{ domain = "exemplo.com.br"; usuario = "joao"; senha = "SenhaDemo-M3-exemplo-2026" }
)
$i = 0
foreach ($u in $users) {
    $payload = @{ usuario = $u.usuario; senha = $u.senha } | ConvertTo-Json -Compress
    $plain = [System.Text.Encoding]::UTF8.GetBytes($payload)
    $blob = [System.Security.Cryptography.ProtectedData]::Protect($plain, $entropy, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
    $blobFile = Join-Path $vaultDir ("blob-$i.bin")
    [System.IO.File]::WriteAllBytes($blobFile, $blob)
    $manifest += @{ domain = $u.domain; created_at = "2026-12-23"; blob_file = $blobFile }
    $i++
}
$manifestPath = Join-Path $vaultDir "manifest.json"
[System.IO.File]::WriteAllText($manifestPath, ($manifest | ConvertTo-Json -Depth 4), $utf8NoBom)
& python -X utf8 (Join-Path $repo "scripts\seed-m3-vault.py") $dbPath $manifestPath
if ($LASTEXITCODE -ne 0) { throw "falha ao semear cofre de demonstracao" }

function Capture-AeroShot([string]$Name, [string]$ArgsStr, [int]$WaitMs = 2200) {
    Remove-Item (Join-Path $demoProf "sessao.json") -ErrorAction SilentlyContinue
    $p = Start-Process -FilePath $AeroExe -ArgumentList $ArgsStr -PassThru
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $hwnd = [IntPtr]::Zero
    while ($sw.ElapsedMilliseconds -lt 12000) {
        $p.Refresh()
        if ($p.HasExited) { break }
        $cand = [WinShot]::FindWindowForPid([uint32]$p.Id)
        if ($cand -ne [IntPtr]::Zero) { $hwnd = $cand; break }
        Start-Sleep -Milliseconds 100
    }
    if ($hwnd -eq [IntPtr]::Zero) {
        Write-Warning "Sem janela valida para $Name"
        try { Stop-Process -Id $p.Id -Force } catch {}
        return
    }
    Start-Sleep -Milliseconds $WaitMs
    [WinShot]::ShowWindow($hwnd, 9) | Out-Null
    [WinShot]::SetWindowPos($hwnd, [IntPtr](-1), 0, 0, 0, 0, 0x0003) | Out-Null
    [WinShot]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 900
    $rect = New-Object WinShot+RECT
    $hr = [WinShot]::DwmGetWindowAttribute($hwnd, 9, [ref]$rect, [System.Runtime.InteropServices.Marshal]::SizeOf($rect))
    if ($hr -ne 0) { [WinShot]::GetWindowRect($hwnd, [ref]$rect) | Out-Null }
    $w = [math]::Max(1, $rect.Right - $rect.Left)
    $h = [math]::Max(1, $rect.Bottom - $rect.Top)
    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($rect.Left, $rect.Top, 0, 0, (New-Object System.Drawing.Size($w, $h)))
    $path = Join-Path $OutDir "$Name.png"
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    Write-Output "SAVED: $Name.png (${w}x${h})"
    Close-AeroProcess $p
}

function Combine-SideBySide([string]$LeftName, [string]$RightName, [string]$OutName) {
    $l = [System.Drawing.Image]::FromFile((Join-Path $OutDir "$LeftName.png"))
    $r = [System.Drawing.Image]::FromFile((Join-Path $OutDir "$RightName.png"))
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
    @{ key = "m3-senhas"; args = "--url aero://nova-aba --view sidebar-senhas" },
    @{ key = "m3-downloads"; args = "--url aero://nova-aba --view sidebar-downloads" },
    @{ key = "m3-salvar-senha"; args = "--url aero://nova-aba --view salvar-senha" },
    @{ key = "m3-config-geral"; args = "--url aero://nova-aba --view settings" },
    @{ key = "m3-config-senhas"; args = "--url aero://nova-aba --view settings-senhas" },
    @{ key = "m3-favoritos-importar"; args = "--url aero://nova-aba --view sidebar-favoritos" }
)

foreach ($v in $views) {
    Capture-AeroShot "$($v.key)-claro" "--user-data-dir `"$demoProf`" --theme claro $($v.args)" 2200
    Capture-AeroShot "$($v.key)-escuro" "--user-data-dir `"$demoProf`" --theme escuro $($v.args)" 2200
    Combine-SideBySide "$($v.key)-claro" "$($v.key)-escuro" "par-$($v.key)"
}
Write-Output "DONE_SHOTS_M3"
