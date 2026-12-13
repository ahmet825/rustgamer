# Bölüm 1 — Yönler

Arcade Pacman'ın oyun mantığını sıfırdan Rust ile yazıyorsun. Her bölüm bir
sonrakini açar; bu ilk bölümde oyunun en temel yapıtaşını, **yön** tipini
yazacaksın.

## Ne öğreneceksin

* Rust'ta bir "durum" tipini (`enum`) nasıl tanımlarsın.
* `const fn` nedir, neden yön hesapları için idealdir.
* Eşleşirme (`match`) ile küçük ve dallanmasız fonksiyonlar yazmak.
* Derleyicinin `match` ifadelerinde "tüm durumlar ele alınmalı" kuralı.

## Görev

`src/direction.rs` dosyasındaki dört fonksiyonun **gövdesini** uygula:

1. `is_moving` — yön hareket eden bir yön mü? `None` için `false`, diğerleri için
   `true`.
2. `is_opposite` — verilen iki yön birbirinin tersi mi? Aynı yön ters sayılmaz,
   `None` de hiçbir yönün tersi değildir.
3. `dx` — yatay eksendeki değişim: sağa `1`, sola `-1`, diğer yönlerde `0`.
4. `dy` — dikey eksendeki değişim: aşağı `1`, yukarı `-1`, diğer yönlerde `0`.

Tip tanımları, `Direction::ALL` sabiti ve `opposite()` yardımcı fonksiyonu
**hazırdır**; onlara dokunmana gerek yoktur. `todo!()` içinde
`unimplemented!()` veya sahte bir `true`/`0` dönüşü **kullanma**: gizli testler
gerçek davranışı ölçer.

## Public API

```rust
pub enum Direction {
    None,
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Yukarı, Aşağı, Sol, Sağ (bu sıra önemlidir).
    pub const ALL: [Direction; 4];
    pub fn is_moving(self) -> bool;
    pub fn is_opposite(self, other: Direction) -> bool;
    pub fn dx(self) -> i32;
    pub fn dy(self) -> i32;
    // hazır verilen yardımcı:
    pub const fn opposite(self) -> Direction;
}
```

## Örnek kullanım

```rust
use pacman_challenge::Direction;

assert!(Direction::Up.is_moving());
assert!(Direction::Up.is_opposite(Direction::Down));
assert_eq!(Direction::Left.dx(), -1);
assert_eq!(Direction::Up.dy(), -1);
assert_eq!(Direction::ALL.len(), 4);
```

## İpuçları

* `Direction` türetilmiş özellikler: `Debug`, `Clone`, `Copy`, `PartialEq`,
  `Eq`, `Hash`, `Default`. `Default` değeri `None`'dır.
* `matches!` makrosu, "sadece şu varyant mı?" sorusunu tek satırda cevaplar.
* `is_opposite` fonksiyonunu `opposite()` yardımcısını kullanarak da yazabilirsin:
  `self.opposite() == other && self.is_moving() && other.is_moving()`.
* Fonksiyonların `const fn` olması gerekir: gövde içinde `panic!`, `println!`
  veya değişken ataması gibi çalışma zamanı işlemleri kullanma.

## Kontrol noktaları

```bash
cargo build          # hata/uyarı olmadan derlenmeli
cargo test           # bölüm testleri ve smoke testi yeşil olmalı
cargo run            # terminal demosunu çalıştır, çıktıyı kontrol et
```

Kendi testlerini eklemek istersen `tests/` klasörüne yeni bir dosya ekleyebilirsin
(gizli testler `tests/chapter_01.rs` adıyla gelir).

## Bittiğinde

* `is_moving`, `is_opposite`, `dx`, `dy` gerçek davranışı uyguluyor.
* `Direction::ALL` sırası korunuyor (Up, Down, Left, Right).
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 2 — Labirent**'e geç: metin labirentini ayrıştıran ızgara
modelini yazacaksın.
