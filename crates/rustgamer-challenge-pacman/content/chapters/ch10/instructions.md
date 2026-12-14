# Bölüm 10 — Çarpışma ve Zafer

Bu bölümde oyunun sonucunu belirleyen iki kararı yazacaksın: Pacman bir
hayalete çarptığında ne olacak ve labirentte yem kalmayınca oyun nasıl
bitecek. Buraya kadar birlikte yürüttüğün hareket ve yapay zekâ mantığı burada
puana, cana ve menzile dönüşüyor.

## Ne öğreneceksin

* Hayaletin moduna göre çarpışmanın farklı sonuçlar üretmesi
* Olay üreterek oyunun durumunu dışarıya bildirmek
* `saturating_sub` ile can sayısını güvenli azaltmak
* Can bittiğinde oyunu bitirmek, kaldığında başlangıca döndürmek
* Menzil geçişinde olay sırasını (`LevelComplete` → `LevelStarted`) korumak

## Görev

`src/collision.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `resolve_collisions` — Pacman ile aynı hücredeki hayaleti değerlendirir:
   korku modundaysa hayleti yer ve puan kazandırır, evine dönen haylete
   dokunmaz, diğer durumlarda Pacman bir can kaybeder.
2. `check_level_complete` — Menzilde toplanacak yem kalmadıysa menzili
   tamamlar ve sıradaki menzile geçer ya da oyunu zaferle bitirir.

Çarpışma kontrolü hayaletin **moduna** bakar. `Frightened` modundaki haylet
yenilir: modu `Eaten` olur, `add_score` ile `GHOST_POINTS` (200) puan eklenir
ve `Event::GhostEaten` üretilir. `Eaten` modundaki haylet evine dönerken
Pacman'a dokunmaz; bu yüzden hiçbir şey olmaz. Diğer modlarda (`Scatter` ve
`Chase`) Pacman bir can kaybeder: `world.lives` bir azalır ve
`Event::PacmanDied` üretilir. Can 0'a düşerse faz `GameOver` olur ve
`Event::GameOver` üretilir; can kaldıysa `world.reset_positions()` çağrılır
ve işlem orada biter.

Menzil kontrolü `world.maze.collectibles_remaining()` değerine bakar. Sıfır
değilse hiçbir şey olmaz. Sıfırsa `Event::LevelComplete` üretilir; ardından
sırada başka bir menzil varsa `level_index` bir artırılır, `world.load_level()`
çağrılır ve `Event::LevelStarted` üretilir. Bu son menzilse faz `Victory`
olur ve `Event::Victory` üretilir.

Sık yapılan hata: çarpışmada canı azaltıp kontrolü sürdürmek. Bir can
kaybedildiğinde o turdaki diğer hayaletler de işlenmemeli; oyuncu tek bir
çarpışmayla tek bir can kaybetmelidir. Diğer sık hata da `Eaten` modundaki
haylete dokunmak: evine dönen haylet ölü sayılır.

## Public API

```rust
// src/collision.rs
pub fn resolve_collisions(world: &mut World, events: &mut Vec<Event>);
pub fn check_level_complete(world: &mut World, events: &mut Vec<Event>);

// hazır yardımcılar
pub const GHOST_POINTS: u32;
pub fn add_score(world: &mut World, points: u32, events: &mut Vec<Event>);
impl World {
    pub lives: u8;
    pub phase: Phase;
    pub level_index: usize;
    pub fn level_count(&self) -> usize;
    pub fn load_level(&mut self);
    pub fn reset_positions(&mut self);
}
impl Maze {
    pub fn collectibles_remaining(&self) -> usize;
}
```

## Örnek kullanım

```rust
use pacman_challenge::{resolve_collisions, Event, GhostMode, World};

let mut world = World::new(0, 42);
let mut events: Vec<Event> = Vec::new();

// Hayalet korku modundaysa yenilir.
world.ghosts[0].mode = GhostMode::Frightened;
world.ghosts[0].pos = world.pacman.pos;

resolve_collisions(&mut world, &mut events);

assert_eq!(world.ghosts[0].mode, GhostMode::Eaten);
assert!(events.iter().any(|e| matches!(e, Event::GhostEaten { .. })));
```

## İpuçları

* `world.lives` `u8` tipinde; `saturating_sub(1)` kullanmak 0'ın altına
  düşmeyi engeller.
* Çarpışmada ölüm olursa döngüden hemen çık; aynı adımda ikinci bir ölüm
  üretme.
* `check_level_complete` yalnızca `collectibles_remaining()` sıfır olduğunda
  çalışır; güçlendirici yemler de bu sayıya dâhildir.
* `load_level()` yalnızca menzili ve konumları sıfırlar; puana ve canlara
  dokunmaz.
* Zafer, son menzilin de tamamlanmasıyla olur; orta menzillerde `Victory`
  üretme.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* Korku modundaki haylet yeniliyor, puan artıyor ve `GhostEaten` üretiliyor.
* `Eaten` modundaki haylet Pacman'a dokunmuyor.
* Normal moddaki çarpışma bir can götürüyor ve `PacmanDied` üretiliyor.
* Canlar bitince oyun `GameOver` fazına geçiyor, kaldığında konumlar
  başlangıca dönüyor.
* Yemler bitince menzil tamamlanıyor, sıradaki menzil başlıyor ya da oyun
  zaferle bitiyor.
