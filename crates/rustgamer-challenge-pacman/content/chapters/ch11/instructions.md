# Bölüm 11 — Oyun Döngüsü

Bu bölümde bütün parçaları birbirine bağlayan son katmanı yazacaksın: `Game`
sarmalayıcısının bir tikte neyi ne sırayla çağırdığını. Oyun artık "bir tik
ilerle" komutuyla çalışacak; sen de o komutun hangi olayları ürettiğini
programcıya bildireceksin.

## Ne öğreneceksin

* Oyun döngüsünü adımlara bölmek ve sırayı korumak
* Korku sayacını merkezi olarak yönetmek
* Durum değişikliklerini `Event` listesiyle dışarıya bildirmek
* `Deref` ile ince bir cephe (facade) katmanı kurmak
* Oyun fazı (`Phase`) kontrolüyle oyunu durdurmak

## Görev

`src/game.rs` dosyasındaki şu metodun gövdesini uygula:

1. `Game::step` — Oyunu bir tik ilerletir ve o tikte gerçekleşen olayları
   `Vec<Event>` olarak döndürür.

Adımın sırası şudur:

1. **Korku sayacı** — `world.frightened_ticks` azalır. Sayı 0'a ulaştığında
   korku modundaki hayaletler `Chase` moduna döner.
2. **Pacman** — `move_pacman` çağrılır: yön güncellenir, konum ilerler, yem
   yenilir.
3. **Hayaletler** — `move_ghosts` çağrılır: her hayalet hedefine doğru bir
   adım atar.
4. **Çarpışmalar** — `resolve_collisions` çağrılır: aynı hücredeki hayalet
   yenilir ya da Pacman bir can kaybeder.
5. **Menzil** — `check_level_complete` çağrılır: yemler bittiyse sıradaki
   menzile geçilir ya da oyun zaferle biter.

Sıra önemlidir: önce korku sayacı çalışır, çünkü korku modunun bitişi o tikin
hareketini etkiler; çarpışma kontrolü Pacman ve hayaletler hareket ettikten
**sonra** yapılır, yoksa aynı hücrede olmaları hiç yakalanmaz. Menzil kontrolü
en sonda gelir, çünkü yem sayısı Pacman'ın hareketiyle değişir.

Adımın başında faz kontrolü vardır: oyun `Playing` fazında değilse hiçbir şey
olmaz ve boş bir vektör döner. Tik sayacı da yalnızca gerçekten oynanan
tiklerde artar.

Sık yapılan hata: korku sayacını azaltmayı unutmak veya hayaletleri `Chase`
moduna döndürmeyi atlamak. Bir diğer sık hata da olayları toplamak yerine
her adımda yeni vektör yaratmak; testler olay sırasını da kontrol eder.

## Public API

```rust
// src/game.rs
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
impl std::ops::Deref for Game {
    type Target = World;
}
```

## Örnek kullanım

```rust
use pacman_challenge::{Direction, Game, Phase};

let mut game = Game::new(42);

// Bir tik ilerlet: olaylar bu vektörde döner.
let events = game.step(Direction::Left);

assert_eq!(game.tick(), 1);
assert_eq!(game.phase(), Phase::Playing);
assert!(events.iter().any(|e| matches!(e, pacman_challenge::Event::PacmanMoved { .. })));
```

## İpuçları

* `step` yalnızca `Phase::Playing` iken iş yapar; aksi hâlde boş vektör
  döner ve tik sayacı artmaz.
* Korku sayacı sıfır olduğunda o adımda `Frightened` modundaki hayaletler
  `Chase` moduna döner.
* `world_mut()` testlerde durum kurmak için kullanılır; `world()` yalnızca
  okuma içindir.
* `Game`, `World`'e `Deref` ettiği için `policy.choose(&game)` gibi
  çağrılarda `&game.world()` yazman gerekmez.
* Olayları `Vec<Event>` olarak döndür; `step` sırasında eklediğin her olay
  aynı sırayla geri döner.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* Oyun `Playing` fazında değilken `step` boş vektör döndürüyor ve tik
  sayacını artırmıyor.
* Her adımda tik sayacı bir artıyor ve korku sayacı bir azalıyor.
* Korku sayacı bitince korku modundaki hayaletler `Chase` moduna dönüyor.
* Olaylar doğru sırada üretiliyor: önce Pacman'ın hareketi, sonra
  çarpışmalar, en sonda menzil kontrolü.
* Menzil tamamlandığında sıradaki menzil başlıyor, son menzilde oyun
  zaferle bitiyor.
