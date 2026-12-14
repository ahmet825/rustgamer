# Bölüm 5 — Varlıklar

Pacman'ı ve dört hayaleti birer veri yapısı olarak tanımlayacaksın; her hayaletin
kendi kişiliğine göre farklı bir hedef seçtiğini ve farklı bir hızda koştuğunu kodla
ifade edeceksin. Oyunun "zekâsı" bu bölümde kuruluyor.

## Ne öğreneceksin

* Rust'ta davranışı `enum` varyantlarıyla modellemek (`GhostMode`).
* `Option` dönerek "bu karakter tanınmıyor" demek (`from_char`).
* Her hayaletin hedefini saf bir fonksiyona yazmak; böylece kurallar testlerle
  doğrulanabilir olur.
* `match` ile karakterden kişiliğe ve kişilikten karaktere iki yönlü eşleme kurmak.

## Görev

`src/entities.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `GhostMode::is_frightened` — mod `Frightened` ise `true`, diğer modlarda `false`
   döndürür.
2. `GhostPersonality::from_char` — menzil metnindeki karakteri kişiliğe çevirir:
   `K` → Blinky, `P` → Pinky, `M` → Inky, `T` → Clyde. Bilinmeyen karakterde `None`
   döndürür.
3. `GhostPersonality::char` — kişiliğin menzil metnindeki karakterini döndürür
   (`from_char` ile ters yönlüdür).
4. `GhostPersonality::name` — hayaletin adını döndürür: `"Blinky"`, `"Pinky"`,
   `"Inky"`, `"Clyde"`.
5. `GhostPersonality::scatter_target` — dağılma modunda hedeflenen köşeyi
   döndürür. Blinky sağ üst, Pinky sol üst, Inky sağ alt, Clyde sol alt köşeyi
   hedefler.
6. `GhostPersonality::chase_target` — takip modunda hedeflenen hücreyi döndürür.
   Inky, Blinky'den Pacman'a olan vektörün iki katını hedefler; Blinky, Pinky ve
   Clyde doğrudan Pacman'ın konumunu hedefler.
7. `GhostPersonality::speed` — birim tikte kat edilen hücre sayısını döndürür:
   Blinky `1.0`, Pinky `0.95`, Inky `0.85`, Clyde `0.75`.

`Pacman` ve `Ghost` struct'ları ile `Ghost::speed`, `Ghost::is_frightened` ve
`Ghost::is_eaten` metotları **hazırdır**; onlara dokunmana gerek yok.

Sık yapılan hatalar: `from_char` bilinmeyen karakterde `panic` atmak yerine `None`
döndürmeli. `char` ile `from_char` birbirinin tersi olduğundan dört hayaletin de
eşleştiğinden emin ol. `scatter_target` köşeyi `width - 1` değil `width - 2` ile
hesaplar, böylece duvar satırı içeride kalır. `chase_target` yalnızca Inky'de
farklıdır; hedef labirent dışına düşebilir, bunu sınırlamak yok — sadece vektörü
iki katına çıkar.

## Public API

```rust
impl GhostMode {
    pub fn is_frightened(self) -> bool;
}

impl GhostPersonality {
    pub const ALL: [GhostPersonality; 4];
    pub fn from_char(ch: char) -> Option<Self>;
    pub fn char(self) -> char;
    pub fn name(self) -> &'static str;
    pub fn scatter_target(self, width: i32, height: i32) -> GridPos;
    pub fn chase_target(self, pacman: GridPos, blinky_pos: GridPos) -> GridPos;
    pub fn speed(self) -> f32;
}
```

## Örnek kullanım

```rust
use pacman_challenge::{GhostMode, GhostPersonality, GridPos};

assert_eq!(
    GhostPersonality::from_char('K'),
    Some(GhostPersonality::Blinky)
);
assert_eq!(GhostPersonality::from_char('x'), None);

assert_eq!(GhostPersonality::Blinky.char(), 'K');
assert_eq!(GhostPersonality::Blinky.name(), "Blinky");

assert_eq!(
    GhostPersonality::Inky.scatter_target(28, 31),
    GridPos::new(26, 29)
);
assert_eq!(
    GhostPersonality::Inky.chase_target(GridPos::new(10, 10), GridPos::new(8, 10)),
    GridPos::new(14, 10)
);

assert!(GhostMode::Frightened.is_frightened());
assert!(!GhostMode::Chase.is_frightened());
```

## İpuçları

* `GhostMode` ve `GhostPersonality` üzerindeki `derive` ifadeleri hazırdır; onları
  değiştirme.
* `is_frightened` için `matches!(self, GhostMode::Frightened)` deseni en kısa yol.
* `GridPos::new(x, y)` sütun, satır sırasındadır: `x` yatay, `y` dikey eksendir.
* `Option` dönen fonksiyonlarda `unwrap()` yerine `Some(...)` / `None` kullan.
* Aynı kişilik için `char()` ve `from_char()` birbirini ters çevirmeli; dördü için
  de kontrol et.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

`cargo run` demoyu başlatır: dört hayaletin adı, karakteri, hızı ve dağılma hedefi
ekrana gelir.

## Bittiğinde

* `from_char` dört menzil karakterini doğru çözüyor, diğerlerinde `None` dönüyor.
* `char` ve `name` her hayalet için beklenen değerleri veriyor.
* Dağılma hedefleri doğru köşeler, Inky'nin takip hedefi iki kat vektör.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 6 — Korku Modu**'ne geç: hayaletleri korku moduna alacaksın.
