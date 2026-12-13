# Bölüm 6 — Oyun Döngüsü

Son bölüm: her şeyi birbirine bağlayıp oyunu tam bir döngü haline
getireceksin.

## Ne öğreneceksin

* Bir oyun döngüsünü adımlara bölmek (girdi → durum güncellemesi → olaylar).
* Durum makinesiyle oyun fazlarını yönetmek (Playing / Victory / GameOver).
* Saf yardımcı fonksiyonlarla (`resolve_collisions`, `check_level_complete`)
  karmaşık kuralları izole etmek.
* Değişkenleri `&mut` ile ödünç alarak, sahiplik kurallarını korumak.

## Görev

`src/game.rs` dosyasındaki üç gövdeyi uygula:

1. `Game::step` — bir tik ilerlet:
   * Oyun `Playing` fazında değilse hiçbir şey olmaz (boş olay listesi döner).
   * `world.tick` bir artar.
   * **Korku sayacı**: `frightened_ticks > 0` ise bir azalır; sıfırlandığında
     `Frightened` modundaki hayaletler `Chase` moduna döner.
   * **Pacman hareketi**: `move_pacman(&mut world, input, &mut events)`.
   * **Hayalet hareketi**: `move_ghosts(&mut world)`.
   * **Çarpışmalar**: `resolve_collisions(&mut world, &mut events)`.
   * **Menzil kontrolü**: `check_level_complete(&mut world, &mut events)`.
   * Adımda gerçekleşen olaylar `Vec<Event>` olarak döner.
2. `resolve_collisions` — çarpışmaları çöz:
   * Pacman'ın konumunda duran her hayalet için:
     * `Frightened` modundaysa hayalet yenir: modu `Eaten` olur, 200 puan eklenir
       (`add_score`) ve `Event::GhostEaten { ghost, points }` üretilir.
     * `Eaten` modundaysa hiçbir şey olmaz.
     * Diğer modlarda Pacman bir can kaybeder: can azalır ve
       `Event::PacmanDied { remaining_lives }` üretilir. Canlar bittiyse
       `phase = GameOver` yapılır ve `Event::GameOver` üretilir; kalmışsa
       konumlar başlangıca döner (`world.reset_positions()`).
3. `check_level_complete` — menzil kontrolü:
   * Labirentte toplanabilir kalem kalmadıysa (`collectibles_remaining() == 0`)
     `Event::LevelComplete { level_index }` üretilir.
   * Sonraki menzil varsa `level_index` bir artar, menzil yüklenir
     (`world.load_level()`) ve `Event::LevelStarted { level_index }` üretilir.
   * Son menzil de bittiyse `phase = Victory` yapılır ve `Event::Victory`
     üretilir.

`Game` struct'ı, kurucuları ve erişimcileri hazırdır.

## Public API

```rust
pub struct Game { /* World tutar */ }
impl Game {
    pub fn new(seed: u64) -> Self;
    pub fn with_level(level_index: usize, seed: u64) -> Self;
    pub fn step(&mut self, input: Direction) -> Vec<Event>;
    pub fn world(&self) -> &World;
    pub fn world_mut(&mut self) -> &mut World;
    pub fn score(&self) -> u32;
    pub fn lives(&self) -> u8;
    pub fn phase(&self) -> Phase;
    pub fn tick(&self) -> u64;
    pub fn pellets_remaining(&self) -> usize;
    pub fn level_index(&self) -> usize;
    pub fn level_count(&self) -> usize;
}

pub fn resolve_collisions(world: &mut World, events: &mut Vec<Event>);
pub fn check_level_complete(world: &mut World, events: &mut Vec<Event>);
```

## Adım sırası

```
korku sayacı → move_pacman → move_ghosts → resolve_collisions → check_level_complete
```

## Örnek kullanım

```rust
use pacman_challenge::{Direction, Game};

let mut game = Game::new(42);
let events = game.step(Direction::Left);

println!("puan: {}  olay sayısı: {}", game.score(), events.len());
assert_eq!(game.tick(), 1);
```

## İpuçları

* `Game` içindeki `world` alanına `self.world` ile erişirsin; `world()` ve
  `world_mut()` erişimcileri hazır.
* `Game`, `World`'e `Deref` eder: politikaya `policy.choose(game.world())`
  diyebilirsin.
* Çarpışma kontrolü **hareketler bittikten sonra** yapılır; yani hayalet
  `move_ghosts` ile yeni konuma geldikten sonra Pacman'la aynı hücrede mi
  bakılır.
* Can kaybedildiğinde `reset_positions()` çağrısı hem Pacman'ı hem hayaletleri
  başlangıca döndürür ve korku sayacını sıfırlar.
* Menzil bittiğinde `load_level()` labirenti yeniden yükler; yemler geri gelir.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

Kontrol için: tüm yemler temizlendiğinde menzil değişmeli, son menzilde
zafer olmalı, canlar bitince oyun `GameOver` olmalıdır. Aynı tohum iki kez
verildiğinde aynı oyun oynanmalıdır.

## Bittiğinde

* Oyun döngüsü doğru sırada çalışıyor ve olaylar üretiliyor.
* Çarpışmalar doğru sonuçlanıyor (yemek, ölüm, oyun sonu).
* Menzil geçişi ve zafer doğru çalışıyor.
* `cargo build` ve `cargo test` hatasız geçiyor.

**Challenge tamamlandı!** Artık elinde klasik Pacman'ın tamamı, sıfırdan
yazılmış bir Rust projesi olarak duruyor. Serbestçe değiştir, hızını
ayarla, yeni kişilikler ekle — oyun senin.
