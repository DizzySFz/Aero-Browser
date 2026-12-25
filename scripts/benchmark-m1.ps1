param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [string]$BraveExe = "C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    [string]$TestUrl = "https://example.com/",
    [int]$Repetitions = 3,
    [int]$IdleSeconds = 60,
    [string]$OutJson = "$PSScriptRoot\..\docs\benchmark-design-dados.json"
)

$ErrorActionPreference = "Stop"

Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class AeroBenchWin {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder sb, int n);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint msg, IntPtr w, IntPtr l);
    // Fecha a janela tao real (classe "Window Class"); evita o alvo auxiliar "Tao Thread Event Target".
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
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name -ErrorAction SilentlyContinue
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
    $ws = 0.0
    $pm = 0.0
    $cpu = 0.0
    $details = @()
    foreach ($p in $pids) {
        try {
            $gp = Get-Process -Id $p -ErrorAction Stop
            $wsMb = $gp.WorkingSet64 / 1MB
            $pmMb = $gp.PrivateMemorySize64 / 1MB
            $ws += $wsMb
            $pm += $pmMb
            $cpu += $gp.TotalProcessorTime.TotalSeconds
            $details += [pscustomobject]@{
                pid = $p
                name = $gp.ProcessName
                ws_mb = [math]::Round($wsMb, 2)
                pm_mb = [math]::Round($pmMb, 2)
            }
        } catch {}
    }
    return [pscustomobject]@{
        count = $details.Count
        ws_mb = [math]::Round($ws, 2)
        pm_mb = [math]::Round($pm, 2)
        cpu_s = [math]::Round($cpu, 4)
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

$tmpRoot = Join-Path $PSScriptRoot "..\tmp-bench"
New-Item -ItemType Directory -Force -Path $tmpRoot | Out-Null
$logicalCores = [System.Environment]::ProcessorCount

function Run-Aero([string]$Kind, [string]$ProfileDir, [string[]]$Urls, [int]$IdleSec, [bool]$MeasureCpu = $false) {
    $readyFile = Join-Path $tmpRoot "aero-ready-$Kind-$([guid]::NewGuid().ToString('N')).txt"
    $argList = @("--url", "`"$($Urls[0])`"", "--user-data-dir", "`"$ProfileDir`"", "--bench-ready-file", "`"$readyFile`"")
    for ($k = 1; $k -lt $Urls.Count; $k++) {
        $argList += "--extra-url"
        $argList += "`"$($Urls[$k])`""
    }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $AeroExe -ArgumentList ($argList -join " ") -PassThru
    $timeoutMs = 25000
    while (-not (Test-Path $readyFile) -and $sw.ElapsedMilliseconds -lt $timeoutMs -and -not $proc.HasExited) {
        Start-Sleep -Milliseconds 50
    }
    $openMs = if (Test-Path $readyFile) { [double](Get-Content $readyFile -Raw).Trim() } else { [double]$sw.ElapsedMilliseconds }
    $readySeen = Test-Path $readyFile
    Remove-Item $readyFile -ErrorAction SilentlyContinue

    Start-Sleep -Seconds 5
    $mStart = Measure-Tree -RootPid $proc.Id
    $cpuSecs = if ($MeasureCpu) { $IdleSeconds } else { $IdleSec }
    if ($MeasureCpu) {
        $cStart = Measure-Tree -RootPid $proc.Id
        Start-Sleep -Seconds $cpuSecs
        $cEnd = Measure-Tree -RootPid $proc.Id
        $cpuPct = if ($cpuSecs -gt 0) { [math]::Round((($cEnd.cpu_s - $cStart.cpu_s) / ($cpuSecs * $logicalCores)) * 100.0, 3) } else { 0 }
        $mEnd = Measure-Tree -RootPid $proc.Id
    } else {
        Start-Sleep -Seconds $IdleSec
        $mEnd = Measure-Tree -RootPid $proc.Id
        $cpuPct = if ($IdleSec -gt 0) { [math]::Round((($mEnd.cpu_s - $mStart.cpu_s) / ($IdleSec * $logicalCores)) * 100.0, 3) } else { 0 }
    }

    $treePids = Get-ProcessTreePids -RootPid $proc.Id
    [AeroBenchWin]::CloseMain([uint32]$proc.Id) | Out-Null
    $swClose = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $proc.HasExited -and $swClose.ElapsedMilliseconds -lt 4000) { Start-Sleep -Milliseconds 100; $proc.Refresh() }
    $rootExitedMs = if ($proc.HasExited) { $swClose.ElapsedMilliseconds } else { -1 }
    # Espera os processos filhos do WebView2 encerrarem junto com a casca antes de contar orfaos.
    $swTree = [System.Diagnostics.Stopwatch]::StartNew()
    while ($swTree.ElapsedMilliseconds -lt 5000) {
        $anyAlive = $false
        foreach ($tp in $treePids) { if (Get-Process -Id $tp -ErrorAction SilentlyContinue) { $anyAlive = $true; break } }
        if (-not $anyAlive) { break }
        Start-Sleep -Milliseconds 100
    }
    $orphans = @()
    foreach ($tp in $treePids) {
        if (Get-Process -Id $tp -ErrorAction SilentlyContinue) {
            $orphans += $tp
            Stop-Process -Id $tp -Force -ErrorAction SilentlyContinue
        }
    }
    return [pscustomobject]@{
        open_ms = [math]::Round($openMs, 1)
        ready_seen = $readySeen
        root_close_ms = $rootExitedMs
        ws_mb = $mEnd.ws_mb
        pm_mb = $mEnd.pm_mb
        proc_count = $mEnd.count
        cpu_idle_pct = $cpuPct
        cpu_sample_s = $cpuSecs
        orphan_count = $orphans.Count
        processes = $mEnd.processes
    }
}

function Run-Brave([string]$Kind, [string]$ProfileDir, [string[]]$Urls, [int]$IdleSec, [bool]$MeasureCpu = $false) {
    $argList = @("--user-data-dir=`"$ProfileDir`"", "--no-first-run", "--no-default-browser-check")
    foreach ($u in $Urls) { $argList += "`"$u`"" }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $BraveExe -ArgumentList ($argList -join " ") -PassThru
    $timeoutMs = 25000
    while ($sw.ElapsedMilliseconds -lt $timeoutMs) {
        $proc.Refresh()
        if ($proc.HasExited) { break }
        if ($proc.MainWindowHandle -ne 0 -and -not [string]::IsNullOrWhiteSpace($proc.MainWindowTitle)) { break }
        Start-Sleep -Milliseconds 50
    }
    $sw.Stop()
    $openMs = [double]$sw.ElapsedMilliseconds

    Start-Sleep -Seconds 5
    $mStart = Measure-Tree -RootPid $proc.Id
    $cpuSecs = if ($MeasureCpu) { $IdleSeconds } else { $IdleSec }
    if ($MeasureCpu) {
        $cStart = Measure-Tree -RootPid $proc.Id
        Start-Sleep -Seconds $cpuSecs
        $cEnd = Measure-Tree -RootPid $proc.Id
        $cpuPct = if ($cpuSecs -gt 0) { [math]::Round((($cEnd.cpu_s - $cStart.cpu_s) / ($cpuSecs * $logicalCores)) * 100.0, 3) } else { 0 }
        $mEnd = Measure-Tree -RootPid $proc.Id
    } else {
        Start-Sleep -Seconds $IdleSec
        $mEnd = Measure-Tree -RootPid $proc.Id
        $cpuPct = if ($IdleSec -gt 0) { [math]::Round((($mEnd.cpu_s - $mStart.cpu_s) / ($IdleSec * $logicalCores)) * 100.0, 3) } else { 0 }
    }

    $treePids = Get-ProcessTreePids -RootPid $proc.Id
    try { $proc.CloseMainWindow() | Out-Null } catch {}
    $swClose = [System.Diagnostics.Stopwatch]::StartNew()
    while (-not $proc.HasExited -and $swClose.ElapsedMilliseconds -lt 4000) { Start-Sleep -Milliseconds 100; $proc.Refresh() }
    $rootExitedMs = if ($proc.HasExited) { $swClose.ElapsedMilliseconds } else { -1 }
    Start-Sleep -Milliseconds 2500
    $orphans = @()
    foreach ($tp in $treePids) {
        if (Get-Process -Id $tp -ErrorAction SilentlyContinue) {
            $orphans += $tp
            Stop-Process -Id $tp -Force -ErrorAction SilentlyContinue
        }
    }
    return [pscustomobject]@{
        open_ms = [math]::Round($openMs, 1)
        ready_seen = $true
        root_close_ms = $rootExitedMs
        ws_mb = $mEnd.ws_mb
        pm_mb = $mEnd.pm_mb
        proc_count = $mEnd.count
        cpu_idle_pct = $cpuPct
        cpu_sample_s = $cpuSecs
        orphan_count = $orphans.Count
        processes = $mEnd.processes
    }
}

Write-Host "Iniciando benchmark do redesenho ($Repetitions repeticoes, CPU idle $IdleSeconds s, URL=$TestUrl)..."

$novaUrls = @("aero://nova-aba")
$oneUrls = @($TestUrl)
$tenUrls = @()
for ($t = 1; $t -le 10; $t++) { $tenUrls += "$($TestUrl)?aba=$t" }

$aeroNova = @()
$aeroCold = @()
$aeroWarm = @()
$braveCold = @()
$braveWarm = @()
$aeroTen = @()
$braveTen = @()

Write-Host "[Aero aero://nova-aba]"
$novaP = Join-Path $tmpRoot "design-aero-nova"
if (Test-Path $novaP) { Remove-Item $novaP -Recurse -Force }
$null = Run-Aero -Kind "nova-warmup" -ProfileDir $novaP -Urls $novaUrls -IdleSec 2
for ($i = 1; $i -le $Repetitions; $i++) {
    $aeroNova += Run-Aero -Kind "nova$i" -ProfileDir $novaP -Urls $novaUrls -IdleSec 5 -MeasureCpu ($i -eq 1)
}

for ($i = 1; $i -le $Repetitions; $i++) {
    Write-Host "[Aero frio $i/$Repetitions]"
    $p = Join-Path $tmpRoot "design-aero-cold-$i"
    if (Test-Path $p) { Remove-Item $p -Recurse -Force }
    $aeroCold += Run-Aero -Kind "cold$i" -ProfileDir $p -Urls $oneUrls -IdleSec 5

    Write-Host "[Aero quente $i/$Repetitions]"
    $warmP = Join-Path $tmpRoot "design-aero-warm"
    if ($i -eq 1) {
        if (Test-Path $warmP) { Remove-Item $warmP -Recurse -Force }
        $null = Run-Aero -Kind "warmup" -ProfileDir $warmP -Urls $oneUrls -IdleSec 2
    }
    $aeroWarm += Run-Aero -Kind "warm$i" -ProfileDir $warmP -Urls $oneUrls -IdleSec 5

    Write-Host "[Brave frio $i/$Repetitions]"
    $bp = Join-Path $tmpRoot "design-brave-cold-$i"
    if (Test-Path $bp) { Remove-Item $bp -Recurse -Force }
    $braveCold += Run-Brave -Kind "cold$i" -ProfileDir $bp -Urls $oneUrls -IdleSec 5

    Write-Host "[Brave quente $i/$Repetitions]"
    $bwarmP = Join-Path $tmpRoot "design-brave-warm"
    if ($i -eq 1) {
        if (Test-Path $bwarmP) { Remove-Item $bwarmP -Recurse -Force }
        $null = Run-Brave -Kind "warmup" -ProfileDir $bwarmP -Urls $oneUrls -IdleSec 2
    }
    $braveWarm += Run-Brave -Kind "warm$i" -ProfileDir $bwarmP -Urls $oneUrls -IdleSec 5
}

Write-Host "[10 abas: Aero vs Brave]"
$aeroTenP = Join-Path $tmpRoot "design-aero-ten"
if (Test-Path $aeroTenP) { Remove-Item $aeroTenP -Recurse -Force }
$null = Run-Aero -Kind "ten-warmup" -ProfileDir $aeroTenP -Urls $tenUrls -IdleSec 2
for ($i = 1; $i -le $Repetitions; $i++) {
    $aeroTen += Run-Aero -Kind "ten$i" -ProfileDir $aeroTenP -Urls $tenUrls -IdleSec 8
}
$btp = Join-Path $tmpRoot "design-brave-ten"
if (Test-Path $btp) { Remove-Item $btp -Recurse -Force }
$null = Run-Brave -Kind "ten-warmup" -ProfileDir $btp -Urls $tenUrls -IdleSec 2
for ($i = 1; $i -le $Repetitions; $i++) {
    $braveTen += Run-Brave -Kind "ten$i" -ProfileDir $btp -Urls $tenUrls -IdleSec 8
}

$summary = [pscustomobject]@{
    timestamp = (Get-Date).ToString("o")
    url = $TestUrl
    repetitions = $Repetitions
    idle_seconds_cpu_sample = $IdleSeconds
    logical_cores = $logicalCores
    aero_nova_aba = $aeroNova
    aero_cold = $aeroCold
    aero_warm = $aeroWarm
    brave_cold = $braveCold
    brave_warm = $braveWarm
    aero_10_abas = $aeroTen
    brave_10_abas = $braveTen
    medians = [pscustomobject]@{
        aero_nova_aba_open_ms = Get-Median ($aeroNova.open_ms)
        aero_nova_aba_ws_mb = Get-Median ($aeroNova.ws_mb)
        aero_nova_aba_pm_mb = Get-Median ($aeroNova.pm_mb)
        aero_nova_aba_proc_count = Get-Median ($aeroNova.proc_count)
        aero_nova_aba_cpu_idle_pct_60s_sample = $aeroNova[0].cpu_idle_pct
        aero_cold_open_ms = Get-Median ($aeroCold.open_ms)
        aero_warm_open_ms = Get-Median ($aeroWarm.open_ms)
        aero_warm_ws_mb = Get-Median ($aeroWarm.ws_mb)
        aero_warm_pm_mb = Get-Median ($aeroWarm.pm_mb)
        aero_warm_proc_count = Get-Median ($aeroWarm.proc_count)
        aero_warm_cpu_idle_pct_5s_median = Get-Median ($aeroWarm.cpu_idle_pct)
        brave_cold_open_ms = Get-Median ($braveCold.open_ms)
        brave_warm_open_ms = Get-Median ($braveWarm.open_ms)
        brave_warm_ws_mb = Get-Median ($braveWarm.ws_mb)
        brave_warm_pm_mb = Get-Median ($braveWarm.pm_mb)
        brave_warm_proc_count = Get-Median ($braveWarm.proc_count)
        brave_warm_cpu_idle_pct_5s_median = Get-Median ($braveWarm.cpu_idle_pct)
        aero_10_abas_ws_mb = Get-Median ($aeroTen.ws_mb)
        aero_10_abas_pm_mb = Get-Median ($aeroTen.pm_mb)
        aero_10_abas_proc_count = Get-Median ($aeroTen.proc_count)
        brave_10_abas_ws_mb = Get-Median ($braveTen.ws_mb)
        brave_10_abas_pm_mb = Get-Median ($braveTen.pm_mb)
        brave_10_abas_proc_count = Get-Median ($braveTen.proc_count)
    }
}

$json = $summary | ConvertTo-Json -Depth 7
[System.IO.File]::WriteAllText($OutJson, $json, (New-Object System.Text.UTF8Encoding($false)))
Write-Host "Concluido! Resultado salvo em $OutJson"
$summary.medians | Format-List
