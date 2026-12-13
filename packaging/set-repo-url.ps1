# Gerçek GitHub depo adresini tüm manifest dosyalarına işler.
#
#   .\packaging\set-repo-url.ps1 -RepoUrl "https://github.com/<kullanici>/rustgamer"
#
# Güncellenen yerler:
#   * packaging/winget-pkgs/.../*.yaml  -> PublisherUrl, PackageUrl, LicenseUrl,
#                                         InstallerUrl (release adresi)
#   * Cargo.toml                        -> repository alanı (isteğe bağlı)
#
# Betik idempotenttir: manifestteki mevcut adres ne olursa olsun yeni adresle
# değiştirir, böylece komut istediğin kadar tekrar çalıştırılabilir.

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$RepoUrl,
    [switch]$UpdateCargoToml
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$manifestRoot = Join-Path $root 'packaging\winget-pkgs\manifests\m\RustGamer\RustGamer'
$defaultLocale = Join-Path $manifestRoot '0.1.0\RustGamer.RustGamer.defaultLocale.yaml'

function Say($msg) { Write-Host "==> $msg" }

$base = $RepoUrl.TrimEnd('/')
if ($base -notmatch '^https://github\.com/[^/]+/[^/]+$') {
    throw "geçersiz depo adresi (beklenen: https://github.com/sahip/depo): $base"
}
if (-not (Test-Path $manifestRoot)) { throw "manifest klasörü yok: $manifestRoot" }

# Mevcut taban adresi: defaultLocale içindeki PublisherUrl'dan okunur.
$current = 'https://github.com/ahmet825/loopsmith'
if (Test-Path $defaultLocale) {
    $localeContent = Get-Content -Raw -Encoding UTF8 $defaultLocale
    if ($localeContent -match '(?m)^PublisherUrl:\s*(https://github\.com/[^/\s]+/[^/\s]+)\s*$') {
        $current = $Matches[1]
    }
}

Say "mevcut adres : $current"
Say "yeni adres   : $base"

if ($current -ne $base) {
    $files = Get-ChildItem $manifestRoot -Recurse -Filter '*.yaml' -File
    foreach ($file in $files) {
        $content = Get-Content -Raw -Encoding UTF8 $file.FullName
        if ($content -notmatch [regex]::Escape($current)) { continue }
        $updated = $content -replace [regex]::Escape($current), $base
        [System.IO.File]::WriteAllText($file.FullName, $updated, (New-Object System.Text.UTF8Encoding($false)))
        Say "  güncellendi: $($file.Name)"
    }
} else {
    Say "adres zaten doğru; değişiklik yapılmadı"
}

if ($UpdateCargoToml) {
    $cargoToml = Join-Path $root 'Cargo.toml'
    $content = Get-Content -Raw -Encoding UTF8 $cargoToml
    $updated = $content -replace '(?m)^repository = ".*"$', "repository = `"$base`""
    [System.IO.File]::WriteAllText($cargoToml, $updated, (New-Object System.Text.UTF8Encoding($false)))
    Say "  güncellendi: Cargo.toml (repository = $base)"
}

Say "tamam"
