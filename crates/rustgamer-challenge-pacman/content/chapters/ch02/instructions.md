# Bölüm 2 — Labirent

Pacman'ın oynadığı alanı modelleyeceksin: koordinatlar, karo tipleri ve
metin olarak yazılmış labirentin ayrıştırılması.

## Ne öğreneceksin

* `Vec<Tile>` gibi düz bir veri yapısıyla ızgara modellemek.
* `Result` ve özel hata tipleriyle hata yönetimi (`?` operatörü).
* `char` ile `Tile` arasında eşleme tablosu kurmak.
* Kenar durumları: labirent dışı, tünel sarması, hayalet kapısı.

## Görev

`src/grid.rs` dosyasındaki fonksiyonların **gövdesini** uygula:

1. `GridPos::stepped` — yöne göre bir adım ilerlenmiş konum.
2. `GridPos::manhattan` — iki konum arasındaki şehir uzaklığı.
3. `Tile::is_pellet` — normal yem ve güçlendirici için `true`.
4. `Tile::is_walkable` — duvar ve hayalet kapısı için `false`.
5. `Maze::parse` — metin satırlarından labirenti çözümle. Satır uzunlukları
   eşit değilse `MazeError::RaggedRows`, bilinmeyen karakter varsa
   `MazeError::UnknownChar` döner. Başlangıç karakterleri (`@`, `K`, `P`, `M`,
   `T`) boş koridor olarak kaydedilir.
6. `Maze::parse_with_starts` — `parse` ile aynı işi yapar, ayrıca Pacman'ın
   başlangıç konumunu ve hayalet başlangıçlarını döndürür. Pacman başlangıcı
   yoksa `MazeError::MissingPacmanStart`; dört hayaletin (`K`, `P`, `M`, `T`)
   biri eksikse `MazeError::MissingGhostStart { ch }` döner.
7. `Maze::width`, `height`, `len`, `is_empty`, `tile_at`, `set_tile` — temel
   erişimciler. `tile_at` labirent dışındaki konumlarda `None` döner;
   `set_tile` labirent dışındaki konumları yok sayar.
8. `Maze::can_move` — hedef hücre yürünebilir mi? Labirentin dışına çıkılan tek
   geçerli yol tüneldir: bulunulan hücre tünel ise dışarı yöne hareket
   edilebilir.
9. `Maze::is_tunnel_edge` — konum tünel karosu mu?
10. `Maze::wrap` — bir adım sonrası konum; tünelden çıkarken karşı uca sarılır.
11. `Maze::pellets_remaining`, `power_pellets_remaining`,
    `collectibles_remaining` — kalan yem sayıları.
12. `Maze::iter_positions` — tüm hücreleri satır sırasıyla gezen iterator.

Tip tanımları, `MazeError` ve `Maze`'in alanları **hazırdır**; onlara dokunmana
gerek yoktur. `todo!()` içine sahte bir dönüş yazma.

## Public API

```rust
pub struct GridPos { pub x: i32, pub y: i32 }
impl GridPos {
    pub const fn new(x: i32, y: i32) -> Self;
    pub fn stepped(self, dir: Direction) -> GridPos;
    pub fn manhattan(self, other: GridPos) -> i32;
}

pub enum Tile { Wall, Empty, Pellet, PowerPellet, Tunnel, GhostDoor }
impl Tile {
    pub fn is_pellet(self) -> bool;
    pub fn is_walkable(self) -> bool;
}

pub struct Maze { /* ... */ }
impl Maze {
    pub fn parse(rows: &[String]) -> Result<Maze, MazeError>;
    pub fn parse_with_starts(rows: &[String]) -> Result<(Maze, GridPos, Vec<(char, GridPos)>), MazeError>;
    pub fn width(&self) -> usize;
    pub fn height(&self) -> usize;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn tile_at(&self, pos: GridPos) -> Option<Tile>;
    pub fn set_tile(&mut self, pos: GridPos, tile: Tile);
    pub fn can_move(&self, pos: GridPos, dir: Direction) -> bool;
    pub fn is_tunnel_edge(&self, pos: GridPos) -> bool;
    pub fn wrap(&self, pos: GridPos, dir: Direction) -> GridPos;
    pub fn pellets_remaining(&self) -> usize;
    pub fn power_pellets_remaining(&self) -> usize;
    pub fn collectibles_remaining(&self) -> usize;
    pub fn iter_positions(&self) -> impl Iterator<Item = GridPos> + '_;
}

pub enum MazeError {
    RaggedRows { expected: usize, actual: usize, row: usize },
    UnknownChar { row: usize, col: usize, ch: char },
    MissingPacmanStart,
    MissingGhostStart { ch: char },
}
```

## Labirent karakterleri

| Karakter | Anlam |
|---|---|
| `#` | duvar |
| `.` | normal yem |
| `o` | güçlendirici yem |
| `=` | tünel (14. satırda, iki ucu bağlar) |
| `-` | hayalet evinin kapısı |
| `@` | Pacman'ın başlangıç noktası |
| `K` `P` `M` `T` | Blinky, Pinky, Inky, Clyde başlangıç noktaları |
| ` ` | boş koridor |

## Örnek kullanım

```rust
use pacman_challenge::{Direction, GridPos, Maze};

let rows = vec!["=======".to_string(), "=@KPMT=".to_string(), "=======".to_string()];
let (maze, start, ghosts) = Maze::parse_with_starts(&rows).unwrap();

assert_eq!(start, GridPos::new(1, 1));
assert_eq!(ghosts.len(), 4);
assert_eq!(maze.wrap(GridPos::new(0, 1), Direction::Left), GridPos::new(6, 1));
assert!(maze.can_move(start, Direction::Right));
```

## İpuçları

* `chars().count()` ile satır uzunluğunu ölç; `row.chars()` ile karakterleri
  sırayla gez.
* Karo dizisi satır sırasıyla düz tutulur: `tiles[y * width + x]`.
* `parse` ve `parse_with_starts` ortak bir yardımcı fonksiyona yaslanabilir;
  ikisi de aynı ayrıştırma kurallarını uygular.
* Hata sırası önemlidir: satır uzunluğu → bilinmeyen karakter → Pacman
  başlangıcı → hayalet başlangıcı.
* `LevelSet::builtin()` hazır gelen klasik labirenti (28×31) verir; onu
  çözümleyip sayıları kontrol edebilirsin.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

Kontrol için: klasik labirent 28 sütun × 31 satır olmalı, 240 normal yem ve
4 güçlendirici içermeli, tünel 14. satırda bulunmalıdır.

## Bittiğinde

* Metin labirent hatalı satır/karakter durumlarında doğru hata tiplerini
  döndürüyor.
* `can_move` ve `wrap` tünel sarmasını doğru uyguluyor.
* Yem sayıları doğru ve `set_tile` sayıları güncelliyor.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 3 — Varlıklar**'a geç: Pacman'ı ve dört hayaleti, kişilik
davranışlarıyla birlikte tanımlayacaksın.
