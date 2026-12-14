# RustGamer uçtan uca testi
# 1) sunucuyu başlat  2) kayıt ol  3) challenge'a kaydol (repo kurulur)
# 4) CLI ile indir (tek sefer)  5) ping  6) çözümü gönder  7) yeni bölümün push edildiğini doğrula

$ErrorActionPreference = 'Continue'   # git stderr ciktisini hata saymamasi icin
$root = 'C:\Users\User\Documents\MiniMax\RustGamer'
$bin = Join-Path $root 'target\debug'
$data = Join-Path $root 'data-e2e'
$work = Join-Path $root 'work-e2e'
$port = 8791
$server = "http://127.0.0.1:$port"

function Say($msg) { Write-Host "==> $msg" }

# --- temizlik ---
if (Test-Path $data) { Remove-Item -Recurse -Force $data }
if (Test-Path $work) { Remove-Item -Recurse -Force $work }
New-Item -ItemType Directory -Force -Path $data, $work | Out-Null

# --- sunucu ---
Say "sunucu baslatiliyor"
$env:RUSTGAMER_DATA_DIR = $data
$env:RUSTGAMER_WORKSPACE = $work
$env:RUSTGAMER_REPO_PROVIDER = 'local'
$env:RUSTGAMER_BIND = "127.0.0.1:$port"
$env:RUSTGAMER_ADMIN_BIN = Join-Path $bin 'rustgamer-admin.exe'
$serverProc = Start-Process -FilePath (Join-Path $bin 'rustgamer-server.exe') -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 3

try {
    # --- kayit ---
    Say "kullanici kaydediliyor"
    $email = "test@rustgamer.local"
    $password = "parola12345"
    $register = Invoke-RestMethod -Uri "$server/api/v1/auth/register" -Method Post -ContentType 'application/json' `
        -Body (@{ email = $email; password = $password; display_name = 'Test Ogrenci' } | ConvertTo-Json)
    Say "token alindi: $($register.display_name)"

    $headers = @{ Authorization = "Bearer $($register.token)" }

    # --- challenge'a kaydol ---
    Say "pacman challenge kaydi (repo kuruluyor)"
    $enroll = Invoke-RestMethod -Uri "$server/api/v1/enrollments" -Method Post -ContentType 'application/json' `
        -Headers $headers -Body (@{ challenge = 'pacman' } | ConvertTo-Json)
    Say "repo: $($enroll.repo.url)"
    Say "ilk bolum: $($enroll.chapter)"

    # --- CLI: login ---
    Say "CLI login"
    $cliHome = Join-Path $root 'data-e2e-cli'
    if (Test-Path $cliHome) { Remove-Item -Recurse -Force $cliHome }
    New-Item -ItemType Directory -Force -Path $cliHome | Out-Null
    # Yapılandırma izolasyonu: gerçek ~/.rustgamer/config.json'a dokunulmaz.
    $env:RUSTGAMER_HOME = $cliHome
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server login --email $email --password $password
    if ($LASTEXITCODE -ne 0) { throw "CLI login basarisiz" }

    # --- CLI: download (tek sefer) ---
    Say "CLI download (tek seferlik)"
    $cloneDir = Join-Path $root 'work-e2e\learner'
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server download --dir $cloneDir
    if ($LASTEXITCODE -ne 0) { throw "CLI download basarisiz" }
    if (-not (Test-Path (Join-Path $cloneDir '.rustgamer.json'))) { throw ".rustgamer.json yazilmadi" }
    Say ("klonlanan dosyalar: " + ((Get-ChildItem -Recurse $cloneDir -File | Measure-Object).Count))

    # --- CLI: ikinci download reddedilmeli ---
    Say "CLI download tekrar (reddedilmeli)"
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server download --dir $cloneDir
    if ($LASTEXITCODE -eq 0) { throw "Ikinci download basarili oldu, tek seferlik olmali!" }
    Say "reddedildi (dogru)"

    # --- CLI: ping ---
    Say "CLI ping"
    Push-Location $cloneDir
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server ping
    Pop-Location

    # --- cozum: ch01 referansini kopyala ---
    Say "ch01 cozumu yaziliyor (referans direction.rs)"
    Copy-Item (Join-Path $root 'crates\rustgamer-challenge-pacman\content\reference\src\direction.rs') `
              (Join-Path $cloneDir 'src\direction.rs') -Force

    Push-Location $cloneDir
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server submit
    $submitExit = $LASTEXITCODE
    Pop-Location
    if ($submitExit -ne 0) { throw "CLI submit basarisiz" }

    # --- sunucu durumu ---
    Say "sunucu durumu"
    $status = Invoke-RestMethod -Uri "$server/api/v1/enrollments/$($enroll.enrollment_id)" -Headers $headers
    Say "aktif bolum: $($status.current_chapter)"
    Say "gecilen: $($status.passed_count)/$($status.total_chapters)"
    foreach ($c in $status.chapters) { Say "  $($c.chapter_id) $($c.status) (basarili: $($c.last_passed)/$($c.last_total))" }

    if ($status.passed_count -lt 1) { throw "ch01 gecmedi!" }
    if ($status.current_chapter -eq 'ch01') { throw "ch02 acilmadi!" }

    # --- git pull ile yeni bolum kodu gelsin ---
    Say "git pull (yeni bolum kodu)"
    Push-Location $cloneDir
    git pull --rebase 2>&1 | Out-Null
    $hasGrid = Test-Path (Join-Path $cloneDir 'src\grid.rs')
    Pop-Location
    Say "src/grid.rs geldi mi: $hasGrid"
    if (-not $hasGrid) { throw "ch02 dosyalari gelmedi!" }

    # --- ping artigi "yeni bolum hazir" demeli ---
    Say "CLI ping (yeni bolum durumu)"
    Push-Location $cloneDir
    $pingOut = & (Join-Path $bin 'rustgamer-cli.exe') --server $server ping 2>&1 | Out-String
    Pop-Location
    Say $pingOut.Trim()
    if ($pingOut -notmatch 'ch02') { throw "ping yeni bolumu bildirmedi!" }

    # --- ch02 cozumu ---
    Say "ch02 cozumu yaziliyor"
    Copy-Item (Join-Path $root 'crates\rustgamer-challenge-pacman\content\reference\src\grid.rs') `
              (Join-Path $cloneDir 'src\grid.rs') -Force
    Push-Location $cloneDir
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server submit 2>&1 | Select-Object -Last 4
    $submitExit2 = $LASTEXITCODE
    Pop-Location
    if ($submitExit2 -ne 0) { throw "ch02 submit basarisiz" }

    $status2 = Invoke-RestMethod -Uri "$server/api/v1/enrollments/$($enroll.enrollment_id)" -Headers $headers
    Say "gecilen: $($status2.passed_count)/$($status2.total_chapters), aktif: $($status2.current_chapter)"
    if ($status2.passed_count -lt 2) { throw "ch02 gecmedi!" }
    if ($status2.current_chapter -ne 'ch03') { throw "ch03 acilmadi!" }

    # --- ch03 dosyalari gelsin (maze stub + level given) ---
    Say "git pull (ch03 dosyalari)"
    Push-Location $cloneDir
    git pull --rebase 2>&1 | Out-Null
    $hasMaze = Test-Path (Join-Path $cloneDir 'src\maze.rs')
    $hasLevel = Test-Path (Join-Path $cloneDir 'src\level.rs')
    Pop-Location
    Say "src/maze.rs geldi mi: $hasMaze   src/level.rs geldi mi: $hasLevel"
    if (-not $hasMaze -or -not $hasLevel) { throw "ch03 dosyalari gelmedi!" }

    # --- ch03 cozumu ---
    Say "ch03 cozumu yaziliyor"
    Copy-Item (Join-Path $root 'crates\rustgamer-challenge-pacman\content\reference\src\maze.rs') `
              (Join-Path $cloneDir 'src\maze.rs') -Force
    Push-Location $cloneDir
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server submit 2>&1 | Select-Object -Last 4
    $submitExit3 = $LASTEXITCODE
    Pop-Location
    if ($submitExit3 -ne 0) { throw "ch03 submit basarisiz" }

    $status3 = Invoke-RestMethod -Uri "$server/api/v1/enrollments/$($enroll.enrollment_id)" -Headers $headers
    Say "gecilen: $($status3.passed_count)/$($status3.total_chapters), aktif: $($status3.current_chapter)"
    if ($status3.passed_count -lt 3) { throw "ch03 gecmedi!" }
    if ($status3.current_chapter -ne 'ch04') { throw "ch04 acilmadi!" }

    # --- arayuzde winget kurulum linki ---
    Say "arayuz: winget kurulum linki"
    $landing = (Invoke-WebRequest -Uri "$server/" -UseBasicParsing).Content
    if ($landing -notmatch 'winget install --id RustGamer\.RustGamer') { throw "ana sayfada winget komutu yok!" }
    if ($landing -notmatch 'winget\.run/RustGamer\.RustGamer') { throw "ana sayfada winget baglantisi yok!" }
    Say "ana sayfa winget komutu ve baglantisi var"

    $installPage = (Invoke-WebRequest -Uri "$server/install" -UseBasicParsing).Content
    if ($installPage -notmatch 'winget install --id Git\.Git') { throw "kurulum sayfasinda git komutu yok!" }
    if ($installPage -notmatch 'winget install --id GitHub\.cli') { throw "kurulum sayfasinda gh komutu yok!" }
    if ($installPage -notmatch 'winget install --id Rustlang\.Rustup') { throw "kurulum sayfasinda rust komutu yok!" }
    Say "kurulum sayfasinda git/gh/rust komutlari var"

    # --- CLI: doctor ---
    Say "CLI doctor"
    $doctorOut = & (Join-Path $bin 'rustgamer-cli.exe') --server $server doctor 2>&1 | Out-String
    Say $doctorOut.Trim()
    if ($LASTEXITCODE -ne 0) { throw "CLI doctor basarisiz" }
    if ($doctorOut -notmatch 'sunucu') { throw "doctor sunucu kontrolu yapmadi!" }

    # --- CLI: whoami ---
    Say "CLI whoami"
    $whoOut = & (Join-Path $bin 'rustgamer-cli.exe') --server $server whoami 2>&1 | Out-String
    Say $whoOut.Trim()
    if ($whoOut -notmatch $email) { throw "whoami e-postayi gostermedi!" }

    # --- CLI: --json cikti ---
    Say "CLI status --json"
    $jsonOut = & (Join-Path $bin 'rustgamer-cli.exe') --server $server --json status 2>&1 | Out-String
    $parsed = $jsonOut | ConvertFrom-Json
    if (-not $parsed.ok) { throw "JSON ciktida ok=false!" }
    if ($parsed.enrollments.Count -lt 1) { throw "JSON ciktida enrollment yok!" }
    Say "JSON cikti gecerli (ok=$($parsed.ok), kayit=$($parsed.enrollments.Count))"

    # --- CLI: logout sonrasi status hata vermeli (cikis kodu 2) ---
    Say "CLI logout"
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server logout 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "logout basarisiz" }
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server status 2>&1 | Out-Null
    $statusExit = $LASTEXITCODE
    Say "jetonsuz status cikis kodu: $statusExit"
    if ($statusExit -ne 2) { throw "jetonsuz status cikis kodu 2 olmali, $statusExit geldi" }

    # --- CLI: parola stdin ile giris ---
    Say "CLI login (--password-stdin)"
    $password | & (Join-Path $bin 'rustgamer-cli.exe') --server $server login --email $email --password-stdin 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "stdin ile login basarisiz" }
    & (Join-Path $bin 'rustgamer-cli.exe') --server $server status 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "yeniden login sonrasi status basarisiz" }
    Say "stdin ile giris calisiyor"

    Say "TUM TESTLER BASARILI"
}
finally {
    if ($serverProc -and -not $serverProc.HasExited) { Stop-Process -Id $serverProc.Id -Force }
}
