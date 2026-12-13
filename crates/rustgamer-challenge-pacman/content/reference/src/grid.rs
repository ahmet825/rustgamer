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
        GridPos::new(self.x + dir.dx(), self.y + dir.dy())
    }

    /// Manhattan (şehir) uzaklığı.
    pub fn manhattan(self, other: GridPos) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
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
    pub const fn is_pellet(self) -> bool {
        matches!(self, Tile::Pellet | Tile::PowerPellet)
    }

    /// Bu karo Pacman için yürünebilir mi? (duvar ve hayalet kapısı yürünebilir değildir)
    pub const fn is_walkable(self) -> bool {
        !matches!(self, Tile::Wall | Tile::GhostDoor)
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

    /// Koordinattaki karo. Labirent dışındaysa `None`.
    pub fn tile_at(&self, pos: GridPos) -> Option<Tile> {
        if pos.x < 0 || pos.y < 0 {
            return None;
        }
        let (x, y) = (pos.x as usize, pos.y as usize);
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.tiles[y * self.width + x])
    }

    /// Koordinattaki karoyu değiştirir. Labirent dışındaysa görmezden gelinir.
    pub fn set_tile(&mut self, pos: GridPos, tile: Tile) {
        if pos.x < 0 || pos.y < 0 {
            return;
        }
        let (x, y) = (pos.x as usize, pos.y as usize);
        if x >= self.width || y >= self.height {
            return;
        }
        self.tiles[y * self.width + x] = tile;
    }

    /// Bu konumdan verilen yöne hareket edilebilir mi?
    ///
    /// Labirentin dışına çıkan tek geçerli yol tüneldir: tünelin ağzındaki
    /// bir hücreden dışarı yöne hareket edilebilir.
    pub fn can_move(&self, pos: GridPos, dir: Direction) -> bool {
        if !dir.is_moving() {
            return false;
        }
        let next = pos.stepped(dir);
        match self.tile_at(next) {
            Some(tile) => tile.is_walkable(),
            None => self.is_tunnel_edge(pos),
        }
    }

    /// Verilen konum tünelin ağzında mı? (labirentin dışına bakan konum)
    pub fn is_tunnel_edge(&self, pos: GridPos) -> bool {
        matches!(self.tile_at(pos), Some(Tile::Tunnel))
    }

    /// Bir adım sonrasındaki konum; tünelde labirentin karşı ucuna sarar.
    pub fn wrap(&self, pos: GridPos, dir: Direction) -> GridPos {
        let next = pos.stepped(dir);
        if self.tile_at(next).is_some() {
            return next;
        }
        match dir {
            Direction::Left if pos.x == 0 && self.is_tunnel_edge(pos) => {
                GridPos::new(self.width as i32 - 1, pos.y)
            }
            Direction::Right if pos.x == self.width as i32 - 1 && self.is_tunnel_edge(pos) => {
                GridPos::new(0, pos.y)
            }
            _ => next,
        }
    }

    /// Kalan **normal** yem sayısı.
    ///
    /// Güçlendirici yemler bu sayıya dahil değildir; toplam toplanabilir kalem
    /// sayısı için [`Maze::collectibles_remaining`] kullanılır.
    pub fn pellets_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| **t == Tile::Pellet).count()
    }

    /// Kalan güçlendirici yem sayısı.
    pub fn power_pellets_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| **t == Tile::PowerPellet).count()
    }

    /// Kalan toplanabilir kalem sayısı (normal yem + güçlendirici).
    pub fn collectibles_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| t.is_pellet()).count()
    }

    /// Labirentin tüm hücrelerini satır sırasıyla gezen yardımcı.
    pub fn iter_positions(&self) -> impl Iterator<Item = GridPos> + '_ {
        let (w, h) = (self.width as i32, self.height as i32);
        (0..h).flat_map(move |y| (0..w).map(move |x| GridPos::new(x, y)))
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
        assert_eq!(start, GridPos::new(1, 1));
        assert_eq!(ghosts.len(), 4);
        assert_eq!(maze.tile_at(GridPos::new(0, 0)), Some(Tile::Wall));
        assert_eq!(maze.tile_at(GridPos::new(3, 1)), Some(Tile::Empty));
        assert_eq!(maze.tile_at(GridPos::new(1, 2)), Some(Tile::Pellet));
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
    fn duvarlar_yurunemez_yemler_yurunebilir() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "######",
            "#@KPMT",
            "......",
            "######",
        ]))
        .unwrap();
        let start = GridPos::new(1, 1);
        assert!(!maze.can_move(start, Direction::Up));
        assert!(!maze.can_move(start, Direction::Left));
        assert!(maze.can_move(start, Direction::Right));
        assert!(maze.can_move(start, Direction::Down));
    }

    #[test]
    fn tunel_karsi_uca_sarar() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "=======",
            "=@KPMT=",
            "=======",
        ]))
        .unwrap();
        let left_edge = GridPos::new(0, 1);
        let right_edge = GridPos::new(6, 1);
        assert!(maze.can_move(left_edge, Direction::Left));
        assert!(maze.can_move(right_edge, Direction::Right));
        assert_eq!(maze.wrap(left_edge, Direction::Left), GridPos::new(6, 1));
        assert_eq!(maze.wrap(right_edge, Direction::Right), GridPos::new(0, 1));
    }

    #[test]
    fn tunelsiz_kenar_disa_cikamaz() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "######",
            ".@KPMT",
            "######",
        ]))
        .unwrap();
        assert!(!maze.can_move(GridPos::new(0, 1), Direction::Left));
        assert_eq!(maze.wrap(GridPos::new(0, 1), Direction::Left), GridPos::new(-1, 1));
    }

    #[test]
    fn yem_sayimi_azalir() {
        let (mut maze, ..) =
            Maze::parse_with_starts(&rows(&["########", "#@o.KPMT", "########"])).unwrap();
        assert_eq!(maze.pellets_remaining(), 1);
        assert_eq!(maze.power_pellets_remaining(), 1);
        assert_eq!(maze.collectibles_remaining(), 2);
        maze.set_tile(GridPos::new(3, 1), Tile::Empty);
        assert_eq!(maze.pellets_remaining(), 0);
        assert_eq!(maze.collectibles_remaining(), 1);
    }
}
