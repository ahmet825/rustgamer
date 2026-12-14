# Bölüm 3 — Labirent Okuma

Labirentler düz metin satırları olarak yazılır: `#` duvar, `.` yem, `=` tünel
ve `@` Pacman'ın başlangıcı. Bu bölümde o metni satır satır okuyup bir `Maze`
nesnesine çevireceksin ve Pacman ile hayaletlerin başlangıç konumlarını
bulacaksın. Hatalı menzil metnini de "hangi satır, hangi sütun?" bilgisini
koruyarak bildirmeyi öğreneceksin.

## Ne öğreneceksin

* Metin satırlarını karakter karakter tarayıp bir tabloya çevirmek
* `Result` ve özel hata tipleriyle hata bildirmek
* `Option` ve `Vec` ile bulunan değerleri taşımak
* Satır uzunlukları tutmayan (ragged) girdileri yakalamak

## Görev

`src/maze.rs` dosyasındaki şu fonksiyonların gövdelerini uygula:

1. `parse_with_starts` — menzili okur ve `(Maze, GridPos, Vec<(char, GridPos)>)` üçlüsünü döndürür: labirentin kendisi, Pacman'ın başlangıç konumu ve hayaletlerin `(karakter, konum)` listesi.
2. `parse_rows` (private) — satırları tarayıp `Maze`'i kurar; bulunan başlangıç konumlarını verilen `&mut` referanslara yazar.

`Maze::parse` hazır verilmiştir: ince bir sarmalayıcı olarak `parse_rows`'u çağırır.
Asıl iş `parse_rows`'ta; `parse_with_starts` ise onu çağırıp başlangıç
konumlarının hepsinin bulunduğunu doğrular.

Menzil metnindeki karakterler şu anlama gelir:

```text
#   duvar
.   normal yem
o   güçlendirici yem
=   tünel
-   hayalet evinin kapısı
@   Pacman'ın başlangıç noktası
K   Blinky (kırmızı)   P   Pinky (pembe)
M   Inky (mavi)        T   Clyde (turuncu)
(boşluk) boş koridor
```

Başlangıç karakterleri (`@`, `K`, `P`, `M`, `T`) koridor olarak kaydedilir;
`@` için Pacman'ın konumu, hayalet karakterleri için `ghost_starts` listesi
doldurulur. Bu karakterlerin hepsi boş koridor (`Empty`) olur. Bir menzilde
birden fazla `@` varsa **ilk** olan Pacman'ın başlangıç noktası olarak alınır;
hayalet listesi ise metinde görülme sırasına göre kurulur.

Kural şu: bütün satırların uzunluğu ilk satırın uzunluğuyla eşit olmalıdır.
Aksi hâlde `MazeError::RaggedRows` döner ve hata, "beklenen uzunluk, bulunan
uzunluk ve satır numarası" bilgisini taşır. Karakter kümesinde olmayan bir
karakter varsa `MazeError::UnknownChar` döner (satır, sütun ve karakter
bilgisiyle).

`parse_with_starts` şu kontrolleri sırayla yapar: önce Pacman'ın başlangıcı
aranır, bulunamazsa `MazeError::MissingPacmanStart`; sonra `K`, `P`, `M`, `T`
hayaletleri sırayla aranır, biri eksikse `MazeError::MissingGhostStart`.

Sık yapılan hatalar: satır uzunluğunu bayt sayısıyla değil karakter sayısıyla
ölçmek, hata bildirirken satır numarasını 1'den başlatmak (hata tipleri 0
tabanlıdır) ve başlangıç karakterlerini yanlışlıkla `Wall` ya da `Pellet`
olarak kaydetmek.

## Public API

```rust
pub struct Maze {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) tiles: Vec<Tile>,
}

impl Maze {
    // Hazır: başlangıç konumlarını döndürmeden menzili okur.
    pub fn parse(rows: &[String]) -> Result<Maze, MazeError>;

    // Görevli: menzili okur ve başlangıç konumlarını da döndürür.
    pub fn parse_with_starts(
        rows: &[String],
    ) -> Result<(Maze, GridPos, Vec<(char, GridPos)>), MazeError>;

    // Hazır ölçütler.
    pub fn width(&self) -> usize;
    pub fn height(&self) -> usize;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

## Örnek kullanım

```rust
use pacman_challenge::{GridPos, Maze};

let satirlar: Vec<String> = ["######", "#@KPMT", "######"]
    .iter()
    .map(|s| s.to_string())
    .collect();

let (maze, pacman, hayaletler) = Maze::parse_with_starts(&satirlar).unwrap();
assert_eq!(maze.width(), 6);
assert_eq!(maze.height(), 3);
assert_eq!(pacman, GridPos::new(1, 1));
assert_eq!(hayaletler.len(), 4);
```

## İpuçları

* `parse_rows` önce satırların uzunluğunu doğrula, sonra karakterleri çevir: hatalı bir satırda yarım kalmış bir `Maze` üretmemek en temiz yol.
* `rows[0].chars().count()` ile genişliği ölç; `row.chars().collect()` ile karakterleri tek tek gezebilirsin.
* `GridPos::new(sutun as i32, satir as i32)` ile konumları `(sütun, satır)` sırasında oluştur.
* Karakter → karo eşlemesini tek bir `match` ifadesiyle yaz; `Tile` varyantları Bölüm 2'de tanımlandı.

## Kontrol noktaları

```bash
cargo build
cargo test
cargo run
```

Not: `src/level.rs` platformun hazır verdiği bir dosyadır ve kendi testleri
Bölüm 4'te yazılacak `Maze` yardımcılarını kullanır. Bu bölümde `cargo test`
çalıştırdığında hatalar `src/level.rs` içinden geliyorsa hata senin kodundan
değildir; kendi kontrolünü `cargo test --test smoke` ve bölümün kendi test
dosyasıyla yapabilirsin.

## Bittiğinde

* Geçerli bir menzil doğru genişlik, yükseklik ve karo sayısıyla çözümleniyor.
* Pacman'ın ve dört hayaletin başlangıç konumları doğru bulunuyor.
* Satır uzunlukları eşit değilse `RaggedRows`, bilinmeyen karakter varsa `UnknownChar` hatası dönüyor.
* Eksik Pacman ya da hayalet başlangıcı için `MissingPacmanStart` / `MissingGhostStart` dönüyor.
