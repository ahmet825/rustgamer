# Bölüm 6 — Korku Modu

Güçlendirici yem yendiğinde bütün hayaletler korkuya girer ve yönlerini ters
çevirir; korku süresi bittiğinde ise normale dönerler. Bu bölümde korku durumunun
oyun dünyasına nasıl yansıdığını yazacaksın.

## Ne öğreneceksin

* Bir oyun dünyasını (`&mut World`) değiştiren saf fonksiyonlar yazmak.
* Zamanı saniye yerine "tik" cinsinden tutmak (`TICKS_PER_SECOND`).
* Bir durum makinesinin geçiş kurallarını tek bir fonksiyonda toplamak.
* Bir kuralın istisnasını (evine dönen hayalet) açıkça ifade etmek.

## Görev

`src/fright.rs` dosyasındaki şu fonksiyonun gövdesini uygula:

1. `frighten_ghosts` — bütün hayaletleri korku moduna alır:
   * Korku süresi `world.level().fright_seconds * TICKS_PER_SECOND` tik olarak
     hesaplanır ve `world.frightened_ticks` alanına yazılır.
   * `Eaten` modundaki (evine dönmeye çalışan) hayaletler hariç her hayaletin
     modu `Frightened` olur.
   * Korkan hayaletin yönü tersine döner.

`World` alanlarının hepsi `pub`, yani dünyayı doğrudan değiştirebilirsin; yeni bir
alan eklemeye gerek yok.

Sık yapılan hatalar: korku süresini saniye olarak bırakmak (`fright_seconds` zaten
saniye cinsindendir, tik'e çevirmen gerekir); `Eaten` modundaki hayaleti de
korkutmak; hayaletin modunu değiştirip yönünü ters çevirmeyi unutmak. Yönü ters
çevirmek için `Direction::opposite()` kullanılır — `None` yönünün tersi de `None`dır.

## Public API

```rust
pub fn frighten_ghosts(world: &mut World);
```

## Örnek kullanım

```rust
use pacman_challenge::{frighten_ghosts, GhostMode, World, TICKS_PER_SECOND};

let mut world = World::new(0, 42);

frighten_ghosts(&mut world);

assert_eq!(
    world.frightened_ticks,
    world.level().fright_seconds * TICKS_PER_SECOND
);
assert!(world.ghosts.iter().all(|g| g.mode == GhostMode::Frightened));
```

## İpuçları

* `world.level()` oynanan menzil bilgisini verir; `fright_seconds` saniye cinsindendir.
* `TICKS_PER_SECOND` değeri `crate::world` modülünde hazırdır.
* `world.ghosts` bir `Vec<Ghost>`; `for ghost in &mut world.ghosts` ile dönüp
  değiştirebilirsin.
* `Eaten` kontrolünü `ghost.mode != GhostMode::Eaten` şeklinde yazmak en açık yol.
* `Direction::opposite()` yönü ters çevirir; `Direction::None` için `None` döner.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

`cargo run` demoyu başlatır: önce bütün hayaletlerin modu, sonra kalan korku süresi
görünür.

## Bittiğinde

* Korku süresi menzilin `fright_seconds` değerinden doğru tik sayısına çevriliyor.
* Bütün hayaletler `Frightened` moduna geçiyor ve yönleri tersine dönüyor.
* Evine dönen (`Eaten`) hayalet korku moduna girmiyor.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 7 — Puanlama**'na geç: yem yeme ve puan ekleme kurallarını
yazacaksın.
