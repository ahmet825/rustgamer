# Bölüm 7 — Puanlama

Pacman bir hücreye girdiğinde oradaki yemi yer, puan kazanır ve puan eşiğini
aşınca ekstra hayat kazanır. Bu bölümde yem toplama ile puan ekleme kurallarını
yazacaksın.

## Ne öğreneceksin

* Olay (event) tabanlı bir oyun akışı kurmak: durumu değiştir, ne olduğunu
  `Event` ile bildir.
* Sabitlerle oyun ayarlarını tanımlamak (`PELLET_POINTS`, ...).
* "Eşik aşıldı mı?" sorusunu döngüyle yanıtlamak ve bir sonraki eşiği
  ilerletmek.
* Durumu değiştiren fonksiyonlarda olayları dışarıdan geçirilen vektöre yazmak.

## Görev

`src/scoring.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `eat_at` — verilen konumdaki yemi yer:
   * Konumda normal yem (`Tile::Pellet`) varsa karo `Tile::Empty` olur,
     `PELLET_POINTS` puan eklenir ve `Event::PelletEaten { pos, points }` olayı
     yazılır.
   * Konumda güçlendirici yem (`Tile::PowerPellet`) varsa karo `Tile::Empty` olur,
     `POWER_PELLET_POINTS` puan eklenir, `Event::PowerPelletEaten { pos, points }`
     olayı yazılır ve hayaletler korku moduna alınır (`frighten_ghosts(world)`).
   * Diğer karolarda (boş koridor, duvar, tünel, hayalet kapısı) hiçbir şey olmaz.
2. `add_score` — puana ekler ve gerekiyorsa ekstra hayat verir:
   * `world.score` değerine `points` eklenir.
   * `world.score`, `world.next_extra_life` eşiğine ulaştığında ya da eşiği
     aştığında bir ekstra hayat verilir: `world.lives` bir artar,
     `world.next_extra_life` eşiği `EXTRA_LIFE_THRESHOLD` kadar ilerler ve
     `Event::ExtraLife { lives }` olayı yazılır.

`PELLET_POINTS`, `POWER_PELLET_POINTS` ve `GHOST_POINTS` sabitleri **hazırdır**;
değiştirme. `GHOST_POINTS` bu bölümde kullanılmaz; hayalet yendiğinde devreye girer.

Sık yapılan hatalar: güçlendirici yemde hayaletleri korku moduna almayı unutmak;
ekstra hayat kontrolünü tek seferlik `if` ile yazmak (puan birden fazla eşiği aynı
anda aşabilir, `while` gerekir); ekstra hayat verildikten sonra
`world.next_extra_life` değerini ilerletmemek (aksi hâlde aynı eşik için tekrar
ekstra hayat verilir).

## Public API

```rust
pub const PELLET_POINTS: u32 = 10;
pub const POWER_PELLET_POINTS: u32 = 50;
pub const GHOST_POINTS: u32 = 200;

pub fn eat_at(world: &mut World, pos: GridPos, events: &mut Vec<Event>);
pub fn add_score(world: &mut World, points: u32, events: &mut Vec<Event>);
```

## Örnek kullanım

```rust
use pacman_challenge::{eat_at, Event, GridPos, Tile, World};

let mut world = World::new(0, 42);
let mut events: Vec<Event> = Vec::new();

let pos = GridPos::new(1, 1);
world.maze.set_tile(pos, Tile::Pellet);
eat_at(&mut world, pos, &mut events);

assert_eq!(world.score, 10);
assert_eq!(world.maze.tile_at(pos), Some(Tile::Empty));
assert!(events
    .iter()
    .any(|e| matches!(e, Event::PelletEaten { .. })));
```

## İpuçları

* `world.maze.tile_at(pos)` labirent dışındaki konumlar için `None` döner; o durumda
  hiçbir şey yapılmaz.
* `world.maze.set_tile(pos, tile)` ile test düzeni kurabilirsin.
* Olayları verilen `events` vektörüne `push` et; vektör başta boş gelir.
* `EXTRA_LIFE_THRESHOLD` ve `STARTING_LIVES` sabitleri hazırdır.
* `Event::ExtraLife { lives }` alanı, ekstra hayattan sonraki toplam can sayısıdır.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

`cargo run` demoyu başlatır: yem yendiğinde puanın ve olayların nasıl değiştiğini
görürsün.

## Bittiğinde

* Normal yem 10 puan ekliyor, karo boşalıyor ve `PelletEaten` olayı yazılıyor.
* Güçlendirici yem 50 puan ekliyor, karo boşalıyor, `PowerPelletEaten` olayı
  yazılıyor ve hayaletler korku moduna giriyor.
* Yem olmayan karoda puan ve olay üretilmiyor; ekstra hayat eşiği aşıldığında can
  artıyor ve `ExtraLife` olayı yazılıyor.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 8 — Hareket**'e geç: Pacman'ın ızgarada ilerlemesini
yazacaksın.
