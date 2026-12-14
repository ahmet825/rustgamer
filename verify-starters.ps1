<#
.SYNOPSIS
    Her bölümün başlangıç durumunun derlendiğini ve smoke testini geçtiğini doğrular.

.DESCRIPTION
    Bölüm -> dosya eşlemesi manifest.json'dan okunur; burada ikinci bir kopya
    tutulmaz. Ayrıntılı kontrol için .\verify-chapters.ps1 kullanılabilir.

.EXAMPLE
    .\verify-starters.ps1
#>
param()

$ErrorActionPreference = 'Continue'
$script = Join-Path $PSScriptRoot 'verify-chapters.ps1'
if (-not (Test-Path $script)) {
    Write-Error "verify-chapters.ps1 bulunamadi: $script"
    exit 1
}
& $script -Mode starter
exit $LASTEXITCODE
