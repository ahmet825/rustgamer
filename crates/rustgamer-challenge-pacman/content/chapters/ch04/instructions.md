# Bölüm 4 — Hareket ve Puanlama

Pacman artık ızgarada yürüyecek, yemleri yiyecek ve puan kazanacak. Bu bölüm
oyunun "fizik" katmanıdır.

## Ne öğreneceksin

* Değişken (mutable) referansla bir dünyayı güncellemek.
* Olay (event) listesi üretmek: fonksiyonlar ne yaptıklarını `Vec<Event>` ile
  bildirir.
* Klasik oyun hareketi: "ters yönse anında dön, yoksa yol varsa dön".
* Hız biriktirme (`progress`) ile kesirli hızları desteklemek.

## Görev

`src/movement.rs` dosyasındaki üç fonksiyonun **gövdesini** uygula:

1. `move_pacman` — girdi yönünü işle ve Pacman'ı ilerlet:
   * Girdi hareket eden bir yönse `world.pacman.desired` olarak kaydedilir.
   * İstenen yön mevcut yönün **tersi** ise anında dönülür.
   * Tersi değilse, hedef yöne **yol varsa** yön değiştirilir; yol yoksa yön
     korunur.
   * `world.pacman.progress` değerine `world.level().pacman_speed` eklenir.
     Toplam 1'in altındaysa bu turda hücre değiştirilmez.
   * Bir hücrelik adım tamamlanınca hareket yönünde bir adım atılır; hedef
     hücre duvar/kapı ise durulur (`PacmanMoved` olayı üretilmez).
   * Konum `maze.wrap` ile hesaplanır (tünelde karşı uca sarılır) ve
     `Event::PacmanMoved { from, to }` olayı eklenir.
   * Yeni hücreye girildiğinde `eat_at` çağrılır.
2. `eat_at` — konumdaki yemi ye:
   * Normal yem: karo boşalır, 10 puan eklenir, `Event::PelletEaten` üretilir.
   * Güçlendirici: karo boşalır, 50 puan eklenir, `Event::PowerPelletEaten`
     üretilir; `world.frightened_ticks` değeri
     `fright_seconds * TICKS_PER_SECOND` olur ve hayaletler `Frightened`
     moduna geçer (evine dönen `Eaten` hayaletleri hariç).
   * Diğer karolar için hiçbir şey olmaz.
3. `add_score` — puanı ekle ve ekstra can ver:
   * `world.score` artar.
   * Puan `world.next_extra_life` eşiğine ulaştığında (başlangıçta 10000) bir
     ekstra can verilir, eşik 10000 daha artar ve `Event::ExtraLife { lives }`
     olayı üretilir.
   * Eşiği birden fazla aşan durumlar da doğru şekilde ele alınır.

Hazır verilen `frighten_ghosts` yardımcısını kullanabilirsin.

## Public API

```rust
pub const PELLET_POINTS: u32 = 10;
pub const POWER_PELLET_POINTS: u32 = 50;
pub const GHOST_POINTS: u32 = 200;

pub fn move_pacman(world: &mut World, input: Direction, events: &mut Vec<Event>);
pub fn eat_at(world: &mut World, pos: GridPos, events: &mut Vec<Event>);
pub fn add_score(world: &mut World, points: u32, events: &mut Vec<Event>);
```

## Örnek kullanım

```rust
use pacman_challenge::{move_pacman, Direction, Event, World};

let mut world = World::new(0, 42);
let mut events: Vec<Event> = Vec::new();

move_pacman(&mut world, Direction::Left, &mut events);

assert_eq!(world.score, 10);
assert!(events.contains(&Event::PelletEaten {
    pos: GridPos::new(13, 23),
    points: 10
}));
```

## İpuçları

* `world.pacman.desired` "bekleyen komut" alanıdır; ters yön kontrolünde
  `direction.is_opposite(desired)` kullanılır.
* `progress` alanı `f32`'dir; 1.0'a ulaşınca tam bir hücre harcanır.
* Olayları `events.push(...)` ile ekle; `events` vektörünü temizlemek sana
  kalmaz (çağıran taraf yönetir).
* `world.level().pacman_speed` değeri menzile göre değişebilir; hızı buradan
  okumayı unutma.
* Tıkanma (duvar) kontrolünü `world.maze.can_move(...)` ile yap.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

Kontrol için: Pacman başlangıçta sola bakıyor; sola giderken (13, 23) hücresindeki
yemi yiyip 10 puan kazanmalı, 1. satırın 1. sütunundaki güçlendiriciyi yediğinde
hayaletler korku moduna geçmeli.

## Bittiğinde

* Pacman duvara çarparsa duruyor, tünelden geçiyor ve ters yönde anında dönüyor.
* Yemler 10, güçlendiriciler 50 puan kazandırıyor ve karo boşalıyor.
* 10000 puanda ekstra can veriliyor.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 5 — Hayaletler**'e geç: hayaletlerin nasıl karar verdiğini
yazacaksın.
