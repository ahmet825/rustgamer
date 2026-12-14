# RustGamer

Klasik Pacman coding challenge'ı için bir öğrenci platformu: web arayüzü,
öğrenci CLI'sı ve sistem tarafı yerel CLI.

```
Kullanıcı sayfaya girer
      └─> Challenge seçer (Pacman, Snake, Pong)
              └─> Sistem yerel CLI ile GitHub reposunu kurar
                      └─> Bölüm unit testleri uygulanır
                              └─> Öğrenci CLI: download (bir kez) → ping → submit
```

## Bileşenler

| Bileşen | Yol | Ne yapar |
|---|---|---|
| Web sunucusu | `crates/rustgamer-server` | axum tabanlı sayfalar + JSON API, oturum, kayıt, değerlendirme |
| Öğrenci CLI | `crates/rustgamer-cli` | `login`, `download` (tek seferlik), `ping`, `submit`, `status`, `whoami`, `logout`, `doctor` |
| Sistem CLI | `crates/rustgamer-admin` | Repoyu kurar/push eder/klonlar (`gh` veya yerel git remote) |
| Challenge içeriği | `crates/rustgamer-challenge-pacman` | Starter kod, 11 bölüm, gizli unit testler, referans çözüm |
| Paylaşılan modeller | `crates/rustgamer-core` | Domain modelleri ve API sözleşmeleri |

## Kurulum

### Windows (winget)

```powershell
winget install --id RustGamer.RustGamer -e   # RustGamer CLI
winget install --id Git.Git -e               # git (klon + commit)
winget install --id Rustlang.Rustup -e       # Rust toolchain (cargo test için)
winget install --id GitHub.cli -e            # gh (yalnızca gerçek GitHub sağlayıcısı)
```

Aynı komutlar ve bağlantılar web arayüzünde de var: `/install` sayfası ve
ana sayfadaki "CLI kurulumu" paneli (tek tıkla kopyalanır).

### Kaynaktan

```powershell
cargo build --release --workspace
.\target\release\rustgamer-cli.exe --help
```

### winget paketi

Kaynak: <https://github.com/ahmet825/rustgamer> — release:
<https://github.com/ahmet825/rustgamer/releases/tag/v0.1.0>

`packaging/winget-pkgs/` klasörü, [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs)
deposundaki manifest ağacını birebir yansıtır (version + installer + locale).
`packaging/build-release.ps1` ise winget'e yüklenebilir paketi üretir:

```powershell
.\packaging\build-release.ps1 -Version 0.1.0 -UpdateManifest
# -> dist\rustgamer-cli-x86_64-pc-windows-msvc.zip + manifest SHA256 güncellenir

winget validate --manifest .\packaging\winget-pkgs\manifests\m\RustGamer\RustGamer\0.1.0
```

Ayrıntılı yayın adımları: `packaging/README.md`.

## Çalıştırma

```powershell
# 1) Derle
cargo build --workspace

# 2) Sunucuyu başlat
cargo run -p rustgamer-server

# 3) Tarayıcıda aç
#    http://127.0.0.1:8787
```

Sunucu varsayılan olarak `127.0.0.1:8787` adresinde dinler ve
`data/` dizininde veritabanını tutar.

### Ortam değişkenleri

Sunucu:

| Değişken | Varsayılan | Açıklama |
|---|---|---|
| `RUSTGAMER_BIND` | `127.0.0.1:8787` | Dinlenen adres |
| `RUSTGAMER_DATA_DIR` | `data` | Veritabanı dizini |
| `RUSTGAMER_WORKSPACE` | `data/repos` | Repo çalışma alanı |
| `RUSTGAMER_REPO_PROVIDER` | `local` | `local` veya `github` |
| `RUSTGAMER_ADMIN_BIN` | ikiliyle aynı dizin | Sistem CLI yolu |
| `RUSTGAMER_CONTENT_DIR` | paketin `content/` dizini | Challenge içeriği |
| `RUSTGAMER_WINGET_ID` | `RustGamer.RustGamer` | Arayüzde gösterilen CLI paket kimliği |
| `RUSTGAMER_GH_WINGET_ID` | `GitHub.cli` | `gh` paket kimliği |
| `RUSTGAMER_GIT_WINGET_ID` | `Git.Git` | `git` paket kimliği |
| `RUSTGAMER_RUST_WINGET_ID` | `Rustlang.Rustup` | Rust paket kimliği |

CLI:

| Değişken | Açıklama |
|---|---|
| `RUSTGAMER_SERVER` | Platform adresi (`--server` önceliklidir) |
| `RUSTGAMER_TOKEN` | Oturum jetonu (config dosyası önceliklidir) |
| `RUSTGAMER_EMAIL` | `login` için e-posta |
| `RUSTGAMER_PASSWORD` | `login` için parola |
| `RUSTGAMER_HOME` | Yapılandırma dizini (varsayılan `~/.rustgamer`) |

## GitHub reposu kurma

Varsayılan sağlayıcı `local`'dır: repo, `data/repos/<kullanıcı>/` altında
yerel bir bare git remote olarak kurulur. Böylece `gh` olmadan da tüm akış
(oluşturma → klonlama → push → pull → değerlendirme) çalışır.

Gerçek GitHub için:

```powershell
winget install --id GitHub.cli     # gh kurulumu
gh auth login                      # ya da panelden kişisel jeton kaydet

$env:RUSTGAMER_REPO_PROVIDER = "github"
cargo run -p rustgamer-server
```

`github` sağlayıcısında sistem CLI'si `gh repo create` ile gizli repo açar,
starter kodu içine yazar ve push eder. Kullanıcının kendi jetonu paneldeki
"GitHub jetonu" alanına kaydedilirse o jeton kullanılır, aksi halde `gh`
üzerindeki oturum kullanılır.

## Öğrenci akışı

```powershell
rustgamer login --email sen@ornek.com --password parola
rustgamer download            # starter kodu tek seferlik klonlar
cd pacman-challenge-ab12cd34

# ... kodunu yaz ...
cargo test                    # kendi testlerin

rustgamer ping                # ilerlemeyi bildirir, sunucu yeni bölümü push ederse söyler
rustgamer submit              # çözümü push eder ve bölüm testlerini çalıştırır
```

`download` **tek seferliktir**: ikinci çalıştırmada "zaten indirilmiş" der.
Yeni bölüm açıldığında sunucu kodu doğrudan GitHub reposuna push eder;
öğrenci sadece `git pull` yapar (CLI, bölüm geçilince `git pull` çalıştırır).

## CLI komutları

| Komut | Ne yapar |
|---|---|
| `rustgamer login` | Giriş yapar, jetonu `~/.rustgamer/config.json`'a yazar |
| `rustgamer download` | Starter kodu tek seferlik klonlar ve `.rustgamer.json` yazar |
| `rustgamer ping` | Yerel ilerlemeyi sunucuya bildirir |
| `rustgamer submit` | Çözümü commit/push eder, bölüm testlerini çalıştırır |
| `rustgamer status` | Kayıtları ve bölüm ilerlemesini gösterir |
| `rustgamer whoami` | Giriş yapılan hesabı gösterir |
| `rustgamer logout` | Oturum jetonunu siler |
| `rustgamer doctor` | Git/cargo/sunucu/yapılandırma kontrolü yapar |

Global seçenekler: `--server`, `--json`, `--timeout`, `--retries`.
`--json` ile çıktı makine okunur JSON olur (betik ve CI için).

Çıkış kodları: `0` başarılı, `1` genel hata, `2` kullanım/oturum hatası,
`3` ağ hatası, `4` kayıt bulunamadı.

CI örneği:

```powershell
$env:RUSTGAMER_HOME = "$PWD\.cli-home"
"parola" | rustgamer login --email ogrenci@ornek.com --password-stdin
rustgamer --json status | ConvertFrom-Json
```

## Bölümler (Pacman)

| # | Bölüm | Kapsam |
|---|---|---|
| 1 | Yönler | `Direction` ve temel yön mantığı |
| 2 | Izgara | `GridPos`, `Tile` — koordinatlar ve karo tipleri |
| 3 | Labirent Okuma | Metin labirentinin ayrıştırılması (`Maze::parse`) |
| 4 | Labirent Gezinme | Karo sorgulama, yürünebilirlik ve tünel sarması (`maze_ops`) |
| 5 | Varlıklar | `Pacman`, `Ghost`, hayalet kişilikleri |
| 6 | Korku Modu | Güçlendirici yemin hayaletleri korkutması |
| 7 | Puanlama | Yem toplama, puan ekleme, ekstra hayat |
| 8 | Hareket | Pacman'ın ızgarada ilerlemesi |
| 9 | Hayalet Zekâsı | Hedef seçimi, yön kararı, hayalet hareketi |
| 10 | Çarpışma ve Zafer | Can kaybı, hayalet yeme, menzil geçişi |
| 11 | Oyun Döngüsü | `Game::step` — tik ilerletme ve olay üretimi |

Her bölüm tek bir kaynak dosyaya karşılık gelir ve bir öncekinin üstüne
biner; bu yüzden her bölüm tek başına, birkaç dakikada tamamlanabilecek
küçüklüktedir.

Her bölümün gizli test dosyası platformda saklanır ve `submit` sırasında
öğrencinin reposunun klonuna eklenerek `cargo test` ile çalıştırılır.
Testlerin **içeriği** web sayfasında gösterilir, böylece öğrenci beklenen
davranışı bilir; testler reposunda bulunmaz.

## Değerlendirme nasıl çalışır

1. `submit` çağrısı gelir.
2. Sunucu öğrencinin reposunu klonlar.
3. Bölümün gizli test dosyası `tests/chapter_NN.rs` olarak yazılır.
4. `cargo test --no-run` ile derleme kontrolü yapılır; hata varsa derleme
   çıktısı öğrenciye döner.
5. `cargo test --test chapter_NN --no-fail-fast` çalıştırılır, sonuçlar
   ayrıştırılır.
6. Tüm testler geçtiyse bölüm "Geçildi" olur, sonraki bölüm açılır ve
   sonraki bölümün kodu öğrencinin reposuna push edilir.

## Geliştirme betikleri

| Betik | Ne yapar |
|---|---|
| `e2e-test.ps1` | Sunucuyu açar, kullanıcı kaydeder, challenge'a kaydeder (repo kurulur), CLI ile indirir, ping atar, üç bölümü çözüp gönderir, bölüm açılışını doğrular |
| `verify-starters.ps1` | Her bölümün başlangıç durumunun derlendiğini ve smoke testinin geçtiğini doğrular |
| `verify-chapters.ps1` | Bölüm başlangıç durumlarını **ve** gizli testlerin referans çözümle geçtiğini doğrular |

```powershell
.\e2e-test.ps1
.\verify-starters.ps1
.\verify-chapters.ps1
```

## Challenge içeriğinin doğrulanması

`crates/rustgamer-challenge-pacman/content/` altındaki içerik:

```text
content/
  manifest.json      bölüm ve dosya haritası
  project/           repo oluşturulurken kopyalanan kalıcı dosyalar
  chapters/chNN/     stub (öğrencinin yazacağı), instructions.md, tests.rs (gizli)
  reference/         bölümlerin tamamını çalışan referans uygulama
```

* `reference/` + her bölümün `tests.rs` dosyası → **120 gizli testin tamamı geçer**.
* Her bölümün başlangıç durumu (`project/` + o ana kadarki stub'lar) hatasız
  derlenir ve görünür `tests/smoke.rs` testini geçer; ilgili bölümün gizli
  testleri ise **başarısız** olur (stub'lar `todo!()`).

## Notlar

* **Klasik Pacman:** 28×31 arcade labirenti, tünel 14. satırda, 4 enerjizer,
  Blinky/Pinky/Inky/Clyde kişilikleri, scatter/chase, korku modu, 3 can ve
  10.000 puanda ekstra can.
* `gh` (GitHub CLI) kurulu değilse platform `local` sağlayıcısıyla çalışır:
  repo `data/repos/` altında yerel bir bare git remote olarak kurulur. Akış
  (oluşturma → klonlama → push → pull → değerlendirme) aynıdır.
* `crates/pacman-core` (eski oyun kütüphanesi) challenge için kullanılmaz;
  challenge kendi `content/reference/` uygulamasını kullanır. Yine de
  çalışma alanı sağlıklı kalsın diye eski kütüphanedeki üç hata düzeltildi:
  eksik Pinky başlangıç konumu, tünelden çıkış kontrolü ve Inky'nin iki kat
  vektör hesabı.

## Testler

```powershell
cargo test --workspace          # birim testleri
.\e2e-test.ps1                  # uçtan uca: kayıt → indir → ping → submit → yeni bölüm
.\verify-starters.ps1           # challenge başlangıç dosyalarının doğrulanması
```

`e2e-test.ps1` gerçek bir sunucu ayağ kaldırır, CLI'nin tüm komutlarını
(`login`, `download`, `ping`, `submit`, `status`, `whoami`, `logout`, `doctor`)
ve arayüzdeki winget kurulum linklerini doğrular.
