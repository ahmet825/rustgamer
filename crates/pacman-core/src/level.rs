//! Menzil (level) tanımları.
//!
//! Her menzil, düz metin olarak yazılmış bir labirenttir. Metindeki
//! karakterler [`crate::grid::Maze::parse_with_starts`] tarafından okunur.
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

use crate::entities::GhostPersonality;
use crate::grid::{GridPos, Maze, MazeError};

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
    /// Hayaletlerin başlangıç konumları (kişilik sırasıyla).
    pub ghosts: Vec<(GhostPersonality, GridPos)>,
    /// Bir güçlendirici yem yendiğinde hayaletlerin korku süresi (saniye).
    pub fright_seconds: u32,
    /// Pacman'ın birim tikte kat ettiği hücre sayısı.
    pub pacman_speed: f32,
}

impl Level {
    /// Menzili metin satırlarından oluşturur.
    ///
    /// Satır uzunlukları eşit olmalı, tam olarak bir Pacman başlangıcı
    /// bulunmalı ve dört hayaletin başlangıcı tanımlanmış olmalıdır.
    pub fn parse(
        index: usize,
        name: &str,
        rows: &[&str],
        fright_seconds: u32,
        pacman_speed: f32,
    ) -> Result<Self, MazeError> {
        let owned: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
        let (maze, pacman_start, ghost_marks) = Maze::parse_with_starts(&owned)?;

        let mut ghosts = Vec::new();
        for (ch, pos) in ghost_marks {
            let personality = GhostPersonality::from_char(ch).ok_or(MazeError::UnknownChar {
                row: pos.y as usize,
                col: pos.x as usize,
                ch,
            })?;
            ghosts.push((personality, pos));
        }
        for personality in GhostPersonality::ALL {
            if !ghosts.iter().any(|(p, _)| *p == personality) {
                return Err(MazeError::MissingGhostStart {
                    name: personality.name(),
                });
            }
        }
        // Hayaletleri karakter sırasına göre sabitle (Blinky, Pinky, Inky, Clyde).
        ghosts.sort_by_key(|(p, _)| match p {
            GhostPersonality::Blinky => 0,
            GhostPersonality::Pinky => 1,
            GhostPersonality::Inky => 2,
            GhostPersonality::Clyde => 3,
        });

        // Labirent genişliğini/yüksekliğini doğrulamak için çözümleme sonucu kullanılır.
        debug_assert!(maze.width() > 0 && maze.height() > 0);

        Ok(Self {
            index,
            name: name.to_string(),
            rows: owned,
            pacman_start,
            ghosts,
            fright_seconds,
            pacman_speed,
        })
    }

    /// Menzilin labirentini oluşturur.
    pub fn to_maze(&self) -> Result<Maze, MazeError> {
        let mut start = None;
        let mut ghosts = Vec::new();
        Maze::parse(&self.rows, &mut start, &mut ghosts)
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
    pub fn builtin() -> Self {
        Self::new(vec![
            Level::parse(
                0,
                "Klasik Başlangıç",
                &[
                    "#####################",
                    "#o.................o#",
                    "#.####.###.###.####.#",
                    "#.#......#.#......#.#",
                    "#.#.####.#.#.####.#.#",
                    "#.#......#.#......#.#",
                    "#.####.###.###.####.#",
                    "#...................#",
                    "##.######...######.##",
                    "#...................#",
                    "#.#######...#######.#",
                    "#.#.....#.K.#.....#.#",
                    "#.#.###.#PM.#.###.#.#",
                    "#.#.....#.T.#.....#.#",
                    "#.#######...#######.#",
                    "#...................#",
                    "#.####.###.###.####.#",
                    "#.........@.........#",
                    "#.#.####.#.#.####.#.#",
                    "#.#......#.#......#.#",
                    "#.####.###.###.####.#",
                    "#o.................o#",
                    "#####################",
                ],
                6,
                1.0,
            )
            .expect("gömülü 0. menzil geçerli"),
            Level::parse(
                1,
                "Tünelli Koridor",
                &[
                    "#####################",
                    "#o.................o#",
                    "#.#######...#######.#",
                    "#.#.....#.#.#.....#.#",
                    "#.#.###.#.#.#.###.#.#",
                    "#.#.#...#.#.#.#...#.#",
                    "#.#.###.#.#.#.###.#.#",
                    "#.#.....#.#.#.....#.#",
                    "#.#######...#######.#",
                    "#...................#",
                    "##.######...######.##",
                    "=.................=",
                    "#.#######...#######.#",
                    "#.#.....#.T.#.....#.#",
                    "#.#.###.#.M.#.###.#.#",
                    "#.#.....#.P.#.....#.#",
                    "#.#######.K.#######.#",
                    "#...................#",
                    "#.###.###...###.###.#",
                    "#.#...#.#.#.#...#.#.#",
                    "#.###.###...###.###.#",
                    "#o.................o#",
                    "#####################",
                ],
                6,
                1.0,
            )
            .expect("gömülü 1. menzil geçerli"),
            Level::parse(
                2,
                "Halka Labirent",
                &[
                    "#####################",
                    "#o........@........o#",
                    "#.########.########.#",
                    "#.#...............#.#",
                    "#.#.##.##########.#.#",
                    "#.#.#...........#.#.#",
                    "#.#.#.##.######.#.#.#",
                    "#.#.#.#.......#.#.#.#",
                    "#.#.#.#.###.#.#.#.#.#",
                    "#.#.#.#.#.K.#.#.#.#.#",
                    "#.#.#.#.#P..#.#.#.#.#",
                    "#.#.#.#.#..M#.#.#.#.#",
                    "#.#.#.#.#...#.#.#.#.#",
                    "#.#.#.#.#.T.#.#.#.#.#",
                    "#.#.#.#.#####.#.#.#.#",
                    "#.#.#.#.......#.#.#.#",
                    "#.#.#.#########.#.#.#",
                    "#.#.#############.#.#",
                    "#.#...............#.#",
                    "#.#################.#",
                    "#o.................o#",
                    "#####################",
                ],
                8,
                0.95,
            )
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
            for dir in crate::Direction::ALL {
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

        // Not: `iter_positions()` geçicisi `maze`'den ödünç alır; sonuç ayrı bir
        // değişkende tutulur, aksi halde blok sonunda `maze` düşürüldükten sonra
        // geçici yok edilir ve derleyici borç hatası verir.
        let hepsi_ulasilabilir = maze.iter_positions().all(|pos| {
            let tile = maze.tile_at(pos).unwrap();
            !tile.is_pellet() || seen[(pos.y as usize) * maze.width() + pos.x as usize]
        });
        hepsi_ulasilabilir
    }

    #[test]
    fn gomulu_menziller_gecerli() {
        let set = LevelSet::builtin();
        assert_eq!(set.len(), 3);
        for level in set.levels() {
            assert!(level.to_maze().is_ok(), "{} çözümlenemedi", level.name);
            assert_eq!(level.ghosts.len(), 4);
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
    fn tunelli_menzilde_tunel_var() {
        let levels = LevelSet::builtin();
        let level = &levels.levels()[1];
        let maze = level.to_maze().unwrap();
        assert_eq!(maze.tile_at(GridPos::new(0, 11)), Some(crate::grid::Tile::Tunnel));
        assert_eq!(maze.tile_at(GridPos::new(20, 11)), Some(crate::grid::Tile::Tunnel));
    }

    #[test]
    fn hayalet_kisilikleri_hepsi_tanimli() {
        for level in LevelSet::builtin().levels() {
            let names: Vec<&str> = level.ghosts.iter().map(|(p, _)| p.name()).collect();
            assert!(names.contains(&"Blinky"));
            assert!(names.contains(&"Pinky"));
            assert!(names.contains(&"Inky"));
            assert!(names.contains(&"Clyde"));
        }
    }
}
