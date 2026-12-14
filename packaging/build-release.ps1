# RustGamer CLI için winget'e hazır paket üretir.
#
#   .\packaging\build-release.ps1 -Version 0.1.0
#   .\packaging\build-release.ps1 -Version 0.1.0 -UpdateManifest
#
# Çıktı: dist\rustgamer-cli-x86_64-pc-windows-msvc.zip (+ SHA256 özeti)
# -UpdateManifest verilirse packaging/winget-pkgs altındaki manifest dosyalarının
# InstallerSha256 ve InstallerUrl alanları güncellenir.

[CmdletBinding()]
param(
    [string]$Version = '0.1.0',
    [string]$OutputDir = '',
    [switch]$UpdateManifest,
    [switch]$SkipBuild,
    [switch]$Offline,
    [string]$ReleaseBaseUrl = 'https://github.com/ahmet825/rustgamer'
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
if (-not $OutputDir) { $OutputDir = Join-Path $root 'dist' }
$manifestRoot = Join-Path $root 'packaging\winget-pkgs\manifests\m\RustGamer\RustGamer'

function Say($msg) { Write-Host "==> $msg" }

# --- derle ---
if (-not $SkipBuild) {
    Say "rustgamer-cli release derleniyor"
    Push-Location $root
    try {
        if ($Offline) { cargo build --release --offline -p rustgamer-cli }
        else { cargo build --release -p rustgamer-cli }
        if ($LASTEXITCODE -ne 0) { throw "derleme başarısız" }
    }
    finally { Pop-Location }
}

$binary = Join-Path $root 'target\release\rustgamer-cli.exe'
if (-not (Test-Path $binary)) { throw "ikili bulunamadı: $binary" }

# --- paket ---
Say "paket hazırlanıyor"
if (Test-Path $OutputDir) { Remove-Item -Recurse -Force $OutputDir }
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

$staging = Join-Path $OutputDir 'staging'
New-Item -ItemType Directory -Force -Path $staging | Out-Null
Copy-Item $binary (Join-Path $staging 'rustgamer-cli.exe') -Force
Copy-Item (Join-Path $root 'README.md') (Join-Path $staging 'README.md') -Force

$zipName = 'rustgamer-cli-x86_64-pc-windows-msvc.zip'
$zipPath = Join-Path $OutputDir $zipName
Compress-Archive -Path (Join-Path $staging '*') -DestinationPath $zipPath -Force
Remove-Item -Recurse -Force $staging

# --- özet ---
$hash = (Get-FileHash -Algorithm SHA256 -Path $zipPath).Hash.ToLower()
Say "paket: $zipPath"
Say "sha256: $hash"

# --- manifest güncelle ---
if ($UpdateManifest) {
    $versionDir = Join-Path $manifestRoot $Version
    if (-not (Test-Path $versionDir)) { throw "manifest klasörü yok: $versionDir" }

    $installerUrl = "$releaseBaseUrl/releases/download/v$Version/$zipName"

    Say "manifest güncelleniyor: $versionDir"
    $files = Get-ChildItem $versionDir -Filter '*.yaml' -File
    foreach ($file in $files) {
        # Satır bazlı güncelleme: yalnızca hedeflenen anahtarlar değişir,
        # diğer satırlar (ManifestType, DefaultLocale ...) olduğu gibi kalır.
        $lines = [System.IO.File]::ReadAllLines($file.FullName)
        $before = ($lines -join "`n")

        for ($i = 0; $i -lt $lines.Count; $i++) {
            $line = $lines[$i]
            if ($line -match '^PackageVersion:') { $lines[$i] = "PackageVersion: $Version" }
            elseif ($line -match '^  InstallerSha256:') { $lines[$i] = "  InstallerSha256: $hash" }
            elseif ($line -match '^  InstallerUrl:') { $lines[$i] = "  InstallerUrl: $installerUrl" }
        }

        $after = ($lines -join "`n")
        if ($before -eq $after) { continue }

        # Güvenlik kontrolü: manifest yapısı bozulmadı mı?
        $typeLine = $lines | Where-Object { $_ -match '^ManifestType:' } | Select-Object -First 1
        if (-not $typeLine) { throw "$($file.Name): ManifestType satırı kayboldu" }
        $type = ($typeLine -split ':', 2)[1].Trim()
        if ($type -notin @('version', 'installer', 'defaultLocale', 'locale')) {
            throw "$($file.Name): geçersiz ManifestType '$type'"
        }

        [System.IO.File]::WriteAllText($file.FullName, ($after + "`n"), (New-Object System.Text.UTF8Encoding($false)))
        Say "  güncellendi: $($file.Name)"
    }
    Say "InstallerSha256: $hash"
}

Say "tamam"
