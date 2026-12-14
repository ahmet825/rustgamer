//! Menzil (level) tanımları.
//!
//! Her menzil, düz metin olarak yazılmış bir labirenttir. Metindeki karakterler
//! [`crate::maze::Maze::parse_with_starts`] tarafından okunur.
//!
//! Karakter sözlüğü:
//!
//! | Karakter | Anlam |
//! |---|---|
//! | `#` | duvar |
//! | `.` | normal yem |
//! | `o` | güçlendirici yem |
//! | `=` | tünel (kenarlardan karşı uca geçilir) |
//! | `-` | hayalet evinin kapısı |
//! | `@` | Pacman'ın başlangıç noktası |
//! | `K` | Blinky (kırmızı) başlangıç noktası |
//! | `P` | Pinky (pembe) başlangıç noktası |
//! | `M` | Inky (mavi) başlangıç noktası |
//! | `T` | Clyde (turuncu) başlangıç noktası |
//! | ` ` | boş koridor |

use crate::grid::GridPos;
use crate::maze::{Maze, MazeError};

/// Klasik arcade Pacman labirenti: 28 sütun, 31 satır.
///
/// 14. satırda tünel vardır; labirentin iki ucu birbirine bağlıdır. Klasik
/// dağılımda 240 normal yem ve 4 güçlendirici bulunur (toplam 244 toplanabilir
/// kalem).
pub const CLASSIC_MAZE_ROWS: [&str; 31] = [
    "############################",
    "#............##............#",
    "#.####.#####.##.#####.####.#",
    "#o####.#####.##.#####.####o#",
    "#.####.#####.##.#####.####.#",
    "#..........................#",
    "#.####.##.########.##.####.#",
    "#.####.##.########.##.####.#",
    "#......##....##....##......#",
    "######.##### ## #####.######",
    "######.##### ## #####.######",
    "######.##   .K .   ##.######",
    "######.## ###--### ##.######",
    "######.## # P  MT# ##.######",
    "==========########==========",
    "######.## ######## ##.######",
    "######.##          ##.######",
    "######.## ######## ##.######",
    "######.## ######## ##.######",
    "######.## ######## ##.######",
    "#............##............#",
    "#.####.#####.##.#####.####.#",
    "#.####.#####.##.#####.####.#",
    "#o..##.......@ .......##..o#",
    "###.##.##.########.##.##.###",
    "###.##.##.########.##.##.###",
    "#......##....##....##......#",
    "#.##########.##.##########.#",
    "#.##########.##.##########.#",
    "#..........................#",
    "############################",
];

/// Tek bir oyun menzili.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    /// Menzil numarası (0'dan başlar).
    pub index: usize,
    /// Menzil adı.
    pub name: String,
    /// Labirent satırları.
    pub rows: Vec<String>,
    /// Pacman'ın başlangıç konumu.
    pub pacman_start: GridPos,
    /// Hayaletlerin başlangıç konumları (karakter sırasıyla).
    pub ghost_starts: Vec<(char, GridPos)>,
    /// Bir güçlendirici yem yendiğinde hayaletlerin korku süresi (saniye).
    pub fright_seconds: u32,
    /// Pacman'ın birim tikte kat ettiği hücre sayısı.
    pub pacman_speed: f32,
}

impl Level {
    /// Menzili metin satırlarından oluşturur.
    ///
    /// Satır uzunlukları eşit olmalı, tam olarak bir Pacman başlangıcı
    /// bulunmalı ve dört hayaletin başlangıcı tanımlanmış olmalıdır. Eksik
    /// hayalet varsa [`MazeError::MissingGhostStart`] döner.
    pub fn parse(
        index: usize,
        name: &str,
        rows: &[&str],
        fright_seconds: u32,
        pacman_speed: f32,
    ) -> Result<Self, MazeError> {
        let owned: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
        let (_maze, pacman_start, ghost_starts) = Maze::parse_with_starts(&owned)?;

        Ok(Self {
            index,
            name: name.to_string(),
            rows: owned,
            pacman_start,
            ghost_starts,
            fright_seconds,
            pacman_speed,
        })
    }

    /// Menzilin labirentini oluşturur.
    pub fn to_maze(&self) -> Result<Maze, MazeError> {
        Maze::parse(&self.rows)
    }
}

/// Menzil koleksiyonu.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelSet {
    levels: Vec<Level>,
}

impl LevelSet {
    /// Menzillerden oluşan bir küme.
    pub fn new(levels: Vec<Level>) -> Self {
        Self { levels }
    }

    /// Oyunla birlikte gelen menziller.
    ///
    /// Klasik arcade oyununda olduğu gibi üç menzil de aynı labirenti kullanır;
    /// artan menzillerde hayaletlerin korku süresi azalır.
    pub fn builtin() -> Self {
        Self::new(vec![
            Level::parse(0, "Klasik Başlangıç", &CLASSIC_MAZE_ROWS, 6, 1.0)
                .expect("gömülü 0. menzil geçerli"),
            Level::parse(1, "Klasik Devam", &CLASSIC_MAZE_ROWS, 5, 1.0)
                .expect("gömülü 1. menzil geçerli"),
            Level::parse(2, "Klasik Final", &CLASSIC_MAZE_ROWS, 4, 0.95)
                .expect("gömülü 2. menzil geçerli"),
        ])
    }

    /// Menzil sayısı.
    pub fn len(&self) -> usize {
        self.levels.len()
    }

    /// Küme boş mu?
    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
    }

    /// Tüm menziller.
    pub fn levels(&self) -> &[Level] {
        &self.levels
    }

    /// Numaraya göre menzil.
    pub fn get(&self, index: usize) -> Option<&Level> {
        self.levels.get(index)
    }
}

impl Default for LevelSet {
    fn default() -> Self {
        Self::builtin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direction::Direction;
    use std::collections::VecDeque;

    /// BFS ile Pacman'ın başlangıcından tüm yemlere ulaşılabilir mi?
    fn all_pellets_reachable(level: &Level) -> bool {
        let maze = level.to_maze().unwrap();
        let mut seen = vec![false; maze.len()];
        let mut queue = VecDeque::new();
        let start = level.pacman_start;
        seen[(start.y as usize) * maze.width() + start.x as usize] = true;
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            for dir in Direction::ALL {
                if !maze.can_move(pos, dir) {
                    continue;
                }
                let next = maze.wrap(pos, dir);
                let idx = (next.y as usize) * maze.width() + next.x as usize;
                if !seen[idx] {
                    seen[idx] = true;
                    queue.push_back(next);
                }
            }
        }

        let all_reachable = maze.iter_positions().all(|pos| {
            let tile = maze.tile_at(pos).unwrap();
            !tile.is_pellet() || seen[(pos.y as usize) * maze.width() + pos.x as usize]
        });
        all_reachable
    }

    #[test]
    fn gomulu_menziller_gecerli() {
        let set = LevelSet::builtin();
        assert_eq!(set.len(), 3);
        for level in set.levels() {
            assert!(level.to_maze().is_ok(), "{} çözümlenemedi", level.name);
            assert_eq!(level.ghost_starts.len(), 4);
        }
    }

    #[test]
    fn her_menzilin_satirlari_ayni_boyutta() {
        for level in LevelSet::builtin().levels() {
            let width = level.rows[0].chars().count();
            for (i, row) in level.rows.iter().enumerate() {
                assert_eq!(row.chars().count(), width, "{} {}. satır", level.name, i + 1);
            }
        }
    }

    #[test]
    fn her_menzilde_tum_yemlere_ulasilabilir() {
        for level in LevelSet::builtin().levels() {
            assert!(
                all_pellets_reachable(level),
                "{} menzilinde yemlere ulaşılamıyor",
                level.name
            );
        }
    }

    #[test]
    fn klasik_labirent_ozellikleri() {
        let levels = LevelSet::builtin();
        let level = &levels.levels()[0];
        let maze = level.to_maze().unwrap();
        assert_eq!(maze.width(), 28);
        assert_eq!(maze.height(), 31);
        assert_eq!(maze.pellets_remaining(), 240);
        assert_eq!(maze.power_pellets_remaining(), 4);
        assert_eq!(maze.collectibles_remaining(), 244);
    }

    #[test]
    fn tunel_14_satirdadir() {
        let levels = LevelSet::builtin();
        let level = &levels.levels()[0];
        let maze = level.to_maze().unwrap();
        assert_eq!(maze.tile_at(GridPos::new(0, 14)), Some(crate::grid::Tile::Tunnel));
        assert_eq!(
            maze.tile_at(GridPos::new(27, 14)),
            Some(crate::grid::Tile::Tunnel)
        );
    }
}
