# Bölüm 4 — Labirent Gezinme

Labirenti okumak yetmez; oyunun içinde onu sorgulamak da gerekir. Bu bölümde
`Maze` tipine "bir hücrede ne var?", "buradan o yöne gidebilir miyim?",
"tünelden nasıl çıkılır?" ve "kaç yem kaldı?" sorularını cevap veren metotları
yazıyorsun. Bu metotlar sonraki bölümlerdeki hareket, yapay zekâ ve puanlama
kodlarının ortak altyapısı olacak.

## Ne öğreneceksin

* Bir tipin metotlarını ayrı bir modülde `impl` bloğuyla genişletmek
* Satır sırasında (row-major) saklanan bir tabloya indeksle erişmek
* Sınır dışı koordinatlarla güvenli davranmak (`Option` ve "görmezden gel")
* Tünelden karşı uca sarma gibi oyun kuralını bir fonksiyona yansıtmak

## Görev

`src/maze_ops.rs` dosyasındaki şu metotların gövdelerini uygula:

1. `tile_at` — verilen koordinattaki karoyu döndürür; konum labirent dışındaysa `None`.
2. `set_tile` — verilen koordinattaki karoyu değiştirir; konum labirent dışındaysa hiçbir şey yapmaz.
3. `can_move` — bu konumdan verilen yöne hareket edilebilir mi?
4. `is_tunnel_edge` — verilen konum tünelin ağzında mı, yani labirentin dışına bakan konum mu?
5. `wrap` — bir adım sonrasındaki konum; tünelde labirentin karşı ucuna sarar.
6. `pellets_remaining` — kalan **normal** yem sayısı (güçlendirici yemler sayılmaz).
7. `power_pellets_remaining` — kalan güçlendirici yem sayısı.
8. `collectibles_remaining` — kalan toplanabilir kalem sayısı (normal yem + güçlendirici).
9. `iter_positions` — labirentin tüm hücrelerini satır sırasıyla gezen yardımcı.

`Maze`'in alanları `pub(crate)` olduğu için bu modül onlara doğrudan
erişebilir. Karolar satır sırasında saklanır: `(x, y)` koordinatındaki karo
`tiles[y * width + x]` indeksinde durur. Yani genişlik 28 olan bir labirentte
ikinci satırın ilk karosu `tiles[28]`'dir.

Hareket kuralları şöyle: hedef hücre labirentin içindeyse hedefin karosu
`is_walkable` olmalıdır. Hedef hücre labirentin **dışındaysa** tek geçerli yol
tüneldir — yani bulunduğun hücre bir tünel karosu (`Tunnel`) ise dışarı doğru
hareket edebilirsin. `Direction::None` için hareket her zaman yasaktır.

`wrap` ise bir adım sonrasındaki konumu döndürür; adım labirentin dışına
düşüyorsa ve bulunduğun hücre tünel ise konum karşı uca sarar (sol kenarın
solundan sağ kenara, sağ kenarın sağından sol kenara). Sarma koşulu sağlanmazsa
konum sınır dışında kalır.

Sık yapılan hatalar: `set_tile` ile sınır dışı bir koordinata yazmaya
çalışmak (vektörü taşırıp programı düşürmek), `can_move` içinde hedefin
labirent dışında olduğu durumu hiç düşünmemek ve `wrap` ile `can_move` mantığını
birbirine karıştırmak. `iter_positions` için stub'ta vektörü iterator'a çeviren
kısım zaten hazırdır; sen yalnızca `konumlar` vektörünü dolduracaksın.

## Public API

```rust
impl Maze {
    // Görevli metotlar:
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
```

## Örnek kullanım

```rust
use pacman_challenge::{Direction, GridPos, Maze, Tile};

let satirlar: Vec<String> = ["=======", "=@KPMT=", "=.o.#.=", "======="]
    .iter()
    .map(|s| s.to_string())
    .collect();

let (maze, pacman, _) = Maze::parse_with_starts(&satirlar).unwrap();

assert_eq!(maze.tile_at(GridPos::new(4, 2)), Some(Tile::Wall));
assert_eq!(maze.tile_at(GridPos::new(99, 99)), None);
assert!(maze.can_move(pacman, Direction::Right));
assert_eq!(maze.wrap(GridPos::new(0, 1), Direction::Left), GridPos::new(6, 1));
assert_eq!(maze.collectibles_remaining(), 4);
```

## İpuçları

* `tile_at` önce negatif koordinatları, sonra genişlik/yükseklik sınırını kontrol edip `None` döndürsün; indeksleme yapmadan önce bu kontroller bitmeli.
* `can_move` için önce `dir.is_moving()` kontrolü yapmak işini kolaylaştırır.
* Tünel kontrolünde `matches!(self.tile_at(pos), Some(Tile::Tunnel))` kalıbını kullanabilirsin.
* `pellets_remaining`, `power_pellets_remaining` ve `collectibles_remaining` sayım için `self.tiles` üzerinde `iter().filter(...).count()` kullanır; sonuncusu `Tile::is_pellet()` yardımcısıyla yazılabilir.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* Labirent içi ve dışı koordinatlarda `tile_at` doğru karoyu (ya da `None`) döndürüyor; `set_tile` yalnızca labirent içinde değişiklik yapıyor.
* Duvarlara ve hayalet kapısına geçilemiyor, tünelden labirent dışına çıkılabiliyor.
* Tünelden geçerken konum karşı uca sarıyor, tünel yoksa konum sınır dışında kalıyor.
* Yem sayacları normal yem, güçlendirici yem ve toplam olarak doğru değerleri veriyor.
