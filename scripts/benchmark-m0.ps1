param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [string]$BraveExe = "C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    [string]$TestUrl = "https://example.com/",
    [int]$Repetitions = 3,
    [int]$IdleSeconds = 60,
    [string]$OutJson = "$PSScriptRoot\..\docs\benchmark-m0-dados.json"
)

$ErrorActionPreference = "Stop"

function Get-ProcessTreePids([int]$RootPid) {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name -ErrorAction SilentlyContinue
    if (-not $all) {
        return @($RootPid)
    }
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
    $sorted = $Values | Sort-Object
    $n = $sorted.Count
    if ($n -eq 0) { return 0 }
    if ($n % 2 -eq 1) { return [math]::Round($sorted[[int][math]::Floor($n/2)], 2) }
    return [math]::Round(($sorted[($n/2)-1] + $sorted[$n/2]) / 2.0, 2)
}

$tmpRoot = Join-Path $PSScriptRoot "..\tmp-bench"
New-Item -ItemType Directory -Force -Path $tmpRoot | Out-Null
$logicalCores = [System.Environment]::ProcessorCount

function Run-Aero([string]$Kind, [string]$ProfileDir, [string]$Url, [int]$IdleSec) {
    $readyFile = Join-Path $tmpRoot "aero-ready-$Kind-$([guid]::NewGuid().ToString('N')).txt"
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $AeroExe -ArgumentList "--url `"$Url`" --user-data-dir `"$ProfileDir`" --bench-ready-file `"$readyFile`"" -PassThru
    $timeoutMs = 20000
    while (-not (Test-Path $readyFile) -and $sw.ElapsedMilliseconds -lt $timeoutMs -and -not $proc.HasExited) {
        Start-Sleep -Milliseconds 50
    }
    $sw.Stop()
    $openMs = if (Test-Path $readyFile) { [double](Get-Content $readyFile -Raw).Trim() } else { [double]$sw.ElapsedMilliseconds }
    Remove-Item $readyFile -ErrorAction SilentlyContinue

    Start-Sleep -Seconds 5
    $mStart = Measure-Tree -RootPid $proc.Id
    Start-Sleep -Seconds $IdleSec
    $mEnd = Measure-Tree -RootPid $proc.Id
    $cpuPct = if ($IdleSec -gt 0) { [math]::Round((($mEnd.cpu_s - $mStart.cpu_s) / ($IdleSec * $logicalCores)) * 100.0, 3) } else { 0 }

    $treePids = Get-ProcessTreePids -RootPid $proc.Id
    try { $proc.CloseMainWindow() | Out-Null } catch {}
    Start-Sleep -Seconds 3
    $orphans = @()
    foreach ($tp in $treePids) {
        if (Get-Process -Id $tp -ErrorAction SilentlyContinue) {
            $orphans += $tp
            Stop-Process -Id $tp -Force -ErrorAction SilentlyContinue
        }
    }
    return [pscustomobject]@{
        open_ms = [math]::Round($openMs, 1)
        ws_mb = $mEnd.ws_mb
        pm_mb = $mEnd.pm_mb
        proc_count = $mEnd.count
        cpu_idle_pct = $cpuPct
        orphan_count = $orphans.Count
        processes = $mEnd.processes
    }
}

function Run-Brave([string]$Kind, [string]$ProfileDir, [string]$Url, [int]$IdleSec) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $BraveExe -ArgumentList "--user-data-dir=`"$ProfileDir`" --no-first-run --no-default-browser-check `"$Url`"" -PassThru
    $timeoutMs = 20000
    while ($sw.ElapsedMilliseconds -lt $timeoutMs) {
        $proc.Refresh()
        if ($proc.MainWindowHandle -ne 0 -and -not [string]::IsNullOrWhiteSpace($proc.MainWindowTitle)) {
            break
        }
        Start-Sleep -Milliseconds 50
    }
    $sw.Stop()
    $openMs = [double]$sw.ElapsedMilliseconds

    Start-Sleep -Seconds 5
    $mStart = Measure-Tree -RootPid $proc.Id
    Start-Sleep -Seconds $IdleSec
    $mEnd = Measure-Tree -RootPid $proc.Id
    $cpuPct = if ($IdleSec -gt 0) { [math]::Round((($mEnd.cpu_s - $mStart.cpu_s) / ($IdleSec * $logicalCores)) * 100.0, 3) } else { 0 }

    $treePids = Get-ProcessTreePids -RootPid $proc.Id
    try { $proc.CloseMainWindow() | Out-Null } catch {}
    Start-Sleep -Seconds 3
    $orphans = @()
    foreach ($tp in $treePids) {
        if (Get-Process -Id $tp -ErrorAction SilentlyContinue) {
            $orphans += $tp
            Stop-Process -Id $tp -Force -ErrorAction SilentlyContinue
        }
    }
    return [pscustomobject]@{
        open_ms = [math]::Round($openMs, 1)
        ws_mb = $mEnd.ws_mb
        pm_mb = $mEnd.pm_mb
        proc_count = $mEnd.count
        cpu_idle_pct = $cpuPct
        orphan_count = $orphans.Count
        processes = $mEnd.processes
    }
}

Write-Host "Iniciando benchmark M0 ($Repetitions repeticoes, espera $IdleSeconds s, URL=$TestUrl)..."

$aeroCold = @()
$aeroWarm = @()
$aeroNovaAba = @()
$braveCold = @()
$braveWarm = @()

Write-Host "[Aero aero://nova-aba (orcamento < 150 MB)]"
$novaP = Join-Path $tmpRoot "aero-novaaba"
if (Test-Path $novaP) { Remove-Item $novaP -Recurse -Force }
$null = Run-Aero -Kind "nova-warmup" -ProfileDir $novaP -Url "aero://nova-aba" -IdleSec 2
for ($i = 1; $i -le $Repetitions; $i++) {
    $aeroNovaAba += Run-Aero -Kind "nova$i" -ProfileDir $novaP -Url "aero://nova-aba" -IdleSec 5
}

for ($i = 1; $i -le $Repetitions; $i++) {
    Write-Host "[Aero frio $i/$Repetitions]"
    $p = Join-Path $tmpRoot "aero-cold-$i"
    if (Test-Path $p) { Remove-Item $p -Recurse -Force }
    $aeroCold += Run-Aero -Kind "cold$i" -ProfileDir $p -Url $TestUrl -IdleSec 5

    Write-Host "[Aero quente $i/$Repetitions]"
    $warmP = Join-Path $tmpRoot "aero-warm"
    if ($i -eq 1) {
        if (Test-Path $warmP) { Remove-Item $warmP -Recurse -Force }
        $null = Run-Aero -Kind "warmup" -ProfileDir $warmP -Url $TestUrl -IdleSec 2
    }
    $idle = if ($i -eq 1) { $IdleSeconds } else { 5 }
    $aeroWarm += Run-Aero -Kind "warm$i" -ProfileDir $warmP -Url $TestUrl -IdleSec $idle

    Write-Host "[Brave frio $i/$Repetitions]"
    $bp = Join-Path $tmpRoot "brave-cold-$i"
    if (Test-Path $bp) { Remove-Item $bp -Recurse -Force }
    $braveCold += Run-Brave -Kind "cold$i" -ProfileDir $bp -Url $TestUrl -IdleSec 5

    Write-Host "[Brave quente $i/$Repetitions]"
    $bwarmP = Join-Path $tmpRoot "brave-warm"
    if ($i -eq 1) {
        if (Test-Path $bwarmP) { Remove-Item $bwarmP -Recurse -Force }
        $null = Run-Brave -Kind "warmup" -ProfileDir $bwarmP -Url $TestUrl -IdleSec 2
    }
    $braveWarm += Run-Brave -Kind "warm$i" -ProfileDir $bwarmP -Url $TestUrl -IdleSec $idle
}

$summary = [pscustomobject]@{
    timestamp = (Get-Date).ToString("o")
    url = $TestUrl
    repetitions = $Repetitions
    idle_seconds_cpu_sample = $IdleSeconds
    logical_cores = $logicalCores
    aero_nova_aba = $aeroNovaAba
    aero_cold = $aeroCold
    aero_warm = $aeroWarm
    brave_cold = $braveCold
    brave_warm = $braveWarm
    medians = [pscustomobject]@{
        aero_nova_aba_warm_open_ms = Get-Median ($aeroNovaAba.open_ms)
        aero_nova_aba_ws_mb = Get-Median ($aeroNovaAba.ws_mb)
        aero_nova_aba_pm_mb = Get-Median ($aeroNovaAba.pm_mb)
        aero_nova_aba_proc_count = Get-Median ($aeroNovaAba.proc_count)
        aero_cold_open_ms = Get-Median ($aeroCold.open_ms)
        aero_warm_open_ms = Get-Median ($aeroWarm.open_ms)
        aero_warm_ws_mb = Get-Median ($aeroWarm.ws_mb)
        aero_warm_pm_mb = Get-Median ($aeroWarm.pm_mb)
        aero_warm_proc_count = Get-Median ($aeroWarm.proc_count)
        aero_cpu_idle_pct_sample = $aeroWarm[0].cpu_idle_pct
        brave_cold_open_ms = Get-Median ($braveCold.open_ms)
        brave_warm_open_ms = Get-Median ($braveWarm.open_ms)
        brave_warm_ws_mb = Get-Median ($braveWarm.ws_mb)
        brave_warm_pm_mb = Get-Median ($braveWarm.pm_mb)
        brave_warm_proc_count = Get-Median ($braveWarm.proc_count)
        brave_cpu_idle_pct_sample = $braveWarm[0].cpu_idle_pct
    }
}

$summary | ConvertTo-Json -Depth 6 | Set-Content -Path $OutJson -Encoding UTF8
Write-Host "Concluido! Resultado salvo em $OutJson"
$summary.medians | Format-List
