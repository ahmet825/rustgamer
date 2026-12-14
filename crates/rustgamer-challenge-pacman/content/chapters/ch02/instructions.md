# Bölüm 2 — Izgara

Oyunun her şeyi ızgara üzerindeki bir hücreyle adreslenir. Bu bölümde hücrenin
adresini (`GridPos`) ve hücrenin içeriğini (`Tile`) tanımlı tiplerin üzerinde
beklenen davranışları yazacaksın; sonraki bölümlerdeki labirent okuma, gezinme
ve puanlama kodları hep bu iki tipin üzerinden çalışır.

## Ne öğreneceksin

* Bir `struct` üzerinde `impl` bloğuyla ilişkili davranışlar yazmak
* `i32` koordinatlarla çalışırken işareti ve sınırı düşünmek
* Enum varyantlarını gruplamak için `matches!` makrosunu kullanmak
* İki koordinat arasındaki şehir (Manhattan) uzaklığını hesaplamak

## Görev

`src/grid.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `GridPos::stepped` — verilen yönde bir adım ilerlenmiş konumu döndür (sınır kontrolü yapma).
2. `GridPos::manhattan` — iki konum arasındaki şehir (Manhattan) uzaklığı: yatay ve dikey farkların mutlak değerlerinin toplamı.
3. `Tile::is_pellet` — karo yem içeriyor mu? Hem normal yem (`Pellet`) hem güçlendirici yem (`PowerPellet`) yem sayılır.
4. `Tile::is_walkable` — karo Pacman için yürünebilir mi? Duvar (`Wall`) ve hayalet evinin kapısı (`GhostDoor`) yürünebilir değildir; diğer karolar yürünebilirdir.

`GridPos::new(x, y)` hazır verilmiştir. `x` sütun (soldan sağa), `y` satır
(yukarıdan aşağı) numarasıdır ve `y` aşağı doğru artar — ekranda "yukarı"
demek `y`'yi azaltmak demektir.

`stepped` sınır kontrolü yapmaz: konum ızgaranın dışına düşebilir. Sınır
kontrolünü yapan katmanlar (labirent okuma ve gezinme) bunu sonradan ele alır.
`manhattan` ise her zaman negatif olmayan bir mesafe döndürür, yani iki
konumun arasındaki farkın işaretinden bağımsızdır.

Sık yapılan hatalar: `manhattan` içinde mutlak değer almayı unutmak
(mesafe negatif olamaz), `is_walkable` kontrolünde `GhostDoor` karosunu
"koridor" gibi saymak ve `is_pellet` kontrolünde yalnızca normal yemi kabul
etmek. `Tunnel` karosu yürünebilirdir ama yem değildir.

## Public API

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

impl GridPos {
    // Hazır: yeni koordinat.
    pub const fn new(x: i32, y: i32) -> Self;

    // Görevli fonksiyonlar:
    pub fn stepped(self, dir: Direction) -> GridPos;
    pub fn manhattan(self, other: GridPos) -> i32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tile {
    Wall,
    Empty,
    Pellet,
    PowerPellet,
    Tunnel,
    GhostDoor,
}

impl Tile {
    // Görevli fonksiyonlar:
    pub fn is_pellet(self) -> bool;
    pub fn is_walkable(self) -> bool;
}
```

## Örnek kullanım

```rust
use pacman_challenge::{Direction, GridPos, Tile};

let konum = GridPos::new(13, 23);
assert_eq!(konum.stepped(Direction::Right), GridPos::new(14, 23));
assert_eq!(konum.stepped(Direction::Up), GridPos::new(13, 22));
assert_eq!(konum.manhattan(GridPos::new(1, 1)), 34);
assert!(Tile::Pellet.is_pellet());
assert!(Tile::Pellet.is_walkable());
assert!(!Tile::Wall.is_walkable());
```

## İpuçları

* `stepped` için `Direction::dx()`/`Direction::dy()` yardımcılarını kullanabilirsin; Bölüm 1'de yazdığın fonksiyonlar tam olarak bunun için var.
* `manhattan` içinde `i32::abs` ya da `f64` yerine `.abs()` metodunu kullan; sonuç `i32` olmalı.
* `matches!` makrosu `is_pellet` ve `is_walkable` için tek satırlık çözümler: `matches!(self, Tile::Pellet | Tile::PowerPellet)`.
* `is_walkable` "duvar ve hayalet kapısı yürünemez" kuralını uygular; tünel yürünebilir bir yoldur.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* Dört yön için de `stepped` doğru komşu koordinatı döndürüyor, `Direction::None` için konum değişmiyor.
* `manhattan` negatif değer döndürmüyor ve konumları tersinden de aynı mesafeyi veriyor.
* `Pellet` ve `PowerPellet` için `is_pellet()` `true`, `Wall`/`GhostDoor` için `is_walkable()` `false`.
* `cargo test` çıktısında bölümün gizli testleri geçmiş görünüyor.
