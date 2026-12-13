# Bölüm 3 — Varlıklar

Oyunun aktörlerini tanımlayacaksın: Pacman, hayaletler ve dört hayaletin
karakteri (kişilikleri).

## Ne öğreneceksin

* Veri taşıyıcı (struct) tasarımı: her alan `pub` ve doğrudan erişilebilir.
* `enum` ile davranış modlarını modellemek.
* Saf fonksiyonlarla "karakter → davranış" eşlemesi kurmak.
* `const fn` ile derleme zamanında hesaplanan tablolar yazmak.

## Görev

`src/entities.rs` dosyasındaki fonksiyonların **gövdesini** uygula:

1. `GhostMode::is_frightened` — yalnızca `Frightened` modunda `true`.
2. `GhostPersonality::from_char` — menzil metnindeki karakteri kişiliğe çevirir:
   `K` → Blinky, `P` → Pinky, `M` → Inky, `T` → Clyde. Diğer karakterler için
   `None`.
3. `GhostPersonality::char` — kişiliğin menzil metnindeki karakteri (`from_char`
   ile ters yön).
4. `GhostPersonality::name` — hayaletin günlük adı: `"Blinky"`, `"Pinky"`,
   `"Inky"`, `"Clyde"`.
5. `GhostPersonality::scatter_target` — dağılma modundaki köşe hedefleri:
   Blinky sağ üst `(width - 2, 1)`, Pinky sol üst `(1, 1)`, Inky sağ alt
   `(width - 2, height - 2)`, Clyde sol alt `(1, height - 2)`.
6. `GhostPersonality::chase_target` — takip modundaki hedef:
   * Blinky, Pinky ve Clyde için hedef Pacman'ın konumudur,
   * Inky için hedef, Blinky'den Pacman'a olan vektörün iki katıdır
     (`pacman + 2 * (pacman - blinky)`).
7. `GhostPersonality::speed` — birim tikte kat edilen hücre sayısı. Blinky en
   hızlıdır; hızlar Blinky > Pinky > Inky > Clyde sırasındadır.

`Pacman::new` ve `Ghost::new` hazırdır: Pacman sola bakarak, hayaletler `Scatter`
modunda başlar.

## Public API

```rust
pub enum GhostMode { Scatter, Chase, Frightened, Eaten }
impl GhostMode {
    pub fn is_frightened(self) -> bool;
}

pub enum GhostPersonality { Blinky, Pinky, Inky, Clyde }
impl GhostPersonality {
    pub const ALL: [GhostPersonality; 4];
    pub fn from_char(ch: char) -> Option<Self>;
    pub fn char(self) -> char;
    pub fn name(self) -> &'static str;
    pub fn scatter_target(self, width: i32, height: i32) -> GridPos;
    pub fn chase_target(self, pacman: GridPos, blinky_pos: GridPos) -> GridPos;
    pub fn speed(self) -> f32;
}

pub struct Pacman {
    pub pos: GridPos,
    pub direction: Direction,
    pub desired: Direction,
    pub progress: f32,
}
impl Pacman {
    pub fn new(pos: GridPos) -> Self;
}

pub struct Ghost {
    pub personality: GhostPersonality,
    pub pos: GridPos,
    pub home: GridPos,
    pub direction: Direction,
    pub mode: GhostMode,
    pub progress: f32,
}
impl Ghost {
    pub fn new(personality: GhostPersonality, pos: GridPos) -> Self;
}
```

## Kişilik davranışları (klasik Pacman)

| Hayalet | Renk | Chase hedefi | Hız sırası |
|---|---|---|---|
| Blinky | kırmızı | doğrudan Pacman | 1 (en hızlı) |
| Pinky | pembe | Pacman'ın 4 hücre önü | 2 |
| Inky | mavi | Blinky ile köşeden köşeye | 3 |
| Clyde | turuncu | 8 hücre yakınsa kaçar | 4 (en yavaş) |

Not: `chase_target` imzası yalnızca iki konum alır; Pacman'ın baktığı yön
bilinmediği için Pinky'nin "4 hücre ön" kayması ve Clyde'nin "kaç" davranışı
**Bölüm 5**'teki `ai` modülünde uygulanır.

## Örnek kullanım

```rust
use pacman_challenge::{GhostPersonality, GridPos};

assert_eq!(GhostPersonality::from_char('K'), Some(GhostPersonality::Blinky));
assert_eq!(GhostPersonality::Blinky.name(), "Blinky");
assert_eq!(
    GhostPersonality::Inky.chase_target(GridPos::new(10, 10), GridPos::new(8, 10)),
    GridPos::new(14, 10)
);
```

## İpuçları

* `from_char` ve `char` birbirinin tersidir; `char` fonksiyonunu yazarken
  `from_char` ile eşleşen değerleri kullan.
* `chase_target` `const fn` değil, normal bir `fn`'dir (hesapta aritmetik var).
* Hız değerleri `f32` döndürür; sıralamayı `assert!` ile test edebilirsin.
* `World` ve `LevelSet` bu bölümde hazır gelir; `World::new(0, tohum)` ile
  dünyayı kurup hayaletlerin başlangıç durumunu inceleyebilirsin.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

Kontrol için: `World::new(0, 42)` ile oluşturulan dünyada 4 hayalet, 3 can,
240 normal yem ve 4 güçlendirici bulunmalıdır.

## Bittiğinde

* Dört hayaletin karakteri, adı, köşe hedefi, takip hedefi ve hızı doğru.
* `GhostMode::is_frightened` yalnızca korku modunda `true`.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 4 — Hareket ve Puanlama**'ya geç: Pacman ızgarada
yürüyecek, yemleri yiyecek ve puan kazanacak.
