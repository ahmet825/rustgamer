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
//! Labirentin sorgulama ve gezinme yardımcıları
//! [`crate::maze_ops`] modülündedir.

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
        let mut pacman_start = None;
        let mut ghost_starts: Vec<(char, GridPos)> = Vec::new();
        let maze = parse_rows(rows, &mut pacman_start, &mut ghost_starts)?;

        let pacman_start = pacman_start.ok_or(MazeError::MissingPacmanStart)?;
        for ch in ['K', 'P', 'M', 'T'] {
            if !ghost_starts.iter().any(|(existing, _)| *existing == ch) {
                return Err(MazeError::MissingGhostStart { ch });
            }
        }

        Ok((maze, pacman_start, ghost_starts))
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
fn parse_rows(
    rows: &[String],
    pacman_start: &mut Option<GridPos>,
    ghost_starts: &mut Vec<(char, GridPos)>,
) -> Result<Maze, MazeError> {
    if rows.is_empty() {
        return Ok(Maze {
            width: 0,
            height: 0,
            tiles: Vec::new(),
        });
    }

    let width = rows[0].chars().count();
    let mut tiles = Vec::with_capacity(width * rows.len());

    for (row_index, row) in rows.iter().enumerate() {
        let chars: Vec<char> = row.chars().collect();
        if chars.len() != width {
            return Err(MazeError::RaggedRows {
                expected: width,
                actual: chars.len(),
                row: row_index,
            });
        }
        for (col_index, ch) in chars.into_iter().enumerate() {
            let pos = GridPos::new(col_index as i32, row_index as i32);
            let tile = match ch {
                '#' => Tile::Wall,
                '.' => Tile::Pellet,
                'o' => Tile::PowerPellet,
                '=' => Tile::Tunnel,
                '-' => Tile::GhostDoor,
                ' ' => Tile::Empty,
                '@' => {
                    if pacman_start.is_none() {
                        *pacman_start = Some(pos);
                    }
                    Tile::Empty
                }
                'K' | 'P' | 'M' | 'T' => {
                    ghost_starts.push((ch, pos));
                    Tile::Empty
                }
                other => {
                    return Err(MazeError::UnknownChar {
                        row: row_index,
                        col: col_index,
                        ch: other,
                    })
                }
            };
            tiles.push(tile);
        }
    }

    Ok(Maze {
        width,
        height: rows.len(),
        tiles,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|l| l.to_string()).collect()
    }

    #[test]
    fn metin_cozumlenir_ve_boyutlar_dogru() {
        let (maze, start, ghosts) = Maze::parse_with_starts(&rows(&[
            "######",
            "#@KPMT",
            "#....#",
            "######",
        ]))
        .unwrap();

        assert_eq!(maze.width(), 6);
        assert_eq!(maze.height(), 4);
        assert_eq!(maze.len(), 24);
        assert!(!maze.is_empty());
        assert_eq!(start, GridPos::new(1, 1));
        assert_eq!(ghosts.len(), 4);
    }

    #[test]
    fn ragged_satirlar_hata_verir() {
        let err = Maze::parse_with_starts(&rows(&["#####", "#@KP"])).unwrap_err();
        assert_eq!(
            err,
            MazeError::RaggedRows {
                expected: 5,
                actual: 4,
                row: 1
            }
        );
    }

    #[test]
    fn bilinmeyen_karakter_hata_verir() {
        let err = Maze::parse_with_starts(&rows(&["#####", "#@x.#"])).unwrap_err();
        assert_eq!(
            err,
            MazeError::UnknownChar {
                row: 1,
                col: 2,
                ch: 'x'
            }
        );
    }

    #[test]
    fn eksik_hayalet_hata_verir() {
        let err = Maze::parse_with_starts(&rows(&["#####", "#@K.#", "#####"])).unwrap_err();
        assert_eq!(err, MazeError::MissingGhostStart { ch: 'P' });
    }

    #[test]
    fn pacman_baslangici_olmayan_menzil_hata_verir() {
        let err = Maze::parse_with_starts(&rows(&["#####", "#.KMT", "#####"])).unwrap_err();
        assert_eq!(err, MazeError::MissingPacmanStart);
    }

    #[test]
    fn bos_labirent_bos_sayilir() {
        let maze = Maze::parse(&[]).unwrap();
        assert!(maze.is_empty());
        assert_eq!(maze.len(), 0);
    }
}
