param(
    [Parameter(Mandatory = $true)][string]$Versao
)
# Define a versão do Aero num lugar só: [workspace.package] do Cargo.toml e as entradas
# dos crates do próprio workspace no Cargo.lock (para `cargo build --locked` continuar válido).
# Exe (VERSIONINFO via build.rs), janela de Configurações, instalador e nome da release
# leem dessa mesma versão. Usado pelo GitHub Actions com a versão da tag.
$ErrorActionPreference = "Stop"
$Versao = $Versao.TrimStart("v", "V")
if ($Versao -notmatch '^\d+\.\d+\.\d+$') { throw "Versão inválida: '$Versao' (use MAIOR.MENOR.CORRECAO, ex.: 0.2.0)" }
$repo = Resolve-Path "$PSScriptRoot\.."
$utf8 = New-Object System.Text.UTF8Encoding($false)

$toml = Join-Path $repo "Cargo.toml"
$t = [IO.File]::ReadAllText($toml)
$novo = [regex]::Replace($t, '(?ms)(\[workspace\.package\].*?^version\s*=\s*")[^"]+(")', "`${1}$Versao`${2}", 1)
if ($novo -eq $t -and $t -notmatch "(?ms)\[workspace\.package\].*?^version\s*=\s*`"$([regex]::Escape($Versao))`"") { throw "Não achei version em [workspace.package]" }
[IO.File]::WriteAllText($toml, $novo, $utf8)

$lock = Join-Path $repo "Cargo.lock"
$l = [IO.File]::ReadAllText($lock)
foreach ($crate in @("aero", "aero-core", "aero-platform", "aero-win")) {
    $l = [regex]::Replace($l, "(?m)(^name = `"$crate`"\r?\nversion = `")[^`"]+(`")", "`${1}$Versao`${2}")
}
[IO.File]::WriteAllText($lock, $l, $utf8)
Write-Host "Versão do Aero definida: $Versao"
