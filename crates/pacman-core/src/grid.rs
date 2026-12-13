//! Izgara (labirent) modeli: koordinatlar, karo tipleri ve menzil çözümlemesi.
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

/// Izgaradaki bir hücrenin konumu.
///
/// `x` sağa, `y` aşağı doğru artar.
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
    pub const fn stepped(self, dir: crate::Direction) -> Self {
        let (dx, dy) = dir.delta();
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }

    /// Manhattan (şehir) uzaklığı.
    pub const fn manhattan(self, other: GridPos) -> i32 {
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
    Door,
}

impl Tile {
    /// Bu karo yem içerir mi?
    pub const fn is_pellet(self) -> bool {
        matches!(self, Tile::Pellet | Tile::PowerPellet)
    }

    /// Bu karo "yürünebilir" mi? (Duvar ve kapı yürünebilir değildir.)
    pub const fn is_walkable(self) -> bool {
        !matches!(self, Tile::Wall | Tile::Door)
    }
}

/// Menzil çözümlemesinde oluşabilecek hatalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MazeError {
    /// Hiç satır verilmemiş.
    Empty,
    /// Satırların uzunlukları eşit değil.
    RaggedRows {
        /// Kaçıncı satırda sorun var (0 tabanlı).
        row: usize,
        /// O satırın uzunluğu.
        len: usize,
        /// Beklenen uzunluk.
        expected: usize,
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
        /// Hayaletin adı.
        name: &'static str,
    },
}

impl fmt::Display for MazeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MazeError::Empty => write!(f, "menzil boş"),
            MazeError::RaggedRows { row, len, expected } => write!(
                f,
                "{}. satır {len} karakter uzunluğunda, beklenen {expected}",
                row + 1
            ),
            MazeError::UnknownChar { row, col, ch } => write!(
                f,
                "{}. satırın {}. sütununda bilinmeyen karakter: {ch:?}",
                row + 1,
                col + 1
            ),
            MazeError::MissingPacmanStart => write!(f, "Pacman başlangıç noktası bulunamadı"),
            MazeError::MissingGhostStart { name } => {
                write!(f, "{name} hayaletinin başlangıç noktası bulunamadı")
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
    /// Boş bir labirent (genişlik ve yükseklik sıfır).
    pub fn empty() -> Self {
        Self {
            width: 0,
            height: 0,
            tiles: Vec::new(),
        }
    }

    /// Labirentin genişliği (karakter sayısı).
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

    /// Koordinattaki karo duvar mı? (labirent dışı da duvar sayılır)
    pub fn is_wall(&self, pos: GridPos) -> bool {
        !matches!(self.tile_at(pos), Some(tile) if tile.is_walkable())
    }

    /// Bu konumdan verilen yöne hareket edilebilir mi?
    pub fn can_move(&self, pos: GridPos, dir: crate::Direction) -> bool {
        if !dir.is_moving() {
            return false;
        }
        let next = pos.stepped(dir);
        match self.tile_at(next) {
            Some(tile) => tile.is_walkable(),
            // Labirentin dışına çıkan tek geçerli yol tüneldir: tünelin ağzındaki
            // hücreden dışarı yöne hareket edilebilir.
            None => self.is_tunnel_edge(pos),
        }
    }

    /// Verilen konum tünelin ağzında mı? (labirent dışına bakan konum)
    pub fn is_tunnel_edge(&self, pos: GridPos) -> bool {
        let Some(tile) = self.tile_at(pos) else {
            return false;
        };
        tile == Tile::Tunnel
    }

    /// Bir adım sonrasındaki konum; tünelde labirentin karşı ucuna sarar.
    pub fn wrap(&self, pos: GridPos, dir: crate::Direction) -> GridPos {
        let next = pos.stepped(dir);
        if self.tile_at(next).is_some() {
            return next;
        }
        // Dışarı çıktık: eğer o kenar tünel ise karşı uca sar.
        match dir {
            crate::Direction::Left => {
                if pos.x == 0 && self.is_tunnel_edge(GridPos::new(0, pos.y)) {
                    GridPos::new(self.width as i32 - 1, pos.y)
                } else {
                    next
                }
            }
            crate::Direction::Right => {
                if pos.x == self.width as i32 - 1 && self.is_tunnel_edge(pos) {
                    GridPos::new(0, pos.y)
                } else {
                    next
                }
            }
            _ => next,
        }
    }

    /// Kalan yem sayısı.
    pub fn pellets_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| t.is_pellet()).count()
    }

    /// Başlangıçtaki toplam yem sayısı (kontrol için saklanır).
    pub fn pellet_count(&self) -> usize {
        self.pellets_remaining()
    }

    /// Labirenti metin satırlarından okur.
    ///
    /// Satır uzunlukları eşit olmalıdır. `start` ve `ghost_starts` çıktı
    /// parametreleri ile başlangıç konumları toplanır.
    pub fn parse(
        rows: &[String],
        start: &mut Option<GridPos>,
        ghost_starts: &mut Vec<(char, GridPos)>,
    ) -> Result<Self, MazeError> {
        if rows.is_empty() {
            return Err(MazeError::Empty);
        }
        let width = rows[0].chars().count();
        let mut tiles = Vec::with_capacity(width * rows.len());
        for (row_index, row) in rows.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            if chars.len() != width {
                return Err(MazeError::RaggedRows {
                    row: row_index,
                    len: chars.len(),
                    expected: width,
                });
            }
            for (col_index, ch) in chars.into_iter().enumerate() {
                let pos = GridPos::new(col_index as i32, row_index as i32);
                let tile = match ch {
                    '#' => Tile::Wall,
                    '.' => Tile::Pellet,
                    'o' => Tile::PowerPellet,
                    '=' => Tile::Tunnel,
                    '-' => Tile::Door,
                    ' ' => Tile::Empty,
                    '@' => {
                        if start.is_none() {
                            *start = Some(pos);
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
        Ok(Self {
            width,
            height: rows.len(),
            tiles,
        })
    }

    /// Labirenti metin satırlarından okur, başlangıç konumlarını da döndürür.
    pub fn parse_with_starts(
        rows: &[String],
    ) -> Result<(Self, GridPos, Vec<(char, GridPos)>), MazeError> {
        let mut start = None;
        let mut ghosts = Vec::new();
        let maze = Self::parse(rows, &mut start, &mut ghosts)?;
        let start = start.ok_or(MazeError::MissingPacmanStart)?;
        Ok((maze, start, ghosts))
    }

    /// Labirentin tüm hücrelerini satır sırasıyla gezen yardımcı.
    pub fn iter_positions(&self) -> impl Iterator<Item = GridPos> + '_ {
        let (w, h) = (self.width as i32, self.height as i32);
        (0..h).flat_map(move |y| (0..w).map(move |x| GridPos::new(x, y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Direction;

    fn rows(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|l| l.to_string()).collect()
    }

    #[test]
    fn metin_cozumlenir_ve_boyutlar_dogru() {
        let (maze, start, ghosts) = Maze::parse_with_starts(&rows(&[
            "#####",
            "#@K.#",
            "#...#",
            "#####",
        ]))
        .unwrap();

        assert_eq!(maze.width(), 5);
        assert_eq!(maze.height(), 4);
        assert_eq!(maze.len(), 20);
        assert_eq!(start, GridPos::new(1, 1));
        assert_eq!(ghosts, vec![('K', GridPos::new(2, 1))]);
        assert_eq!(maze.tile_at(GridPos::new(0, 0)), Some(Tile::Wall));
        assert_eq!(maze.tile_at(GridPos::new(3, 1)), Some(Tile::Pellet));
    }

    #[test]
    fn ragged_satirlar_hata_verir() {
        let err = Maze::parse_with_starts(&rows(&["#####", "#@..#"])).unwrap_err();
        assert!(matches!(err, MazeError::RaggedRows { row: 1, .. }));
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
    fn pacman_baslangici_olmayan_menzil_hata_verir() {
        let err = Maze::parse_with_starts(&rows(&["#####", "#...#"])).unwrap_err();
        assert_eq!(err, MazeError::MissingPacmanStart);
    }

    #[test]
    fn duvarlar_yurunemez_yemler_yurunebilir() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&["#####", "#@..#", "#####"])).unwrap();
        let start = GridPos::new(1, 1);
        assert!(!maze.can_move(start, Direction::Up));
        assert!(!maze.can_move(start, Direction::Left));
        assert!(maze.can_move(start, Direction::Right));
        assert!(maze.can_move(start, Direction::Down));
    }

    #[test]
    fn tunel_karsi_uca_sarar() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "=====",
            "#@..#",
            "=====",
        ]))
        .unwrap();
        let left_edge = GridPos::new(0, 1);
        let right_edge = GridPos::new(4, 1);
        assert!(maze.can_move(left_edge, Direction::Left));
        assert!(maze.can_move(right_edge, Direction::Right));
        assert_eq!(maze.wrap(left_edge, Direction::Left), GridPos::new(4, 1));
        assert_eq!(maze.wrap(right_edge, Direction::Right), GridPos::new(0, 1));
    }

    #[test]
    fn tünelsiz_kenar_disa_cikamaz() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&["#####", "#@..#", "#####"])).unwrap();
        assert!(!maze.can_move(GridPos::new(0, 1), Direction::Left));
        assert_eq!(maze.wrap(GridPos::new(0, 1), Direction::Left), GridPos::new(-1, 1));
    }

    #[test]
    fn yem_sayimi_azalir() {
        let (mut maze, ..) = Maze::parse_with_starts(&rows(&["#####", "#@o.#", "#####"])).unwrap();
        assert_eq!(maze.pellets_remaining(), 2);
        maze.set_tile(GridPos::new(2, 1), Tile::Empty);
        assert_eq!(maze.pellets_remaining(), 1);
    }
}
