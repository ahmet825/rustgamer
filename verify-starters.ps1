$ErrorActionPreference = 'Continue'
$base = 'C:\Users\User\Documents\MiniMax\RustGamer\crates\rustgamer-challenge-pacman\content'

# Bölüm -> (hedef yol, kaynak) listesi, manifest ile aynı sırada.
$chapters = @{
  1 = @(@('src/lib.rs','chapters/ch01/lib.rs'), @('src/main.rs','chapters/ch01/main.rs'), @('src/direction.rs','chapters/ch01/stub/direction.rs'))
  2 = @(@('src/lib.rs','chapters/ch02/lib.rs'), @('src/main.rs','chapters/ch02/main.rs'), @('src/grid.rs','chapters/ch02/stub/grid.rs'), @('src/level.rs','chapters/ch02/given/level.rs'))
  3 = @(@('src/lib.rs','chapters/ch03/lib.rs'), @('src/main.rs','chapters/ch03/main.rs'), @('src/entities.rs','chapters/ch03/stub/entities.rs'), @('src/policy.rs','chapters/ch03/given/policy.rs'), @('src/world.rs','chapters/ch03/given/world.rs'))
  4 = @(@('src/lib.rs','chapters/ch04/lib.rs'), @('src/main.rs','chapters/ch04/main.rs'), @('src/movement.rs','chapters/ch04/stub/movement.rs'))
  5 = @(@('src/lib.rs','chapters/ch05/lib.rs'), @('src/main.rs','chapters/ch05/main.rs'), @('src/ai.rs','chapters/ch05/stub/ai.rs'))
  6 = @(@('src/lib.rs','chapters/ch06/lib.rs'), @('src/main.rs','chapters/ch06/main.rs'), @('src/game.rs','chapters/ch06/stub/game.rs'))
}

$baseFiles = @(
  @('Cargo.toml','project/Cargo.toml'),
  @('README.md','project/README.md'),
  @('src/rng.rs','project/src/rng.rs'),
  @('tests/smoke.rs','project/tests/smoke.rs')
)

$failed = 0
foreach ($n in 1..6) {
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("rg-start-" + [Guid]::NewGuid().ToString('N').Substring(0,8))
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $tmp 'src') | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $tmp 'tests') | Out-Null

    $files = @($baseFiles)
    foreach ($c in 1..$n) { $files += $chapters[$c] }
    foreach ($pair in $files) {
        $target = Join-Path $tmp $pair[0]
        $parent = Split-Path $target -Parent
        if (-not (Test-Path $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
        Copy-Item (Join-Path $base ($pair[1] -replace '/', '\')) $target -Force
    }

    Write-Output "=== Bölüm $n başlangıç durumu ==="
    $out = cargo build --manifest-path (Join-Path $tmp 'Cargo.toml') 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Output "  derleme: TAMAM"
    } else {
        $failed++
        Write-Output "  derleme: HATA"
        $out | Select-String -Pattern '^error' | Select-Object -First 5 | ForEach-Object { "    $_" }
    }

    # Gorunur test (smoke) gecmeli
    $test = cargo test --manifest-path (Join-Path $tmp 'Cargo.toml') --test smoke 2>&1
    if ($LASTEXITCODE -eq 0) { Write-Output "  smoke test: GECTI" } else { $failed++; Write-Output "  smoke test: KALDI" }
}
Write-Output ""
Write-Output "BASARISIZ ADIM: $failed"
