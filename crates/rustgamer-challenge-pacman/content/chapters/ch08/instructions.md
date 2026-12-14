# Bölüm 8 — Hareket

Bu bölümde Pacman'ın ızgarada yürüyüşünü yazacaksın: oyuncunun bastığı yön
nasıl saklanır, duvara çarpınca nasıl durulur ve tünelden geçerken konum nasıl
sarılır. Önceki bölümlerde kurduğun labirent, varlıklar ve puanlama bu
bölümde ilk kez birbirine bağlanır; oyunun "canlı" hissi burada başlar.

## Ne öğreneceksin

* Girdi yönü ile "istenen yön" (`desired`) arasındaki farkı ayırmak
* Terse yönde anında dönüş kuralını uygulamak
* Kısmi hız (`progress`) biriktirerek hücre adımlarını zamanlamak
* Tünelden geçerken koordinatı sarmak (`Maze::wrap`)
* Olay (`Event`) üretmekle oyunu "gözlenebilir" hâle getirmek

## Görev

`src/movement.rs` dosyasındaki şu fonksiyonun gövdesini uygula:

1. `move_pacman` — Pacman'ı bir tik ilerletir: yön güncellemesi, duvar
   kontrolü, konum güncellemesi, `PacmanMoved` olayı ve yeme işlemini yapar.

Hareket iki farklı bilgiye dayanır: `input` oyuncunun bu tikte bastığı tuş,
`desired` ise "en son geçerli komut". Yön değiştirme kuralı şudur: istenen
yön mevcut yönün **tersi** ise anında dönülür (klasik Pacman'daki "geri dön"
hissi); değilse yalnızca o yöne yol varsa dönülür. Yani duvara bakan bir
oyuncu istediği yönü `desired` olarak saklar, ama oraya varınca yön değişmez.

İlerleme hızı `world.level().pacman_speed` değeridir ve `world.pacman.progress`
üzerinde birikir. `progress` 1.0'ın altındaysa o tikte hücre değiştirilmez;
1.0'a ulaştığında bir hücrelik adım düşülür ve yalnızca o zaman konum
güncellenir. Duvara çarpıldığında `progress` sıfırlanır ama yön **değişmez**:
Pacman duvara bakıp durur, yönü korur.

Konum güncellenirken `world.maze.wrap` kullanılır; bu, labirentin sağ
kenarından çıkıp sol kenarından giren tüneli otomatik olarak sarar. Yeni
konuma geldikten sonra `Event::PacmanMoved { from, to }` olayı eklenir ve
`scoring::eat_at` çağrılarak o hücredeki yem yenir.

## Public API

```rust
// src/movement.rs
pub fn move_pacman(world: &mut World, input: Direction, events: &mut Vec<Event>);

// src/world.rs (hazır)
impl World {
    pub fn level(&self) -> &Level;
}
impl Pacman {
    pub pos: GridPos,
    pub direction: Direction,
    pub desired: Direction,
    pub progress: f32,
}
impl Maze {
    pub fn can_move(&self, pos: GridPos, dir: Direction) -> bool;
    pub fn wrap(&self, pos: GridPos, dir: Direction) -> GridPos;
}
impl Direction {
    pub const ALL: [Direction; 4];
    pub fn is_moving(self) -> bool;
    pub fn is_opposite(self, other: Direction) -> bool;
}
pub fn eat_at(world: &mut World, pos: GridPos, events: &mut Vec<Event>);
```

## Örnek kullanım

```rust
use pacman_challenge::{move_pacman, Direction, Event, World};

let mut world = World::new(0, 42);
let mut events: Vec<Event> = Vec::new();

// Oyuncu sola bastı: Pacman bir hücre ilerler ve yem yer.
move_pacman(&mut world, Direction::Left, &mut events);

assert_eq!(world.pacman.pos, pacman_challenge::GridPos::new(12, 23));
assert!(events.iter().any(|e| matches!(e, Event::PacmanMoved { .. })));
```

## İpuçları

* `input` `Direction::None` ise `desired` **değiştirilmez**; yalnızca hareket
  eden bir yön `desired` alanını günceller.
* Yön değiştirme kontrolünü `desired.is_moving()` ile koru: oyuncu hiç tuşa
  basmamışsa `desired` `Direction::None` kalır ve yanlışlıkla yön değiştirilir.
* `progress` işlemi yön değiştirmeden **sonra** yapılır; aksi hâlde duvara
  çarpıp geri dönen Pacman'in ilerlemesi yanlış hücrede birikir.
* `can_move` kontrolünü hem yön seçiminde hem de adım öncesinde yap: ilki
  "dönülebilir mi?", ikincisi "bu yönde ilerlenebilir mi?" sorusudur.
* `events.push(...)` sırası önemlidir: önce `PacmanMoved`, sonra yem olayı.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* `move_pacman` verilen yönü `desired` olarak saklıyor ve ters yönde anında
  dönüyor.
* Pacman duvara baktığında duruyor, konumu değişmiyor ve yönü korunuyor.
* Konum güncelleniyorsa `PacmanMoved` olayı üretiliyor ve yem yeniliyor.
* Tünelden geçerken konum labirentin karşı ucuna sarıyor.
