<#
.SYNOPSIS
    RustGamer challenge içeriğini doğrular.

.DESCRIPTION
    İki tür kontrol yapar:

    * starter  — Her bölümün BAŞLANGIÇ durumu (stub dosyalar) derleniyor mu ve
                 görünür smoke testi geçiyor mu?
    * solution — Her bölümün GİZLİ test dosyası (tests.rs) referans çözümle
                 birlikte çalışıp geçiyor mu?
    * stub     — Gizli testler, o bölümün stub (todo!()) halindeyken
                 BAŞARISIZ oluyor mu? (yani testler gerçekten bir şey ölçüyor)

    Bölüm dosya eşlemesi manifest.json'dan okunur; burada ikinci bir kopya
    tutulmaz.

.PARAMETER Chapters
    Kontrol edilecek bölüm numaraları (virgülle ayrılmış). Varsayılan: hepsi.

.PARAMETER Mode
    starter | solution | stub | both. Varsayılan: both.

.EXAMPLE
    .\verify-chapters.ps1
    .\verify-chapters.ps1 -Chapters 1,2,3 -Mode solution
    .\verify-chapters.ps1 -Mode stub
#>
param(
    [string]$Chapters = '',
    [ValidateSet('starter', 'solution', 'stub', 'both')]
    [string]$Mode = 'both'
)

$ErrorActionPreference = 'Continue'
$root = 'C:\Users\User\Documents\MiniMax\RustGamer'
$content = Join-Path $root 'crates\rustgamer-challenge-pacman\content'
$chaptersDir = Join-Path $content 'chapters'
$refSrc = Join-Path $content 'reference\src'
$projectDir = Join-Path $content 'project'

$manifest = Get-Content (Join-Path $content 'manifest.json') -Raw | ConvertFrom-Json

if ([string]::IsNullOrWhiteSpace($Chapters)) {
    $selected = @($manifest.chapters | ForEach-Object { [int]$_.order })
} else {
    # Hem '1,2,3' (dize) hem 1,2,3 (dizi) biçimini kabul et.
    $raw = (@($Chapters) -join ',')
    $selected = @($raw.Split(',') | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne '' } | ForEach-Object { [int]$_ })
}

function New-TempCrate([string]$name) {
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("rg-verify-" + [Guid]::NewGuid().ToString('N').Substring(0, 8))
    New-Item -ItemType Directory -Force -Path (Join-Path $tmp 'src') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $tmp 'tests') | Out-Null
    return $tmp
}

function Copy-Into($tmp, $source, $target) {
    $dest = Join-Path $tmp $target
    $parent = Split-Path $dest -Parent
    if (-not (Test-Path $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
    Copy-Item (Join-Path $content ($source -replace '/', '\')) $dest -Force
}

$failed = 0

# ---------------------------------------------------------------------------
# Starter: bölümün başlangıç durumu derlenmeli, smoke testi geçmeli
# ---------------------------------------------------------------------------
if ($Mode -eq 'starter' -or $Mode -eq 'both') {
    foreach ($order in $selected) {
        $chapter = $manifest.chapters | Where-Object { [int]$_.order -eq $order }
        $tmp = New-TempCrate "starter"

        foreach ($f in $manifest.base_files) { Copy-Into $tmp $f.source $f.target }
        foreach ($c in $manifest.chapters) {
            if ([int]$c.order -gt $order) { break }
            foreach ($f in $c.files) { Copy-Into $tmp $f.source $f.target }
        }
        Write-Output "=== Starter: Bölüm $order ($($chapter.title)) ==="
        $build = cargo build --manifest-path (Join-Path $tmp 'Cargo.toml') 2>&1
        if ($LASTEXITCODE -eq 0) {
            Write-Output "  derleme: TAMAM"
        } else {
            $failed++
            Write-Output "  derleme: HATA"
            $build | Select-String -Pattern '^error' | Select-Object -First 6 | ForEach-Object { "    $_" }
        }

        $test = cargo test --manifest-path (Join-Path $tmp 'Cargo.toml') --test smoke 2>&1
        if ($LASTEXITCODE -eq 0) {
            Write-Output "  smoke: GECTI"
        } else {
            $failed++
            Write-Output "  smoke: KALDI"
            $test | Select-String -Pattern 'panicked|error' | Select-Object -First 4 | ForEach-Object { "    $_" }
        }
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

# ---------------------------------------------------------------------------
# Solution: gizli testler referans çözümle geçmeli
# ---------------------------------------------------------------------------
if ($Mode -eq 'solution' -or $Mode -eq 'both') {
    foreach ($order in $selected) {
        $chapter = $manifest.chapters | Where-Object { [int]$_.order -eq $order }
        $tmp = New-TempCrate "solution"

        Copy-Item (Join-Path $content 'reference\Cargo.toml') (Join-Path $tmp 'Cargo.toml') -Force
        # Referansın çözüm dosyaları + bölümün kendi crate kökü.
        # Böylece testler yalnızca o bölümde GERÇEKTEN var olan API'yi
        # kullanabiliyor (ileri bölümlere ait bir isim erken kullanılırsa
        # derleme hatası verir).
        Get-ChildItem $refSrc -File | Where-Object { $_.Name -notin @('lib.rs', 'main.rs') } | ForEach-Object {
            Copy-Item $_.FullName (Join-Path $tmp 'src') -Force
        }
        $chapterDir = Join-Path $chaptersDir ("ch{0:D2}" -f $order)
        Copy-Item (Join-Path $chapterDir 'lib.rs') (Join-Path $tmp 'src\lib.rs') -Force
        Copy-Item (Join-Path $chapterDir 'main.rs') (Join-Path $tmp 'src\main.rs') -Force
        Copy-Item (Join-Path $projectDir 'tests\smoke.rs') (Join-Path $tmp 'tests\smoke.rs') -Force
        Copy-Item (Join-Path $chapterDir 'tests.rs') `
                  (Join-Path $tmp ("tests\chapter_{0:D2}.rs" -f $order)) -Force

        Write-Output "=== Solution: Bölüm $order ($($chapter.title)) ==="
        $test = cargo test --manifest-path (Join-Path $tmp 'Cargo.toml') --test ("chapter_{0:D2}" -f $order) 2>&1
        if ($LASTEXITCODE -eq 0) {
            $passed = ($test | Select-String -Pattern 'test result: ok').Line
            Write-Output "  gizli testler: GECTI  ($passed)"
        } else {
            $failed++
            Write-Output "  gizli testler: KALDI"
            $test | Select-String -Pattern '^error|panicked|FAILED|failures:' | Select-Object -First 8 | ForEach-Object { "    $_" }
        }
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

# ---------------------------------------------------------------------------
# Stub: gizli testler, görevli fonksiyonlar hâlâ todo!() iken BAŞARISIZ olmalı
# ---------------------------------------------------------------------------
if ($Mode -eq 'stub' -or $Mode -eq 'both') {
    foreach ($order in $selected) {
        $chapter = $manifest.chapters | Where-Object { [int]$_.order -eq $order }
        $tmp = New-TempCrate "stub"

        foreach ($f in $manifest.base_files) { Copy-Into $tmp $f.source $f.target }
        foreach ($c in $manifest.chapters) {
            if ([int]$c.order -gt $order) { break }
            foreach ($f in $c.files) { Copy-Into $tmp $f.source $f.target }
        }
        $chapterDir = Join-Path $chaptersDir ("ch{0:D2}" -f $order)
        Copy-Item (Join-Path $chapterDir 'tests.rs') `
                  (Join-Path $tmp ("tests\chapter_{0:D2}.rs" -f $order)) -Force

        Write-Output "=== Stub: Bölüm $order ($($chapter.title)) ==="
        $test = cargo test --manifest-path (Join-Path $tmp 'Cargo.toml') --test ("chapter_{0:D2}" -f $order) 2>&1
        if ($LASTEXITCODE -ne 0) {
            Write-Output "  beklenen: testler BASARISIZ oldu (dogru)"
        } else {
            $failed++
            Write-Output "  HATA: testler stub halinde de GECTI, hicbir sey olcmedigi icin"
        }
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

Write-Output ""
Write-Output "BASARISIZ KONTROL: $failed"
if ($failed -gt 0) { exit 1 }
exit 0
