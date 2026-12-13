# RustGamer — Klasik Pacman Coding Challenge

Arcade Pacman'ın oyun mantığını sıfırdan Rust ile yazacaksın. Challenge
altı bölümden oluşur; her bölüm bir sonrakini açar.

| Bölüm | Konu | Yazacağın dosya |
|---|---|---|
| 1 | Yönler | `src/direction.rs` |
| 2 | Labirent | `src/grid.rs` |
| 3 | Varlıklar | `src/entities.rs` |
| 4 | Hareket ve Puanlama | `src/movement.rs` |
| 5 | Hayaletler | `src/ai.rs` |
| 6 | Oyun Döngüsü | `src/game.rs` |

## Kurulum

```bash
cargo build      # derle
cargo test       # testler (gizli bölüm testleri dahil)
cargo run        # terminal demosu
```

Harici bağımlılık yoktur; yalnızca Rust standart kütüphanesi kullanılır.

## Kurallar

* Her bölümün `instructions.md` dosyası görevini anlatır; önce onu oku.
* Bölümlerde hazır verilen (`given/`) dosyaları değiştirme.
* `src/lib.rs` her bölümde yeniden yazılır; yalnızca o ana kadar yazılan
  modülleri tanımlar.
* Gizli testler `tests/chapter_NN.rs` olarak çalıştırılır ve crate'in public
  API'sini kullanır; API imzaları bölüm talimatlarında birebir verilmiştir.
* Kodun tamamı Türkçe yorumlanmalıdır.

## Oyun kuralları (klasik arcade Pacman)

* Labirent 28 sütun × 31 satırdır; 14. satırda tünel vardır ve iki ucu
  birbirine bağlar.
* Klasik labirentte 240 normal yem ve 4 güçlendirici bulunur.
* Puanlar: normal yem 10, güçlendirici 50, hayalet 200.
* 10000 puanda bir ekstra can; oyun 3 canla başlar.
* Dört hayalet: Blinky (kırmızı, en hızlı), Pinky (pembe, 4 hücre önden),
  Inky (mavi, Blinky ile köşeden köşeye), Clyde (turuncu, 8 hücre yakınsa kaçar).
* Hayalet modları: Scatter / Chase / Frightened / Eaten.
