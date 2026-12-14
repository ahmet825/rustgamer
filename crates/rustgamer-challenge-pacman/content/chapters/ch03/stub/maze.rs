//! Labirent modeli: metin satırlarından çözümlenen oyun alanı.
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
//! GÖREV: `parse_rows` ve `parse_with_starts` fonksiyonlarının gövdelerini
//! uygula.
//!
//! `Maze` alanları `pub(crate)` olarak işaretlidir: bir sonraki bölümde
//! `maze_ops` modülü bu alanlara erişip labirenti sorgulayacak.

use std::fmt;

use crate::grid::{GridPos, Tile};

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
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) tiles: Vec<Tile>,
}

impl Maze {
    /// Labirenti metin satırlarından okur.
    ///
    /// Başlangıç karakterleri (`@`, `K`, `P`, `M`, `T`) boş koridor olarak
    /// kaydedilir. Başlangıç konumlarıyla ilgileniyorsanız
    /// [`Maze::parse_with_starts`] kullanın.
    pub fn parse(rows: &[String]) -> Result<Maze, MazeError> {
        let mut pacman_start = None;
        let mut ghost_starts = Vec::new();
        parse_rows(rows, &mut pacman_start, &mut ghost_starts)
    }

    /// Labirenti metin satırlarından okur ve başlangıç konumlarını da döndürür.
    ///
    /// Dört hayaletin (`K`, `P`, `M`, `T`) hepsinin bulunması gerekir; eksikse
    /// [`MazeError::MissingGhostStart`] döner.
    pub fn parse_with_starts(
        rows: &[String],
    ) -> Result<(Maze, GridPos, Vec<(char, GridPos)>), MazeError> {
        todo!("Bölüm 3: parse_with_starts gövdesini uygula")
    }

    /// Labirentin genişliği (sütun sayısı).
    pub fn width(&self) -> usize {
        self.width
    }

    /// Labirentin yüksekliği (satır sayısı).
    pub fn height(&self) -> usize {
        self.height
    }

    /// Toplam hücre sayısı.
    pub fn len(&self) -> usize {
        self.width * self.height
    }

    /// Labirent boş mu?
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }
}

/// Metin satırlarını labirente çevirir ve başlangıç konumlarını toplar.
///
/// Her satırın ilk satırla aynı uzunlukta olması gerekir; değilse
/// [`MazeError::RaggedRows`] döner. Karakterler [`Tile`] değerlerine çevrilir
/// ve başlangıç karakterleri (`@`, `K`, `P`, `M`, `T`) boş koridor olarak
/// kaydedilip konumları toplanır.
fn parse_rows(
    rows: &[String],
    pacman_start: &mut Option<GridPos>,
    ghost_starts: &mut Vec<(char, GridPos)>,
) -> Result<Maze, MazeError> {
    todo!("Bölüm 3: parse_rows gövdesini uygula")
}
