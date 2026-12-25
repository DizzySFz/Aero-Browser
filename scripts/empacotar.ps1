param(
    [string]$Versao = "",
    [string]$Saida = "$PSScriptRoot\..\dist",
    [string]$Iscc = "",
    [switch]$SemTestes,
    [switch]$SemCompilar
)
# Gera os 3 arquivos da release do Aero, iguais no PC e no GitHub Actions:
#   Aero-Setup-x64.exe, Aero-Portable-x64.zip, SHA256SUMS.txt (+ notas-da-release.md)
# Falha (código != 0) se teste, build ou empacotamento falhar ou se faltar arquivo.
$ErrorActionPreference = "Stop"
$repo = (Resolve-Path "$PSScriptRoot\..").Path
Set-Location $repo

function Passo($t) { Write-Host "==> $t" }
function Exigir($ok, $msg) { if (-not $ok) { throw $msg } }

if ($Versao) {
    & "$PSScriptRoot\definir-versao.ps1" -Versao $Versao
}
$toml = [IO.File]::ReadAllText((Join-Path $repo "Cargo.toml"))
$m = [regex]::Match($toml, '(?ms)\[workspace\.package\].*?^version\s*=\s*"([^"]+)"')
Exigir $m.Success "Versão não encontrada no Cargo.toml"
$v = $m.Groups[1].Value
Passo "Aero $v"

# Caminhos do PC não entram no executável (mensagens de pânico usam caminhos relativos).
$env:RUSTFLAGS = "--remap-path-prefix=$repo=. --remap-path-prefix=$($env:USERPROFILE)=~"
if (-not $SemCompilar) {
    if (-not $SemTestes) {
        Passo "Testes"
        cargo test --workspace --locked
        Exigir ($LASTEXITCODE -eq 0) "Testes falharam"
    }
    Passo "Build release"
    cargo build --release --locked -p aero
    Exigir ($LASTEXITCODE -eq 0) "Build release falhou"
}
$exe = Join-Path $repo "target\release\aero.exe"
Exigir (Test-Path $exe) "aero.exe não foi gerado"
$pv = (Get-Item $exe).VersionInfo.ProductVersion
Exigir ($pv -eq $v) "Versão do exe ($pv) diferente da do Cargo.toml ($v)"

if (Test-Path $Saida) { Get-ChildItem $Saida -File | Remove-Item -Force }
New-Item -ItemType Directory -Force $Saida | Out-Null
$Saida = (Resolve-Path $Saida).Path

Passo "Instalador"
if (-not $Iscc) {
    $cands = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 7\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 7\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    $Iscc = $cands | Where-Object { Test-Path $_ } | Select-Object -First 1
}
Exigir ($Iscc -and (Test-Path $Iscc)) "ISCC.exe (Inno Setup) não encontrado"
& $Iscc /Q "/DAppVersion=$v" "/DAppExe=$exe" "/DOutDir=$Saida" (Join-Path $repo "installer\aero.iss")
Exigir ($LASTEXITCODE -eq 0) "Inno Setup falhou"
$setup = Join-Path $Saida "Aero-Setup-x64.exe"
Exigir (Test-Path $setup) "Aero-Setup-x64.exe não foi gerado"

Passo "Portátil"
$tmp = Join-Path $Saida "_portatil"
$dir = Join-Path $tmp "Aero"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item $exe (Join-Path $dir "aero.exe")
Copy-Item (Join-Path $repo "LICENSE") (Join-Path $dir "LICENSE.txt")
Copy-Item (Join-Path $repo "THIRD_PARTY_NOTICES.md") $dir
$utf8bom = New-Object System.Text.UTF8Encoding($true)
[IO.File]::WriteAllText((Join-Path $dir "aero-portatil.txt"), @"
Aero $v - versão portátil

Este arquivo liga o modo portátil: com ele ao lado do aero.exe, o Aero guarda
favoritos, histórico, senhas (cofre DPAPI do Windows) e configurações na pasta
"Perfil" ao lado do executável, e não usa a pasta do usuário.

Nada é instalado: sem atalhos, sem registro, sem serviço, sem tarefa agendada.
Para remover, feche o Aero e apague esta pasta inteira.

Requisito: Windows 10/11 64 bits com o Microsoft Edge WebView2 Runtime
(já vem no Windows 11; no Windows 10 baixe em
https://developer.microsoft.com/pt-br/microsoft-edge/webview2/).

As senhas salvas são protegidas pelo DPAPI do usuário do Windows: levar a pasta
para outro PC ou outro usuário não leva as senhas legíveis.

Novas versões: https://github.com/DizzySFz/Aero-Browser/releases
"@, $utf8bom)
$zip = Join-Path $Saida "Aero-Portable-x64.zip"
Compress-Archive -Path $dir -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $tmp -Recurse -Force
Exigir (Test-Path $zip) "Aero-Portable-x64.zip não foi gerado"

Passo "SHA256SUMS.txt"
$linhas = foreach ($f in @($setup, $zip)) {
    "{0}  {1}" -f (Get-FileHash $f -Algorithm SHA256).Hash.ToLower(), (Split-Path $f -Leaf)
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $Saida "SHA256SUMS.txt"), (($linhas -join "`n") + "`n"), $utf8)

Passo "Notas da release"
$modelo = [IO.File]::ReadAllText((Join-Path $repo "docs\modelo-notas-release.md"))
$novidades = Join-Path $repo "docs\novidades\v$v.md"
$txtNov = if (Test-Path $novidades) { [IO.File]::ReadAllText($novidades).Trim() } else { throw "Faltam as novidades desta versão em docs\novidades\v$v.md" }
$tamSetup = "{0:N1} MB" -f ((Get-Item $setup).Length / 1MB)
$tamZip = "{0:N1} MB" -f ((Get-Item $zip).Length / 1MB)
$notas = $modelo.Replace("{{VERSAO}}", $v).Replace("{{NOVIDADES}}", $txtNov).Replace("{{SHA256SUMS}}", ($linhas -join "`n")).Replace("{{TAM_SETUP}}", $tamSetup).Replace("{{TAM_ZIP}}", $tamZip)
[IO.File]::WriteAllText((Join-Path $Saida "notas-da-release.md"), $notas, $utf8)

foreach ($n in @("Aero-Setup-x64.exe", "Aero-Portable-x64.zip", "SHA256SUMS.txt", "notas-da-release.md")) {
    Exigir (Test-Path (Join-Path $Saida $n)) "Falta $n"
}
Get-ChildItem $Saida -File | ForEach-Object { "{0,-24} {1,12:N0} bytes" -f $_.Name, $_.Length }
Get-Content (Join-Path $Saida "SHA256SUMS.txt")
