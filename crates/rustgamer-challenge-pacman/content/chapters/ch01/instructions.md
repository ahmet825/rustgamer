# Bölüm 1 — Yönler

Pacman ve hayaletler dört yöne bakabilir; oyunun bütün ızgara mantığı bu dört
yön üzerine kurulur. Bu bölümde yön tipinin davranışlarını yazarak temeli
atıyorsun: sonraki bölümlerdeki koordinat hesapları, hareket ve hayalet
yapay zekâsı hep bu fonksiyonlara yaslanacak.

## Ne öğreneceksin

* Rust'ta bir `enum` üzerinde `impl` bloğuyla davranış tanımlamak
* "Bu değer gerçekten bir hareket mi?" tipi sorulara fonksiyonla cevap vermek
* Bir yönü ızgara koordinatındaki `dx`/`dy` değişimine çevirmek
* Karşılıklı (ters) yön kavramını hazır bir yardımcı fonksiyon üzerinden kurmak

## Görev

`src/direction.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `is_moving` — yön hareket eden bir yön mü? `Direction::None` için `false`, diğer dört yön için `true` döner.
2. `is_opposite` — verilen iki yön birbirinin tersi mi? `Up`/`Down` ve `Left`/`Right` çiftleri ters sayılır; `None` hiçbir yönün tersi değildir.
3. `dx` — yönün yatay (`x`) eksenindeki değişimi: sağa `1`, sola `-1`, diğer yönlerde `0`.
4. `dy` — yönün dikey (`y`) eksenindeki değişimi: aşağı `1`, yukarı `-1`, diğer yönlerde `0`.

`x` ekseni sağa, `y` ekseni **aşağı** doğru artar. Yani ekranda "yukarı" demek
`y` ekseninde `-1` demektir; `dy` fonksiyonunda işareti ters çevirmemek gerekir.
`Direction::ALL` ve `Direction::opposite()` hazır verilmiştir — `is_opposite`
fonksiyonunu `opposite()` yardımcısı üzerinden de yazabilirsin.

Sık yapılan hatalardan biri `None` yönünü de "sıfır yön" gibi sayıp
`is_opposite` kontrolüne sokmaktır: `None` için `is_opposite` her zaman `false`
döner. Diğer sık hata, `dx`/`dy` içinde yalnızca birer yönü ele alıp geri kalan
yönlerde `0` döndürmeyi unutmaktır.

## Public API

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    None,
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    // Hazır: hareket yönlerinin sırası.
    pub const ALL: [Direction; 4];

    // Görevli fonksiyonlar:
    pub fn is_moving(self) -> bool;
    pub fn is_opposite(self, other: Direction) -> bool;
    pub fn dx(self) -> i32;
    pub fn dy(self) -> i32;

    // Hazır: yönün tam tersi.
    pub const fn opposite(self) -> Direction;
}
```

## Örnek kullanım

```rust
use pacman_challenge::Direction;

let sag = Direction::Right;
assert_eq!(sag.dx(), 1);
assert_eq!(sag.dy(), 0);
assert!(sag.is_moving());
assert!(sag.is_opposite(Direction::Left));
assert!(!Direction::None.is_moving());
```

## İpuçları

* `match` ifadesiyle her yön için tek bir değer döndürmek en hızlı yoldur.
* `dx`/`dy` içinde sadece `Right`/`Left` ve `Down`/`Up` ele alınır; kalan yönlerde (ve `None`'da) sonuç `0`'dır.
* `is_opposite` için dört yönü tek tek karşılaştırmak yerine `opposite()` yardımcısını kullanmak daha kısa ve hatasızdır.
* `Direction` `Copy` türetilmiştir: `direction.dx()` yazdığında yön kopyalanır, `&direction` kullanmana gerek yok.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

## Bittiğinde

* `Direction::ALL` içindeki dört yönün de `is_moving()` çağrısı `true` dönüyor.
* `Direction::None` için `is_moving()` `false`, `dx()` ve `dy()` `0`.
* Her yön için `opposite()` çağrısının tersi, `opposite()` çağrısını geri veriyor.
* `cargo test` çıktısında bölümün gizli testleri geçmiş görünüyor.
