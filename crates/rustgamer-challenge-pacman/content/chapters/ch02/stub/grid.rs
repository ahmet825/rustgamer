//! Izgara (labirent) modeli: koordinatlar, karo tipleri ve metin labirentinin
//! çözümlenmesi.
//!
//! Menziller düz metin olarak yazılır ve [`Maze::parse`] ile okunur:
//!
//! ```text
//! # oyunun duvarı
//! . normal yem
//! o güçlendirici yem
//! = tünel (kenarlardan diğer uca geçilir)
//! - hayalet evinin kapısı
//! @ Pacman'ın başlangıç noktası
//! K P M T hayaletlerin başlangıç noktaları (kırmızı, pembe, mavi, turuncu)
//! ' ' boş koridor
//! ```
//!
//! GÖREV: Aşağıdaki fonksiyonların gövdelerini uygula.

use std::fmt;

use crate::direction::Direction;

/// Izgaradaki bir hücrenin konumu.
///
/// `x` sütun (soldan sağa), `y` satır (yukarıdan aşağı) numarasıdır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GridPos {
    /// Sütun (soldan sağa).
    pub x: i32,
    /// Satır (yukarıdan aşağı).
    pub y: i32,
}

impl GridPos {
    /// Yeni bir koordinat.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Verilen yönde bir adım ilerlenmiş konum (sınır kontrolü yapılmaz).
    pub fn stepped(self, dir: Direction) -> GridPos {
        todo!("Bölüm 2: stepped gövdesini uygula")
    }

    /// Manhattan (şehir) uzaklığı.
    pub fn manhattan(self, other: GridPos) -> i32 {
        todo!("Bölüm 2: manhattan gövdesini uygula")
    }
}

impl fmt::Display for GridPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Bir hücrenin içeriği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tile {
    /// Duvar; Pacman ve hayaletler geçemez.
    Wall,
    /// Boş koridor.
    #[default]
    Empty,
    /// Normal yem (10 puan).
    Pellet,
    /// Güçlendirici yem (50 puan, hayaletleri kısa süreliğine korkutur).
    PowerPellet,
    /// Tünel: labirentin iki ucu birbirine bağlar.
    Tunnel,
    /// Hayalet evinin kapısı; Pacman geçemez, hayaletler geçebilir.
    GhostDoor,
}

impl Tile {
    /// Bu karo yem içerir mi? (normal yem veya güçlendirici)
    pub fn is_pellet(self) -> bool {
        // TODO: Bölüm 2: is_pellet gövdesini uygula
        todo!()
    }

    /// Bu karo Pacman için yürünebilir mi? (duvar ve hayalet kapısı yürünebilir değildir)
    pub fn is_walkable(self) -> bool {
        // TODO: Bölüm 2: is_walkable gövdesini uygula
        todo!()
    }
}

/// Menzil çözümlemesinde oluşabilecek hatalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MazeError {
    /// Satırların uzunlukları eşit değil.
    RaggedRows {
        /// Beklenen satır uzunluğu.
        expected: usize,
        /// Sorunlu satırın uzunluğu.
        actual: usize,
        /// Kaçıncı satırda sorun var (0 tabanlı).
        row: usize,
    },
    /// Bilinmeyen karakter.
    UnknownChar {
        /// Kaçıncı satır.
        row: usize,
        /// Kaçıncı sütun.
        col: usize,
        /// Sorunlu karakter.
        ch: char,
    },
    /// Pacman'ın başlangıç noktası yok.
    MissingPacmanStart,
    /// Bir hayaletin başlangıç noktası yok.
    MissingGhostStart {
        /// Eksik hayaletin menzil metnindeki karakteri (`K`, `P`, `M` veya `T`).
        ch: char,
    },
}

impl fmt::Display for MazeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MazeError::RaggedRows {
                expected,
                actual,
                row,
            } => write!(
                f,
                "{}. satır {actual} karakter uzunluğunda, beklenen {expected}",
                row + 1
            ),
            MazeError::UnknownChar { row, col, ch } => write!(
                f,
                "{}. satırın {}. sütununda bilinmeyen karakter: {ch:?}",
                row + 1,
                col + 1
            ),
            MazeError::MissingPacmanStart => write!(f, "Pacman başlangıç noktası bulunamadı"),
            MazeError::MissingGhostStart { ch } => {
                write!(f, "{ch} hayaletinin başlangıç noktası bulunamadı")
            }
        }
    }
}

impl std::error::Error for MazeError {}

/// Oyun alanı: karo tipi ızgarası.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maze {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl Maze {
    /// Labirenti metin satırlarından okur.
    ///
    /// Başlangıç karakterleri (`@`, `K`, `P`, `M`, `T`) boş koridor olarak
    /// kaydedilir. Başlangıç konumlarıyla ilgileniyorsanız
    /// [`Maze::parse_with_starts`] kullanın.
    pub fn parse(rows: &[String]) -> Result<Maze, MazeError> {
        todo!("Bölüm 2: parse gövdesini uygula")
    }

    /// Labirenti metin satırlarından okur ve başlangıç konumlarını da döndürür.
    ///
    /// Dört hayaletin (`K`, `P`, `M`, `T`) hepsinin bulunması gerekir; eksikse
    /// [`MazeError::MissingGhostStart`] döner.
    pub fn parse_with_starts(
        rows: &[String],
    ) -> Result<(Maze, GridPos, Vec<(char, GridPos)>), MazeError> {
        todo!("Bölüm 2: parse_with_starts gövdesini uygula")
    }

    /// Labirentin genişliği (sütun sayısı).
    pub fn width(&self) -> usize {
        todo!("Bölüm 2: width gövdesini uygula")
    }

    /// Labirentin yüksekliği (satır sayısı).
    pub fn height(&self) -> usize {
        todo!("Bölüm 2: height gövdesini uygula")
    }

    /// Toplam hücre sayısı.
    pub fn len(&self) -> usize {
        todo!("Bölüm 2: len gövdesini uygula")
    }

    /// Labirent boş mu?
    pub fn is_empty(&self) -> bool {
        todo!("Bölüm 2: is_empty gövdesini uygula")
    }

    /// Koordinattaki karo. Labirent dışındaysa `None`.
    pub fn tile_at(&self, pos: GridPos) -> Option<Tile> {
        todo!("Bölüm 2: tile_at gövdesini uygula")
    }

    /// Koordinattaki karoyu değiştirir. Labirent dışındaysa görmezden gelinir.
    pub fn set_tile(&mut self, pos: GridPos, tile: Tile) {
        todo!("Bölüm 2: set_tile gövdesini uygula")
    }

    /// Bu konumdan verilen yöne hareket edilebilir mi?
    ///
    /// Labirentin dışına çıkan tek geçerli yol tüneldir: tünelin ağzındaki
    /// bir hücreden dışarı yöne hareket edilebilir.
    pub fn can_move(&self, pos: GridPos, dir: Direction) -> bool {
        todo!("Bölüm 2: can_move gövdesini uygula")
    }

    /// Verilen konum tünelin ağzında mı? (labirentin dışına bakan konum)
    pub fn is_tunnel_edge(&self, pos: GridPos) -> bool {
        todo!("Bölüm 2: is_tunnel_edge gövdesini uygula")
    }

    /// Bir adım sonrasındaki konum; tünelde labirentin karşı ucuna sarar.
    pub fn wrap(&self, pos: GridPos, dir: Direction) -> GridPos {
        todo!("Bölüm 2: wrap gövdesini uygula")
    }

    /// Kalan **normal** yem sayısı.
    ///
    /// Güçlendirici yemler bu sayıya dahil değildir; toplam toplanabilir kalem
    /// sayısı için [`Maze::collectibles_remaining`] kullanılır.
    pub fn pellets_remaining(&self) -> usize {
        todo!("Bölüm 2: pellets_remaining gövdesini uygula")
    }

    /// Kalan güçlendirici yem sayısı.
    pub fn power_pellets_remaining(&self) -> usize {
        todo!("Bölüm 2: power_pellets_remaining gövdesini uygula")
    }

    /// Kalan toplanabilir kalem sayısı (normal yem + güçlendirici).
    pub fn collectibles_remaining(&self) -> usize {
        todo!("Bölüm 2: collectibles_remaining gövdesini uygula")
    }

    /// Labirentin tüm hücrelerini satır sırasıyla gezen yardımcı.
    pub fn iter_positions(&self) -> impl Iterator<Item = GridPos> + '_ {
        // TODO: Bölüm 2: iter_positions gövdesini uygula
        let konumlar: Vec<GridPos> = todo!();
        konumlar.into_iter()
    }
}
