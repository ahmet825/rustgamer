# RustGamer CLI'yi GitHub'da yayımlar ve winget-pkgs deposuna PR açar.
#
#   $env:GH_TOKEN = "<kişisel erişim jetonu>"
#   .\packaging\publish-github.ps1 -Version 0.1.0
#
# Yapılanlar:
#   1) Depoyu oluşturur (yoksa) ve release oluşturur (etiket v<Version>)
#   2) dist\*.zip dosyasını release'a yükler
#   3) microsoft/winget-pkgs deposunu fork'lar
#   4) Manifest dosyalarını fork'taki dala yükler
#   5) microsoft/winget-pkgs'ye pull request açar
#
# Jeton sadece bellekte tutulur; hiçbir dosyaya yazılmaz.
# Gerekli jeton yetkileri: repo (contents) + pull_request.

[CmdletBinding()]
param(
    [string]$Token = $env:GH_TOKEN,
    [string]$Owner = '',
    [string]$Repo = 'rustgamer',
    [string]$Publisher = 'RustGamer',
    [string]$Package = 'RustGamer',
    [string]$Version = '0.1.0',
    [string]$ZipPath = '',
    [string]$ManifestRoot = '',
    [string]$Branch = 'feature/rustgamer-0.1.0',
    [switch]$SkipRelease,
    [switch]$SkipPr
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$pkgsRoot = Join-Path $root 'packaging\winget-pkgs'
if (-not $ZipPath) { $ZipPath = Join-Path $root "dist\rustgamer-cli-x86_64-pc-windows-msvc.zip" }
if (-not $ManifestRoot) {
    $ManifestRoot = Join-Path $pkgsRoot "manifests\m\$Publisher\$Package\$Version"
}

function Say($msg) { Write-Host "==> $msg" }
function Fail($msg) { throw $msg }

if ([string]::IsNullOrWhiteSpace($Token)) { Fail "jeton yok: `$env:GH_TOKEN ayarla ya da -Token ver" }

$headers = @{
    'Authorization'        = "Bearer $Token"
    'Accept'               = 'application/vnd.github+json'
    'X-GitHub-Api-Version' = '2022-11-28'
    'User-Agent'           = 'RustGamer-Publisher'
}

function Invoke-Gh {
    param(
        [string]$Method,
        [string]$Uri,
        $Body = $null,
        [string]$InFile = '',
        [string]$ContentType = ''
    )
    $params = @{ Method = $Method; Uri = $Uri; Headers = $headers; UseBasicParsing = $true; ErrorAction = 'Stop' }
    if ($null -ne $Body) {
        # Gövde UTF-8 bayt olarak gönderilir; aksi halde Türkçe karakterler bozulur.
        $json = $Body | ConvertTo-Json -Depth 12
        $params['Body'] = [System.Text.Encoding]::UTF8.GetBytes($json)
        $params['ContentType'] = 'application/json; charset=utf-8'
    }
    if ($InFile) {
        $params['InFile'] = $InFile
        $params['ContentType'] = $ContentType
    }
    try {
        $response = Invoke-WebRequest @params
        if ($response.Content) { return $response.Content | ConvertFrom-Json }
        return $null
    }
    catch {
        $message = $_.Exception.Message
        try {
            $stream = $_.Exception.Response.GetResponseStream()
            $reader = New-Object System.IO.StreamReader($stream)
            $raw = $reader.ReadToEnd()
            if ($raw) {
                $parsed = $raw | ConvertFrom-Json
                if ($parsed.message) { $message = $parsed.message }
            }
        } catch { }
        Fail "$Method $Uri -> $message"
    }
}

# --- kimlik ---
Say "kimlik doğrulanıyor"
$user = Invoke-Gh -Method 'GET' -Uri 'https://api.github.com/user'
if (-not $Owner) { $Owner = $user.login }
Say "kullanıcı: $Owner ($($user.name))"

$repoUrl = "https://github.com/$Owner/$Repo"
Say "depo: $repoUrl"

# --- 1) depo ---
$existing = $null
try { $existing = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/$Repo" } catch { $existing = $null }
if (-not $existing) {
    Say "depo oluşturuluyor"
    Invoke-Gh -Method 'POST' -Uri 'https://api.github.com/user/repos' -Body @{
        name        = $Repo
        description = 'RustGamer: Pacman coding challenge öğrenci platformu (web arayüzü, öğrenci CLI, sistem CLI)'
        private     = $false
        has_issues  = $true
        auto_init   = $false
    } | Out-Null
    Say "depo hazır"
} else {
    Say "depo zaten var"
}

# --- 2) release ---
if (-not $SkipRelease) {
    if (-not (Test-Path $ZipPath)) { Fail "paket bulunamadı: $ZipPath (önce build-release.ps1 çalıştır)" }
    $hash = (Get-FileHash -Algorithm SHA256 -Path $ZipPath).Hash.ToLower()
    Say "release hazırlanıyor: v$Version ($hash)"

    $release = Invoke-Gh -Method 'POST' -Uri "https://api.github.com/repos/$Owner/$Repo/releases" -Body @{
        tag_name         = "v$Version"
        target_commitish = 'main'
        name             = "RustGamer CLI $Version"
        body             = "RustGamer öğrenci CLI'sı. Kurulum: ``winget install --id RustGamer.RustGamer -e``"
        draft            = $false
        prerelease       = $false
    }

    $assetName = Split-Path -Leaf $ZipPath
    $uploadUri = $release.upload_url -replace '\{.*\}$', ''
    $uploadUri = "$uploadUri`?name=$assetName"
    Say "varlık yükleniyor: $assetName"
    Invoke-Gh -Method 'POST' -Uri $uploadUri -InFile $ZipPath -ContentType 'application/zip' | Out-Null
    Say "release hazır: $($release.html_url)"
}

# --- 3) winget-pkgs fork ---
if (-not $SkipPr) {
    Say "winget-pkgs forklanıyor"
    try { Invoke-Gh -Method 'POST' -Uri 'https://api.github.com/repos/microsoft/winget-pkgs/forks' -Body @{} | Out-Null } catch { Say "fork isteği: $($_.Exception.Message)" }

    $forkReady = $false
    for ($i = 0; $i -lt 30; $i++) {
        try {
            $null = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/winget-pkgs"
            $forkReady = $true
            break
        } catch { Start-Sleep -Seconds 4 }
    }
    if (-not $forkReady) { Fail "fork hazır olmadı ($Owner/winget-pkgs)" }
    Say "fork hazır"

    if (-not (Test-Path $ManifestRoot)) { Fail "manifest klasörü yok: $ManifestRoot" }
    $files = Get-ChildItem $ManifestRoot -Filter '*.yaml' -File
    if ($files.Count -eq 0) { Fail "manifest dosyası bulunamadı: $ManifestRoot" }

    $ref = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/git/ref/heads/master"
    $sha = $ref.object.sha
    Say "dal oluşturuluyor: $Branch"
    try {
        Invoke-Gh -Method 'POST' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/git/refs" -Body @{
            ref = "refs/heads/$Branch"
            sha = $sha
        } | Out-Null
    } catch {
        Say "dal zaten var, yeniden kullanılıyor"
    }

    $target = $ManifestRoot.Substring($pkgsRoot.Length + 1) -replace '\\', '/'
    foreach ($file in $files) {
        $content = [System.IO.File]::ReadAllBytes($file.FullName)
        $b64 = [Convert]::ToBase64String($content)
        Say "yükleniyor: $target/$($file.Name)"
        Invoke-Gh -Method 'PUT' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/contents/$target/$($file.Name)" -Body @{
            message = "New package: $Publisher.$Package $Version"
            content = $b64
            branch  = $Branch
        } | Out-Null
    }

    Say "pull request açılıyor"
    $pr = Invoke-Gh -Method 'POST' -Uri 'https://api.github.com/repos/microsoft/winget-pkgs/pulls' -Body @{
        title = "New package: $Publisher.$Package $Version"
        head  = "$Owner`:$Branch"
        base  = 'master'
        body  = @"
RustGamer öğrenci CLI'sı winget deposuna ekleniyor.

* Paket: ``$Publisher.$Package $Version``
* Kurulum: ``winget install --id $Publisher.$Package -e``
* Kaynak: $repoUrl
"@
    }
    Say "PR: $($pr.html_url)"
}

Say "tamam"
