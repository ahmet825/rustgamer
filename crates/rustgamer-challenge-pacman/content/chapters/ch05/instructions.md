# Bölüm 5 — Hayaletler

Dört hayaletin nasıl düşündüğünü ve nasıl yürüdüğünü yazacaksın. Bu bölüm,
oyunun "zekâ" katmanıdır ve klasik Pacman'ın davranışlarını birebir taklit
eder.

## Ne öğreneceksin

* Bir yapay zekâ döngüsünü saf fonksiyonlara bölmek (hedef → yön → hareket).
* `&World` (değişmez referans) ile okuma yapıp yazma işlerini ayırmak.
* Determinizm: aynı tohum → aynı oyun.
* Mod (durum) makinesiyle davranış değiştirmek.

## Görev

`src/ai.rs` dosyasındaki dört fonksiyonun **gövdesini** uygula:

1. `frighten_ghosts` — hayaletleri korku moduna alır:
   * `world.frightened_ticks` = `world.level().fright_seconds * TICKS_PER_SECOND`.
   * `Eaten` modundaki (evine dönen) hayaletler hariç her hayalet `Frightened`
     moduna geçer ve yönü tersine döner.
2. `ghost_target` — hayaletin hedeflediği hücreyi döndürür:
   * `Scatter` → kişiliğin köşe hedefi (`personality.scatter_target`).
   * `Chase`:
     * Blinky → Pacman'ın konumu,
     * Pinky → Pacman'ın baktığı yönün 4 hücre önü (yön hareket etmiyorsa
       Pacman'ın konumu),
     * Inky → `personality.chase_target(pacman, blinky_pos)`,
     * Clyde → Pacman'a 8 hücreden uzaksa Pacman'ın konumu, yakınsa köşe
       hedefi.
   * `Eaten` → hayaletin evi (`home`).
   * `Frightened` → hayaletin bulunduğu konum.
3. `choose_ghost_direction` — hayaletin bir sonraki yönünü seçer:
   * Aday yönler: hedefe gidebilen, ve mevcut yönün tersi olmayan yönler
     (`is_opposite` ile elenir). Korku modunda ters yön serbesttir.
   * Aday yoksa mevcut yönün tersine dönülür; o da kapalıysa `None` döner.
   * Korku modunda adaylardan rastgele biri seçilir (`world.rng` kullanılabilir).
   * Diğer modlarda hedefe en yakın (Manhattan) aday seçilir; eşitlikte
     `Direction::ALL` sırası esas alınır.
   * Hayaletler, Pacman'ın giremediği **hayalet kapısından** geçebilir
     (`ghost_can_move` yardımcısı hazırdır).
4. `move_ghosts` — tüm hayaletleri ilerletir:
   * Her hayaletin `progress` değerine kendi hızı eklenir; toplam 1'in altındaysa
     o turda hücre değiştirilmez.
   * Bir adım tamamlanınca `choose_ghost_direction` ile yön seçilir, konum
     `maze.wrap` ile güncellenir ve hayaletin yönü saklanır.
   * Evine dönmeye çalışan (`Eaten`) bir hayalet evine ulaşınca tekrar normal
     moda (`Scatter`) geçer.

## Public API

```rust
pub const CLYDE_FLEE_DISTANCE: i32 = 8;
pub const PINKY_LOOKAHEAD: i32 = 4;

pub fn frighten_ghosts(world: &mut World);
pub fn ghost_target(world: &World, index: usize) -> GridPos;
pub fn choose_ghost_direction(world: &World, index: usize) -> Option<Direction>;
pub fn move_ghosts(world: &mut World);
```

## Klasik Pacman hedef kuralları

| Hayalet | Scatter hedefi | Chase hedefi |
|---|---|---|
| Blinky | sağ üst köşe | Pacman'ın konumu |
| Pinky | sol üst köşe | Pacman'ın baktığı yönün 4 hücre önü |
| Inky | sağ alt köşe | `pacman + 2 * (pacman - blinky)` |
| Clyde | sol alt köşe | 8 hücreden yakınsa köşe, uzaksa Pacman |

## Örnek kullanım

```rust
use pacman_challenge::{choose_ghost_direction, ghost_target, move_ghosts, World};

let mut world = World::new(0, 42);

println!("hedef: {}", ghost_target(&world, 0));
println!("yön: {:?}", choose_ghost_direction(&world, 0));

move_ghosts(&mut world);
println!("konum: {}", world.ghosts[0].pos);
```

## İpuçları

* `world.rng` deterministik bir üreteçtir; aynı tohumla aynı oyun oynanır.
* `choose_ghost_direction` yalnızca `&World` alır, bu yüzden rastgelelik
  `world.rng` üzerinden sağlanır.
* Mesafe ölçümü için `GridPos::manhattan` hazırdır.
* `ghost_can_move` yardımcısı hayalet kapısını da geçilebilir sayar; kendi
  kodunda da aynı kuralı uygula.
* Korku modunda yön değiştirilir; hayaletler korkarken ters yöne de
  gidebilir.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

Kontrol için: hayaletler `Scatter` modunda köşelere, `Chase` modunda Pacman'a
doğru yönelmelidir; Blinky her tikte bir hücre, Clyde ise daha yavaş ilerlemelidir.

## Bittiğinde

* Dört hayaletin hedefleri klasik Pacman kurallarına uyuyor.
* Korku modu doğru süreyle ve doğru hayaletlerde açılıyor.
* Hayaletler duvarlara çarpmıyor, tüneli ve hayalet kapısını doğru kullanıyor.
* `cargo build` ve `cargo test` hatasız geçiyor.

Hazırsan **Bölüm 6 — Oyun Döngüsü**'ne geç: her şeyi birbirine bağlayıp
zafer ve kayıp koşullarını yazacaksın.
