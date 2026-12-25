param(
    [string]$AeroExe = "$PSScriptRoot\..\target\release\aero.exe",
    [string]$BraveExe = "C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    [int]$Repetitions = 3,
    [int]$Port = 8797,
    [string]$OutJson = "$PSScriptRoot\..\docs\benchmark-m5-dados.json"
)
# Benchmark final M5: Aero x Brave no mesmo PC, mesmas páginas locais (sem rede externa),
# perfis limpos a cada repetição, mesmo critério de abertura para os dois: tempo até a
# janela principal mostrar o título da página ("AeroBench 1").
$ErrorActionPreference = "Stop"

# Processos de um navegador = todos cujo comando contém a pasta de perfil daquela rodada
# (aero.exe + msedgewebview2.exe do Aero; brave.exe e filhos do Brave). Mesmo critério para os dois,
# e não depende do processo que o Start-Process devolveu (o Brave pode repassar e sair).
function Get-ProfilePids([string]$Prof) {
    $ids = @()
    foreach ($p in (Get-CimInstance Win32_Process -Property ProcessId, CommandLine)) {
        if ($p.CommandLine -and $p.CommandLine.IndexOf($Prof, [StringComparison]::OrdinalIgnoreCase) -ge 0) { $ids += [int]$p.ProcessId }
    }
    return $ids
}

function Measure-Pids([int[]]$Ids) {
    $ws = 0.0; $pm = 0.0; $n = 0; $cpu = @{}; $det = @()
    foreach ($id in $Ids) {
        try {
            $g = Get-Process -Id $id -ErrorAction Stop
            $ws += $g.WorkingSet64 / 1MB; $pm += $g.PrivateMemorySize64 / 1MB; $n++
            $cpu[$id] = $g.TotalProcessorTime.TotalSeconds
            $det += [pscustomobject]@{ pid = $id; nome = $g.ProcessName; ws_mb = [math]::Round($g.WorkingSet64 / 1MB, 2); pm_mb = [math]::Round($g.PrivateMemorySize64 / 1MB, 2) }
        } catch {}
    }
    return [pscustomobject]@{ ws_mb = [math]::Round($ws, 2); pm_mb = [math]::Round($pm, 2); processos = $n; cpu = $cpu; detalhe = $det }
}

function Get-Median([double[]]$v) {
    $s = @($v | Sort-Object); $n = $s.Count
    if ($n -eq 0) { return $null }
    if ($n % 2) { return [math]::Round($s[[int][math]::Floor($n / 2)], 2) }
    return [math]::Round(($s[$n / 2 - 1] + $s[$n / 2]) / 2, 2)
}

$work = Join-Path $PSScriptRoot "..\tmp-bench\m5-bench"
if (Test-Path $work) { Remove-Item $work -Recurse -Force }
$site = Join-Path $work "site"
New-Item -ItemType Directory -Force $site | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding($false)
$lorem = ("O Aero mede a mesma página local para os dois navegadores. " * 40)
for ($i = 1; $i -le 10; $i++) {
    $html = "<!doctype html><html lang=`"pt-BR`"><meta charset=`"utf-8`"><title>AeroBench $i</title>" +
        "<style>body{font:16px Segoe UI;margin:40px;max-width:820px}.c{display:grid;grid-template-columns:repeat(4,1fr);gap:12px}.c div{height:90px;border-radius:12px;background:linear-gradient(135deg,#4a90e2,#7b5cd6)}</style>" +
        "<body><h1>Página de teste $i</h1><div class=`"c`">" + ("<div></div>" * 12) + "</div>" + ("<p>$lorem</p>" * 6) +
        "<script>let t=0;for(let k=0;k<200000;k++){t+=k%7};document.body.dataset.t=t;</script></body></html>"
    [IO.File]::WriteAllText((Join-Path $site "p$i.html"), $html, $utf8)
}
$urls = @(); for ($i = 1; $i -le 10; $i++) { $urls += "http://127.0.0.1:$Port/p$i.html" }
$srv = Start-Process python -ArgumentList "-I -m http.server $Port --bind 127.0.0.1 -d `"$site`"" -PassThru -WindowStyle Hidden
Start-Sleep -Milliseconds 1200
$cores = [Environment]::ProcessorCount

Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class BenchM5Win {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder sb, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder sb, int n);
    public static string[] Windows(int[] pids) {
        var set = new HashSet<uint>(); foreach (var p in pids) set.Add((uint)p);
        var res = new List<string>();
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (set.Contains(p) && IsWindowVisible(h)) {
                var t = new StringBuilder(256); GetWindowTextW(h, t, 256);
                var c = new StringBuilder(128); GetClassNameW(h, c, 128);
                res.Add(c.ToString() + " | " + t.ToString());
            }
            return true;
        }, IntPtr.Zero);
        return res.ToArray();
    }
}
"@

function Wait-Title([string]$ProcName, [Diagnostics.Stopwatch]$Sw, [int]$TimeoutMs) {
    while ($Sw.ElapsedMilliseconds -lt $TimeoutMs) {
        foreach ($g in (Get-Process $ProcName -ErrorAction SilentlyContinue)) {
            if ($g.MainWindowTitle -like "AeroBench *") { return $Sw.ElapsedMilliseconds }
        }
        Start-Sleep -Milliseconds 25
    }
    return -1
}

function Get-MainPid([string]$Browser, [string]$Prof) {
    foreach ($p in (Get-CimInstance Win32_Process -Filter "Name='$Browser.exe'" -Property ProcessId, CommandLine)) {
        if ($p.CommandLine -and $p.CommandLine.IndexOf($Prof, [StringComparison]::OrdinalIgnoreCase) -ge 0 -and $p.CommandLine -notlike "*--type=*") { return [int]$p.ProcessId }
    }
    return $null
}

function Run-Case([string]$Browser, [string]$Case, [int]$Rep, [string[]]$Urls, [int]$SettleSec, [int]$CpuSec, [string]$AeroExtra = "") {
    # Se o navegador sumir antes da medição (fechado por fora), a tentativa vai para "invalidas" e a rodada é refeita.
    for ($t = 1; $t -le 3; $t++) {
        $r = Run-Once $Browser $Case $Rep $Urls $SettleSec $CpuSec $AeroExtra $t
        if ($r.processos -gt 0) { return $r }
        $script:invalidas += $r
        Write-Host "  tentativa invalida (navegador sumiu antes da medicao); refazendo"
    }
    return $r
}

function Run-Once([string]$Browser, [string]$Case, [int]$Rep, [string[]]$Urls, [int]$SettleSec, [int]$CpuSec, [string]$AeroExtra = "", [int]$Try = 1) {
    $prof = [IO.Path]::GetFullPath((Join-Path $work "$Browser-$Case-$Rep-t$Try"))
    if ($Browser -eq "aero") {
        $a = "--user-data-dir `"$prof`" --url `"$($Urls[0])`" --sem-verificar-atualizacao $AeroExtra"
        for ($k = 1; $k -lt $Urls.Count; $k++) { $a += " --extra-url `"$($Urls[$k])`"" }
        $exe = $AeroExe
    } else {
        $a = "--user-data-dir=`"$prof`" --no-first-run --no-default-browser-check " + (($Urls | ForEach-Object { "`"$_`"" }) -join " ")
        $exe = $BraveExe
    }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $null = Start-Process -FilePath $exe -ArgumentList $a -PassThru
    $open = Wait-Title $Browser $sw 30000
    Start-Sleep -Seconds $SettleSec
    $ids = Get-ProfilePids $prof
    $m = Measure-Pids $ids
    $cpuPct = $null
    if ($CpuSec -gt 0) {
        $m0 = Measure-Pids $ids
        Start-Sleep -Seconds $CpuSec
        $m1 = Measure-Pids $ids
        $d = 0.0
        foreach ($k in $m1.cpu.Keys) { if ($m0.cpu.ContainsKey($k)) { $d += $m1.cpu[$k] - $m0.cpu[$k] } }
        $cpuPct = [math]::Round(($d / ($CpuSec * $cores)) * 100, 3)
    }
    # Fechamento: WM_CLOSE na janela principal (mesmo gesto do botão X), até 10 s.
    $ids = Get-ProfilePids $prof
    $mainId = Get-MainPid $Browser $prof
    $janelasNoFechar = @()
    if ($mainId) { try { (Get-Process -Id $mainId).CloseMainWindow() | Out-Null } catch {} }
    $swc = [Diagnostics.Stopwatch]::StartNew()
    $fechou = -1
    while ($swc.ElapsedMilliseconds -lt 10000) {
        $vivos = @($ids | Where-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue })
        if ($vivos.Count -eq 0) { $fechou = $swc.ElapsedMilliseconds; break }
        Start-Sleep -Milliseconds 150
    }
    $forcados = 0
    if ($fechou -lt 0) {
        $janelasNoFechar = [BenchM5Win]::Windows([int[]]@($ids))
        foreach ($id in $ids) { if (Get-Process -Id $id -ErrorAction SilentlyContinue) { $forcados++; Stop-Process -Id $id -Force -ErrorAction SilentlyContinue } }
        Start-Sleep -Seconds 2
    }
    $pediu = ($fechou -lt 0) -and (@($janelasNoFechar | Where-Object { $_ -match '\| $' }).Count -gt 0)
    $r = [pscustomobject]@{ navegador = $Browser; caso = $Case; repeticao = $Rep; tentativa = $Try; abertura_ms = $open; pediu_confirmacao_ao_fechar = $pediu; ws_mb = $m.ws_mb; pm_mb = $m.pm_mb; processos = $m.processos; cpu_parado_pct = $cpuPct; fechou_em_ms = $fechou; processos_forcados = $forcados; janelas_abertas_ao_fechar = $janelasNoFechar; detalhe = $m.detalhe }
    Write-Host ("{0,-5} {1,-18} #{2} abertura={3}ms WS={4}MB PM={5}MB proc={6} cpu={7}% fechou={8}ms forcados={9} {10}" -f $Browser, $Case, $Rep, $open, $m.ws_mb, $m.pm_mb, $m.processos, $cpuPct, $fechou, $forcados, ($janelasNoFechar -join " ; "))
    return $r
}

$load0 = (Get-CimInstance Win32_Processor).LoadPercentage
$res = @()
$script:invalidas = @()
try {
    for ($rep = 1; $rep -le $Repetitions; $rep++) {
        foreach ($b in @("aero", "brave")) {
            $res += Run-Case $b "1-aba" $rep @($urls[0]) 10 20
            if ($b -eq "aero") {
                $res += Run-Case $b "10-abas" $rep $urls 15 0 "--eager-tabs --bench-no-suspend"
                $res += Run-Case $b "10-abas-suspensao" $rep $urls 40 0 "--eager-tabs --bench-suspend-sec 5"
            } else {
                $res += Run-Case $b "10-abas" $rep $urls 15 0
                $res += Run-Case $b "10-abas-suspensao" $rep $urls 40 0
            }
        }
    }
} finally {
    Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue
}
$load1 = (Get-CimInstance Win32_Processor).LoadPercentage

$resumo = @()
foreach ($case in @("1-aba", "10-abas", "10-abas-suspensao")) {
    foreach ($b in @("aero", "brave")) {
        $rs = @($res | Where-Object { $_.navegador -eq $b -and $_.caso -eq $case })
        $resumo += [ordered]@{
            navegador = $b; caso = $case
            abertura_ms_mediana = Get-Median ($rs | Where-Object { $_.abertura_ms -ge 0 } | ForEach-Object { [double]$_.abertura_ms })
            ws_mb_mediana = Get-Median ($rs | ForEach-Object { [double]$_.ws_mb })
            pm_mb_mediana = Get-Median ($rs | ForEach-Object { [double]$_.pm_mb })
            processos_mediana = Get-Median ($rs | ForEach-Object { [double]$_.processos })
            cpu_parado_pct_mediana = Get-Median ($rs | Where-Object { $null -ne $_.cpu_parado_pct } | ForEach-Object { [double]$_.cpu_parado_pct })
            fechamentos_ok = @($rs | Where-Object { $_.fechou_em_ms -ge 0 }).Count
            pediu_confirmacao_ao_fechar = @($rs | Where-Object { $_.pediu_confirmacao_ao_fechar }).Count
            processos_forcados_total = ($rs | Measure-Object -Property processos_forcados -Sum).Sum
        }
    }
}
$out = [ordered]@{
    data = (Get-Date).ToString("s")
    aero_exe = (Resolve-Path $AeroExe).Path
    aero_versao = (Get-Item $AeroExe).VersionInfo.ProductVersion
    brave_versao = (Get-Item $BraveExe).VersionInfo.ProductVersion
    webview2_versao = (Get-ItemProperty "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" -ErrorAction SilentlyContinue).pv
    repeticoes = $Repetitions
    criterio_abertura = "ms do Start-Process ate alguma janela do navegador ter titulo 'AeroBench *' (mesmo criterio nos dois)"
    criterio_processos = "todos os processos cujo comando contem a pasta de perfil da rodada"
    criterio_memoria = "ws_mb = Working Set somado; pm_mb = memoria privada (Private Bytes) somada"
    carga_cpu_inicio_pct = $load0; carga_cpu_fim_pct = $load1
    resumo = $resumo
    bruto = $res
    tentativas_invalidas = $script:invalidas
}
[IO.File]::WriteAllText($OutJson, ($out | ConvertTo-Json -Depth 6), $utf8)
$resumo | ForEach-Object { [pscustomobject]$_ } | Format-Table -AutoSize | Out-String | Write-Host
Write-Host "DONE_BENCH_M5"
