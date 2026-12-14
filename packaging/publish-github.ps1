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
#
# Not: Release ve PR gövdeleri ASCII (İngilizce) tutulur. Windows
# PowerShell 5.1, JSON gövdelerindeki Türkçe karakterleri iki kez kodluyor;
# yerelleştirilmiş metin tr-TR locale manifest dosyasında yer alır
# (base64 olarak yüklendiği için bozulmaz).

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
    $ManifestRoot = Join-Path $pkgsRoot "manifests\r\$Publisher\$Package\$Version"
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

    # Büyük depolarda (winget-pkgs) API ara sıra 5xx döner; yeniden denenir.
    $attempts = 5
    for ($attempt = 1; $attempt -le $attempts; $attempt++) {
        try {
            $response = Invoke-WebRequest @params
            if ($response.Content) { return $response.Content | ConvertFrom-Json }
            return $null
        }
        catch {
            $status = 0
            $message = $_.Exception.Message
            try { $status = [int]$_.Exception.Response.StatusCode } catch { }
            try {
                $stream = $_.Exception.Response.GetResponseStream()
                $reader = New-Object System.IO.StreamReader($stream)
                $raw = $reader.ReadToEnd()
                if ($raw) {
                    $parsed = $raw | ConvertFrom-Json
                    if ($parsed.message) { $message = $parsed.message }
                }
            } catch { }
            $serverError = $status -ge 500
            if ($serverError -and $attempt -lt $attempts) {
                Say "  sunucu hatası ($status), tekrar deneniyor ($attempt/$attempts)"
                Start-Sleep -Seconds (6 * $attempt)
                continue
            }
            Fail "$Method $Uri -> $status $message"
        }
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

    # Aynı etiketli release varsa yeniden kullanılır.
    $release = $null
    try { $release = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/$Repo/releases/tags/v$Version" } catch { $release = $null }
    if (-not $release) {
        $release = Invoke-Gh -Method 'POST' -Uri "https://api.github.com/repos/$Owner/$Repo/releases" -Body @{
            tag_name         = "v$Version"
            target_commitish = 'main'
            name             = "RustGamer CLI $Version"
            body             = "RustGamer student CLI.`n`nInstall: ``winget install --id RustGamer.RustGamer -e``"
            draft            = $false
            prerelease       = $false
        }
    } else {
        Say "release zaten var, yeniden kullanılıyor"
    }

    $assetName = Split-Path -Leaf $ZipPath
    $existingAsset = $release.assets | Where-Object { $_.name -eq $assetName } | Select-Object -First 1
    if ($existingAsset) {
        Say "varlık zaten yüklü: $assetName"
    } else {
        $uploadUri = $release.upload_url -replace '\{.*\}$', ''
        $uploadUri = "$uploadUri`?name=$assetName"
        Say "varlık yükleniyor: $assetName"
        Invoke-Gh -Method 'POST' -Uri $uploadUri -InFile $ZipPath -ContentType 'application/zip' | Out-Null
    }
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

    $forkInfo = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/winget-pkgs"
    $defaultBranch = $forkInfo.default_branch
    if (-not $defaultBranch) { $defaultBranch = 'master' }

    # Fork büyük depoda birkaç dakika hazırlanabiliyor; ref alınana kadar bekle.
    $sha = $null
    for ($i = 0; $i -lt 20 -and -not $sha; $i++) {
        try {
            $ref = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/git/ref/heads/$defaultBranch"
            $sha = $ref.object.sha
        } catch {
            Say "dal referansı henüz hazır değil, tekrar deneniyor ($($i + 1))"
            Start-Sleep -Seconds 6
        }
    }
    if (-not $sha) { Fail "fork dal referansı alınamadı" }

    $targetBranch = $Branch
    Say "dal oluşturuluyor: $targetBranch"
    try {
        Invoke-Gh -Method 'POST' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/git/refs" -Body @{
            ref = "refs/heads/$targetBranch"
            sha = $sha
        } | Out-Null
    } catch {
        Say "dal oluşturulamadı, varsayılan dal kullanılacak: $defaultBranch"
        $targetBranch = $defaultBranch
    }

    $target = $ManifestRoot.Substring($pkgsRoot.Length + 1) -replace '\\', '/'
    foreach ($file in $files) {
        $content = [System.IO.File]::ReadAllBytes($file.FullName)
        $b64 = [Convert]::ToBase64String($content)
        $path = "$target/$($file.Name)"
        Say "yükleniyor: $path"

        # Dosya varsa (önceki deneme) sha ile güncellenmeli.
        $existingSha = $null
        try {
            $existing = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/contents/$path`?ref=$targetBranch"
            if ($existing -and $existing.sha) { $existingSha = $existing.sha }
        } catch { $existingSha = $null }

        $payload = @{ message = "New package: $Publisher.$Package $Version"; content = $b64; branch = $targetBranch }
        if ($existingSha) { $payload['sha'] = $existingSha }
        Invoke-Gh -Method 'PUT' -Uri "https://api.github.com/repos/$Owner/winget-pkgs/contents/$path" -Body $payload | Out-Null
    }

    Say "pull request açılıyor"
    # Aynı daldan açılmış PR varsa yenisi açılmaz.
    $existingPr = $null
    try {
        $existingPr = Invoke-Gh -Method 'GET' -Uri "https://api.github.com/repos/microsoft/winget-pkgs/pulls?state=all&head=$Owner%3A$targetBranch&per_page=5"
    } catch { $existingPr = $null }
    if ($existingPr -and @($existingPr).Count -gt 0) {
        Say "PR zaten var: $($existingPr[0].html_url)"
        Say "tamam"
        return
    }

    $pr = Invoke-Gh -Method 'POST' -Uri 'https://api.github.com/repos/microsoft/winget-pkgs/pulls' -Body @{
        title = "New package: $Publisher.$Package $Version"
        head  = "$Owner`:$targetBranch"
        base  = 'master'
        body  = @"
RustGamer student CLI added to the winget community repository.

* Package: ``$Publisher.$Package $Version``
* Install: ``winget install --id $Publisher.$Package -e``
* Source: $repoUrl
* Manifest files: version, installer, defaultLocale (en-US) and locale (tr-TR)
"@
    }
    Say "PR: $($pr.html_url)"
}

Say "tamam"
