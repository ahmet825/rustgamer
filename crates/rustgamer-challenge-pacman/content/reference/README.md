# RustGamer — Klasik Pacman (Referans Uygulama)

Bu klasör, "Klasik Pacman" coding challenge'ının **çalışan referans
çözümüdür**: on bir bölümün tüm görevleri doğru uygulanmış hâlde bulunur.
Bölümlerin gizli testleri (`tests/chapter_NN.rs`) bu proje karşısında geçer.

## Çalıştırma

```bash
cargo build
cargo test
cargo run --release      # terminal demosu: labirenti çizer, greedy oyuncu oynar
```

Harici bağımlılık yoktur; yalnızca Rust standart kütüphanesi kullanılır.

## Modüller

| Modül | Sorumluluk |
|---|---|
| `direction` | `Direction` tipi: eksen deltaları, ters yön kontrolü |
| `grid` | `GridPos`, `Tile`: koordinatlar ve karo tipleri |
| `maze` | `Maze`, `MazeError`: metin labirentinin çözümlenmesi |
| `maze_ops` | `Maze` metotları: karo sorgulama, yürünebilirlik, tünel sarması |
| `entities` | `Pacman`, `Ghost`, `GhostMode`, `GhostPersonality` |
| `level` | `Level` / `LevelSet`: klasik 28×31 labirent ve menzil parametreleri |
| `rng` | Deterministik sözde rastgele sayı üreteci (SplitMix64 + xorshift64*) |
| `world` | `World`, `Phase`, `Event`: oyunun değişken durumu |
| `policy` | `Policy` trait'i, `GreedyPolicy`, `RandomPolicy` |
| `fright` | Korku modu: güçlendirici yemin hayaletleri korkutması |
| `scoring` | Yem toplama, puan ekleme, ekstra can |
| `movement` | Pacman'ın ızgarada ilerlemesi |
| `ai` | Hayalet hedefleri, yön seçimi, hayalet hareketi |
| `collision` | Çarpışmalar, can kaybı, menzil geçişi, zafer |
| `game` | `Game`: tik ilerletme ve olay üretimi |

## Klasik Pacman kuralları

* Labirent **28 sütun × 31 satır**; **14. satırda tünel** vardır ve labirentin
  iki ucu birbirine bağlıdır (kenarlardan geçilir).
* Klasik dağılımda **240 normal yem** ve **4 güçlendirici** bulunur
  (toplam 244 toplanabilir kalem).
* Puanlar: normal yem **10**, güçlendirici **50**, hayalet **200**.
* **10000** puanda bir ekstra can; oyun **3** canla başlar.
* Dört hayalet:
  * **Blinky** (kırmızı) — en hızlı, doğrudan Pacman'ı hedefler.
  * **Pinky** (pembe) — Pacman'ın baktığı yönün 4 hücre önünü hedefler.
  * **Inky** (mavi) — Blinky ile birlikte köşeden köşeye hesaplar
    (`pacman + 2 * (pacman - blinky)`).
  * **Clyde** (turuncu) — Pacman'a 8 hücreden yakınsa köşesine kaçar.
* Hayalet modları: **Scatter / Chase / Frightened / Eaten**.

## Notlar

* `Maze::pellets_remaining()` **normal** yemleri, `power_pellets_remaining()`
  güçlendiricileri, `collectibles_remaining()` ise toplam toplanabilir kalemleri
  sayar. Menzil bitişi `collectibles_remaining()` üzerinden kontrol edilir.
* `Policy::choose` imzası `&World` alır; `Game` türü `World`'e `Deref` ettiği
  için `policy.choose(&game)` de çalışır.
* `Rng` hücre içi değişken (interior mutability) kullanır; bu sayede `&World`
  alan fonksiyonlar da dünyanın üretecinden yararlanabilir.
