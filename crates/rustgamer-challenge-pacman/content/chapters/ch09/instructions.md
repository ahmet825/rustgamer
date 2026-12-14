# Bölüm 9 — Hayalet Zekâsı

Bu bölümde hayaletlerin beyinlerini yazacaksın: her hayaletin hedefi neden
belirli bir hücre, o hedefe giderken hangi yönü seçiyor ve korku modunda
neden rastgele kaçıyor. Klasik Pacman'ın dört hayaletinin her biri farklı bir
kişilikle davranır; bu davranışı tek bir yerde toplamak oyunu "akıllı" gösterir.

## Ne öğreneceksin

* Hayaletin davranış modu (`Scatter`, `Chase`, `Frightened`, `Eaten`) ile
  kişiliğini (`GhostPersonality`) ayırmak
* Manhattan uzaklığıyla "hedefe en yakın yön" seçmek
* Eşit mesafede yön sırasının (`Direction::ALL`) neden önemli olduğunu görmek
* Deterministic rastgelelikle korku modundaki kaçışı modellemek
* Kısmi hızla (`progress`) hayaletlerin farklı hızlarda ilerlemesini sağlamak

## Görev

`src/ai.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `ghost_target` — Hayaletin moduna ve kişiliğine göre hedeflediği hücreyi
   döndürür.
2. `choose_ghost_direction` — Aday yönler arasından hedefe en yakın ya da
   korku modunda rastgele bir yön seçer.
3. `move_ghosts` — Tüm hayaletleri birer hücre ilerletir, yönlerini günceller
   ve evine dönen hayaleti `Scatter` moduna geri çevirir.

Önce hedefi belirle, sonra yönü seç. Hedef hücre modun kendisinden gelir:
`Scatter` modunda hayalet kendi köşesine dağılır, `Chase` modunda kişiliğe
özgü hedefi kullanır, `Frightened` modunda hedef hayaletin kendi konumudur
(kısaca rastgele kaçar), `Eaten` modunda ise evidir.

Chase modundaki kişilikler şöyle davranır:

| Hayalet | Karakter | Dağılma köşesi | Takip hedefi |
|---|---|---|---|
| **Blinky** (kırmızı) | `K` | sağ üst | Pacman'ın bulunduğu hücre |
| **Pinky** (pembe) | `P` | sol üst | Pacman'ın baktığı yönün 4 hücre önü |
| **Inky** (mavi) | `M` | sağ alt | Blinky'den Pacman'a olan vektörün iki katı |
| **Clyde** (turuncu) | `T` | sol alt | Pacman 8 hücreden uzaksa Pacman, aksi hâlde kendi köşesi |

Yön seçiminde iki kural var: normal modda hayalet **dönüş yolunu** (yani
bulunduğu yönün tersini) seçmez, korku modunda ise bu yasak kalkar ve yön
`world.rng.gen_range(...)` ile rastgele seçilir. Aday yön kalmazsa hayalet
zorla ters yöne döner; o da kapalıysa hiç hareket etmez. Adaylar arasında
hedefe en yakın olan seçilir; uzaklıklar eşitse `Direction::ALL` sırasındaki
ilk yön kazanır (yukarı, aşağı, sol, sağ).

Sık yapılan hata: hedefi seçerken hayaletin *kendi* konumunu değil, hedef
hücreyi kullanmak. Bir başka sık hata da korku modunda ters yönü yasaklamak;
korku modunda hayalet her yöne dönebilir.

## Public API

```rust
// src/ai.rs
pub const CLYDE_FLEE_DISTANCE: i32;
pub const PINKY_LOOKAHEAD: i32;
pub fn ghost_target(world: &World, index: usize) -> GridPos;
pub fn choose_ghost_direction(world: &World, index: usize) -> Option<Direction>;
pub fn move_ghosts(world: &mut World);

// hazır yardımcılar
impl GhostPersonality {
    pub const ALL: [GhostPersonality; 4];
    pub fn scatter_target(self, width: i32, height: i32) -> GridPos;
    pub fn chase_target(self, pacman: GridPos, blinky_pos: GridPos) -> GridPos;
    pub fn speed(self) -> f32;
}
impl Ghost {
    pub personality: GhostPersonality;
    pub pos: GridPos;
    pub home: GridPos;
    pub direction: Direction;
    pub mode: GhostMode;
    pub progress: f32;
}
impl GridPos {
    pub fn manhattan(self, other: GridPos) -> i32;
}
impl Rng {
    pub fn gen_range(&self, range: usize) -> usize;
}
```

## Örnek kullanım

```rust
use pacman_challenge::{
    choose_ghost_direction, ghost_target, GhostPersonality, GridPos, World,
};

let world = World::new(0, 42);
let blinky = world
    .ghosts
    .iter()
    .position(|g| g.personality == GhostPersonality::Blinky)
    .expect("Blinky her menzilde var");

// Blinky dağılma modunda kendi köşesini hedefler.
assert_eq!(ghost_target(&world, blinky), GridPos::new(26, 1));

// Takip modunda hedefe en yakın yönü seçer.
let yon = choose_ghost_direction(&world, blinky);
assert!(yon.is_some());
```

## İpuçları

* `ghost_target` yalnızca hedefi hesaplar; yön seçimi yapmaz.
* Inky'nin hedefi "Pacman'ın konumu" değildir; Blinky'nin konumu da
  hedef hesabına katılır.
* Clyde'nin kaçma kararı **kendi konumuna** bağlıdır: Pacman'a olan
  Manhattan uzaklığı 8'den büyükse Pacman'ı, değilse köşesini hedefler.
* Korku modunda `world.rng` kullanılır; aynı tohum aynı oyunu üretir.
* Hayaletler Pacman'ın giremediği hayalet kapısından geçebilir; yön
  adaylarını `ghost_can_move` ile süz.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* Dört hayaletin de `Scatter` modunda kendi köşesini hedefliyor.
* `Chase` modunda Blinky, Pinky, Inky ve Clyde tablodaki hedefe göre
  davranıyor.
* Korku modunda hayalet rastgele bir yön seçiyor, `Eaten` modunda evine
  dönüyor.
* Normal modda hayalet dönüş yolunu seçmiyor; hedefe en yakın yönü seçiyor.
* Hayaletler hızlarına göre ilerliyor ve evine dönünce `Scatter` moduna
  geri dönüyor.
