//! Oyunun ana durumu ve kuralları: hareket, yem toplama, hayalet davranışı,
//! menzil geçişleri ve oyun sonu.
//!
//! Bu modül bilinçli olarak Bevy'den (ya da herhangi bir oyun motorundan)
//! bağımsızdır. Aynı oyun hem pencere hem de terminal içinde, hatta tamamen
//! headsiz olarak oynatılabilir; testler de bu yüzden hızlıdır.

use crate::direction::Direction;
use crate::entities::{Ghost, GhostMode, GhostPersonality, Pacman};
use crate::grid::{GridPos, Maze, Tile};
use crate::level::{Level, LevelSet};
use crate::rng::Rng;

/// Saniyedeki oyun tik sayısı.
pub const TICKS_PER_SECOND: u32 = 60;

/// Normal bir yemin puanı.
pub const PELLET_POINTS: u32 = 10;

/// Güçlendirici yemin puanı.
pub const POWER_PELLET_POINTS: u32 = 50;

/// Yenilen hayaletin puanı.
pub const GHOST_POINTS: u32 = 200;

/// Bu puana ulaşıldığında bir ekstra hayat verilir.
pub const EXTRA_LIFE_THRESHOLD: u32 = 10_000;

/// Başlangıçtaki hayat sayısı.
pub const STARTING_LIVES: u8 = 3;

/// Oyunun hangi aşamada olduğu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamePhase {
    /// Oyun sürüyor.
    Playing,
    /// Bütün menziller bitti: kazanıldı.
    Victory,
    /// Hayatlar bitti: kaybedildi.
    GameOver,
}

/// Bir adımda gerçekleşen olaylar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    /// Pacman bir hücre ilerledi.
    PacmanMoved {
        /// Önceki konum.
        from: GridPos,
        /// Yeni konum.
        to: GridPos,
    },
    /// Bir yem yendi.
    PelletEaten {
        /// Yemin bulunduğu konum.
        pos: GridPos,
        /// Kazanılan puan.
        points: u32,
    },
    /// Güçlendirici yem yendi.
    PowerPelletEaten {
        /// Yemin bulunduğu konum.
        pos: GridPos,
        /// Kazanılan puan.
        points: u32,
    },
    /// Bir hayalet yenildi.
    GhostEaten {
        /// Hayaletin indeksi.
        ghost: usize,
        /// Kazanılan puan.
        points: u32,
    },
    /// Pacman bir hayalete çarptı ve kaybetti.
    PacmanDied {
        /// Kalan hayat sayısı.
        remaining_lives: u8,
    },
    /// Menzil tamamlandı.
    LevelComplete {
        /// Tamamlanan menzilin numarası.
        level_index: usize,
    },
    /// Yeni menzile geçildi.
    LevelStarted {
        /// Başlanan menzilin numarası.
        level_index: usize,
    },
    /// Ekstra hayat verildi.
    ExtraLife {
        /// Toplam hayat sayısı.
        lives: u8,
    },
    /// Oyun bitti (kazanıldı).
    Victory,
    /// Oyun bitti (kaybedildi).
    GameOver,
}

/// Bir adımın özeti.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepReport {
    /// Adımda gerçekleşen olaylar.
    pub events: Vec<GameEvent>,
}

impl StepReport {
    /// Hiç olay olmadı mı?
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Belirli bir olay gerçekleşti mi?
    pub fn contains(&self, event: &GameEvent) -> bool {
        self.events.contains(event)
    }

    /// Adımda kazanılan toplam puan.
    pub fn score_gained(&self) -> u32 {
        self.events
            .iter()
            .map(|event| match event {
                GameEvent::PelletEaten { points, .. }
                | GameEvent::PowerPelletEaten { points, .. }
                | GameEvent::GhostEaten { points, .. } => *points,
                _ => 0,
            })
            .sum()
    }
}

/// Oyunun tam durumu.
#[derive(Debug, Clone)]
pub struct Game {
    levels: LevelSet,
    level_index: usize,
    maze: Maze,
    pacman: Pacman,
    ghosts: Vec<Ghost>,
    score: u32,
    lives: u8,
    phase: GamePhase,
    rng: Rng,
    tick: u64,
    frightened_ticks: u32,
    next_extra_life: u32,
}

impl Game {
    /// Birinci menzilden başlayan yeni oyun.
    pub fn new(seed: u64) -> Self {
        Self::with_level(0, seed)
    }

    /// Belirli bir menzilden başlayan yeni oyun.
    pub fn with_level(level_index: usize, seed: u64) -> Self {
        let levels = LevelSet::builtin();
        let index = level_index.min(levels.len().saturating_sub(1));
        let level = levels
            .get(index)
            .expect("gömülü menziller her zaman mevcut")
            .clone();
        let maze = level.to_maze().expect("gömülü menzil geçerli");
        let pacman = Pacman::new(level.pacman_start);
        let ghosts = level
            .ghosts
            .iter()
            .map(|(personality, pos)| Ghost::new(*personality, *pos))
            .collect();

        Self {
            levels,
            level_index: index,
            maze,
            pacman,
            ghosts,
            score: 0,
            lives: STARTING_LIVES,
            phase: GamePhase::Playing,
            rng: Rng::new(seed),
            tick: 0,
            frightened_ticks: 0,
            next_extra_life: EXTRA_LIFE_THRESHOLD,
        }
    }

    /// Mevcut menzilin bilgileri.
    pub fn level(&self) -> &Level {
        self.levels
            .get(self.level_index)
            .expect("gömülü menziller her zaman mevcut")
    }

    /// Mevcut menzilin numarası.
    pub fn level_index(&self) -> usize {
        self.level_index
    }

    /// Mevcut menzil sayısı.
    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    /// Labirent.
    pub fn maze(&self) -> &Maze {
        &self.maze
    }

    /// Labirentin değiştirilebilir hâli.
    ///
    /// Testlerde yemleri temizlemek gibi işlemler için kullanılır.
    pub fn maze_mut(&mut self) -> &mut Maze {
        &mut self.maze
    }

    /// Pacman'ın durumu.
    pub fn pacman(&self) -> &Pacman {
        &self.pacman
    }

    /// Hayaletlerin durumu.
    pub fn ghosts(&self) -> &[Ghost] {
        &self.ghosts
    }

    /// Toplam puan.
    pub fn score(&self) -> u32 {
        self.score
    }

    /// Kalan hayat sayısı.
    pub fn lives(&self) -> u8 {
        self.lives
    }

    /// Oyun aşaması.
    pub fn phase(&self) -> GamePhase {
        self.phase
    }

    /// Geçen tik sayısı.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Kalan yem sayısı.
    pub fn pellets_remaining(&self) -> usize {
        self.maze.pellets_remaining()
    }

    /// Hayaletlerin korku modunda kalan süresi (tik).
    pub fn frightened_ticks(&self) -> u32 {
        self.frightened_ticks
    }

    /// Hayaletler şu an korku modunda mı?
    pub fn ghosts_frightened(&self) -> bool {
        self.frightened_ticks > 0
    }

    /// Oyunu baştan başlatır (menzil başa döner).
    pub fn restart(&mut self) {
        self.level_index = 0;
        self.score = 0;
        self.lives = STARTING_LIVES;
        self.phase = GamePhase::Playing;
        self.tick = 0;
        self.frightened_ticks = 0;
        self.next_extra_life = EXTRA_LIFE_THRESHOLD;
        self.load_level();
    }

    /// Mevcut menzili baştan yükler (puana dokunmadan).
    pub fn load_level(&mut self) {
        let level = self.level().clone();
        self.maze = level.to_maze().expect("gömülü menzil geçerli");
        self.reset_positions();
    }

    /// Pacman ve hayaletleri başlangıç konumlarına döndürür.
    pub fn reset_positions(&mut self) {
        let level = self.level().clone();
        self.pacman = Pacman::new(level.pacman_start);
        self.pacman.direction = Direction::Left;
        self.ghosts = level
            .ghosts
            .iter()
            .map(|(personality, pos)| Ghost::new(*personality, *pos))
            .collect();
        self.frightened_ticks = 0;
    }

    /// Oyunu bir tik ilerletir.
    ///
    /// `input` oyuncunun bu tikte bastığı yöndür. `Direction::None` "yön
    /// değiştirmedi" demektir.
    pub fn step(&mut self, input: Direction) -> StepReport {
        let mut report = StepReport::default();
        if self.phase != GamePhase::Playing {
            return report;
        }
        self.tick += 1;

        if self.frightened_ticks > 0 {
            self.frightened_ticks -= 1;
            if self.frightened_ticks == 0 {
                for ghost in &mut self.ghosts {
                    if ghost.mode == GhostMode::Frightened {
                        ghost.mode = GhostMode::Chase;
                    }
                }
            }
        }

        self.move_pacman(input, &mut report);
        for index in 0..self.ghosts.len() {
            self.move_ghost(index);
        }
        self.resolve_collisions(&mut report);
        self.check_level_complete(&mut report);

        report
    }

    /// Pacman'ı istenen yöne göre ilerletir.
    fn move_pacman(&mut self, input: Direction, report: &mut StepReport) {
        if input.is_moving() {
            self.pacman.desired = input;
        }

        // İstenen yön ters yönse anında dönüş; değilse yol varsa dön.
        if self.pacman.desired.is_moving() {
            if self.pacman.direction.is_opposite(self.pacman.desired) {
                self.pacman.direction = self.pacman.desired;
            } else if self.maze.can_move(self.pacman.pos, self.pacman.desired) {
                self.pacman.direction = self.pacman.desired;
            }
        }

        self.pacman.progress += self.level().pacman_speed;
        if self.pacman.progress < 1.0 {
            return;
        }
        self.pacman.progress -= 1.0;

        if !self.maze.can_move(self.pacman.pos, self.pacman.direction) {
            return;
        }
        let from = self.pacman.pos;
        let to = self.maze.wrap(from, self.pacman.direction);
        self.pacman.pos = to;
        report.events.push(GameEvent::PacmanMoved { from, to });
        self.eat_at(to, report);
    }

    /// Konumdaki yemi yer.
    fn eat_at(&mut self, pos: GridPos, report: &mut StepReport) {
        let tile = self.maze.tile_at(pos).unwrap_or(Tile::Empty);
        match tile {
            Tile::Pellet => {
                self.maze.set_tile(pos, Tile::Empty);
                self.add_score(PELLET_POINTS, report);
                report.events.push(GameEvent::PelletEaten {
                    pos,
                    points: PELLET_POINTS,
                });
            }
            Tile::PowerPellet => {
                self.maze.set_tile(pos, Tile::Empty);
                self.add_score(POWER_PELLET_POINTS, report);
                report.events.push(GameEvent::PowerPelletEaten {
                    pos,
                    points: POWER_PELLET_POINTS,
                });
                self.frighten_ghosts();
            }
            _ => {}
        }
    }

    /// Puan ekler, gerekirse ekstra hayat verir.
    fn add_score(&mut self, points: u32, report: &mut StepReport) {
        self.score += points;
        while self.score >= self.next_extra_life {
            self.next_extra_life += EXTRA_LIFE_THRESHOLD;
            self.lives += 1;
            report.events.push(GameEvent::ExtraLife { lives: self.lives });
        }
    }

    /// Hayaletleri korku moduna alır.
    fn frighten_ghosts(&mut self) {
        self.frightened_ticks = self.level().fright_seconds * TICKS_PER_SECOND;
        for ghost in &mut self.ghosts {
            if ghost.mode != GhostMode::Eaten {
                ghost.mode = GhostMode::Frightened;
                // Korkan hayaletler yön değiştirir.
                ghost.direction = ghost.direction.opposite();
            }
        }
    }

    /// Bir hayaleti ilerletir.
    fn move_ghost(&mut self, index: usize) {
        let ghost = self.ghosts[index];
        let mode = ghost.mode;

        let mut progress = ghost.progress + ghost.speed();
        if progress < 1.0 {
            self.ghosts[index].progress = progress;
            return;
        }
        progress -= 1.0;

        let Some(direction) = self.choose_ghost_direction(index) else {
            self.ghosts[index].progress = progress;
            return;
        };
        let next = self.maze.wrap(ghost.pos, direction);
        self.ghosts[index].progress = progress;
        self.ghosts[index].pos = next;
        self.ghosts[index].direction = direction;

        if mode == GhostMode::Eaten && next == ghost.home {
            self.ghosts[index].mode = GhostMode::Scatter;
            self.ghosts[index].pos = ghost.home;
        }
    }

    /// Hayaletin bir sonraki yönünü seçer.
    fn choose_ghost_direction(&mut self, index: usize) -> Option<Direction> {
        let ghost = self.ghosts[index];
        let candidates: Vec<Direction> = Direction::ALL
            .iter()
            .copied()
            .filter(|dir| !ghost.direction.is_opposite(*dir) && self.maze.can_move(ghost.pos, *dir))
            .collect();

        if candidates.is_empty() {
            // Dönüş yolu yoksa ters yöne dön; o da kapalıysa dur.
            let opposite = ghost.direction.opposite();
            return if self.maze.can_move(ghost.pos, opposite) {
                Some(opposite)
            } else {
                None
            };
        }

        if ghost.mode == GhostMode::Frightened {
            let pick = self.rng.gen_range(candidates.len());
            return Some(candidates[pick]);
        }

        let target = self.ghost_target(index);
        let mut best = candidates[0];
        let mut best_distance = i32::MAX;
        for direction in candidates {
            let next = self.maze.wrap(ghost.pos, direction);
            let distance = next.manhattan(target);
            if distance < best_distance {
                best_distance = distance;
                best = direction;
            }
        }
        Some(best)
    }

    /// Hayaletin hedeflediği hücre.
    fn ghost_target(&self, index: usize) -> GridPos {
        let ghost = self.ghosts[index];
        let width = self.maze.width() as i32;
        let height = self.maze.height() as i32;
        match ghost.mode {
            GhostMode::Scatter => ghost.personality.scatter_target(width, height),
            GhostMode::Chase => match ghost.personality {
                GhostPersonality::Clyde => {
                    // Pacman'a 8 hücreden yakınsa köşeye kaçar.
                    if self.pacman.pos.manhattan(ghost.pos) > 8 {
                        self.pacman.pos
                    } else {
                        ghost.personality.scatter_target(width, height)
                    }
                }
                _ => {
                    let blinky_pos = self
                        .ghosts
                        .iter()
                        .find(|g| g.personality == GhostPersonality::Blinky)
                        .map(|g| g.pos)
                        .unwrap_or(ghost.pos);
                    ghost.personality.chase_target(self.pacman.pos, blinky_pos)
                }
            },
            GhostMode::Eaten => ghost.home,
            GhostMode::Frightened => ghost.pos,
        }
    }

    /// Çarpışmaları çözer.
    fn resolve_collisions(&mut self, report: &mut StepReport) {
        let pacman_pos = self.pacman.pos;
        for index in 0..self.ghosts.len() {
            if self.ghosts[index].pos != pacman_pos {
                continue;
            }
            match self.ghosts[index].mode {
                GhostMode::Frightened => {
                    self.ghosts[index].mode = GhostMode::Eaten;
                    self.add_score(GHOST_POINTS, report);
                    report.events.push(GameEvent::GhostEaten {
                        ghost: index,
                        points: GHOST_POINTS,
                    });
                }
                GhostMode::Eaten => {}
                _ => {
                    self.lives = self.lives.saturating_sub(1);
                    report.events.push(GameEvent::PacmanDied {
                        remaining_lives: self.lives,
                    });
                    if self.lives == 0 {
                        self.phase = GamePhase::GameOver;
                        report.events.push(GameEvent::GameOver);
                    } else {
                        self.reset_positions();
                    }
                    return;
                }
            }
        }
    }

    /// Menzil bittiyse sonraki menzile geç.
    fn check_level_complete(&mut self, report: &mut StepReport) {
        if self.maze.pellets_remaining() > 0 {
            return;
        }
        report.events.push(GameEvent::LevelComplete {
            level_index: self.level_index,
        });
        if self.level_index + 1 < self.levels.len() {
            self.level_index += 1;
            self.load_level();
            report.events.push(GameEvent::LevelStarted {
                level_index: self.level_index,
            });
        } else {
            self.phase = GamePhase::Victory;
            report.events.push(GameEvent::Victory);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Tile;

    fn game() -> Game {
        Game::new(1234)
    }

    #[test]
    fn yeni_oyun_baslangic_durumuna_sahip() {
        let game = game();
        assert_eq!(game.lives(), STARTING_LIVES);
        assert_eq!(game.score(), 0);
        assert_eq!(game.phase(), GamePhase::Playing);
        assert_eq!(game.level_index(), 0);
        assert_eq!(game.ghosts().len(), 4);
    }

    #[test]
    fn pacman_bir_tickte_bir_hucre_ilerler() {
        let mut game = game();
        let start = game.pacman().pos;
        game.step(Direction::None);
        assert_eq!(game.pacman().pos, start.stepped(Direction::Left));
        assert_eq!(game.tick(), 1);
    }

    #[test]
    fn duvara_carpma_hareketi_durdurur() {
        let mut game = game();
        // Pacman sol taraftaki duvara yaslanmış durumda; sola basınca ilerlemez.
        let before = game.pacman().pos;
        for _ in 0..10 {
            game.step(Direction::Left);
        }
        assert_eq!(game.pacman().pos.x, before.x);
    }

    #[test]
    fn yem_yenince_puan_artar_ve_karo_bosalir() {
        let mut game = game();
        let start = game.pacman().pos;
        let before = game.score();
        let report = game.step(Direction::None);
        assert_eq!(report.score_gained(), PELLET_POINTS);
        assert_eq!(game.score(), before + PELLET_POINTS);
        assert_eq!(game.maze().tile_at(start), Some(Tile::Empty));
    }

    #[test]
    fn ayni_tohum_ayni_oyun_uretir() {
        let mut a = Game::new(7);
        let mut b = Game::new(7);
        for _ in 0..50 {
            a.step(Direction::Right);
            b.step(Direction::Right);
        }
        assert_eq!(a.score(), b.score());
        assert_eq!(a.pacman().pos, b.pacman().pos);
    }

    #[test]
    fn hayaletler_pacmani_takip_edebilir() {
        let mut game = game();
        let pacman = game.pacman().pos;
        let ghost = game.ghosts()[0].pos;
        for _ in 0..40 {
            game.step(Direction::None);
        }
        let moved = game.ghosts()[0].pos != ghost;
        assert!(moved, "hayalet hareket etmedi");
        // Hayaletin hedefi Pacman olmalı: kısa sürede aradaki mesafe azalır.
        let distance = game.ghosts()[0].pos.manhattan(pacman);
        assert!(distance <= 12, "hayalet uzaklaştı: {distance}");
    }

    #[test]
    fn guc_yemi_hayaletleri_korkutur() {
        let mut game = game();
        // Pacman'ı bir güçlendirici yemin yanına taşı.
        let power = game
            .maze()
            .iter_positions()
            .find(|pos| game.maze().tile_at(*pos) == Some(Tile::PowerPellet))
            .unwrap();
        game.pacman.pos = power.stepped(Direction::Left);
        game.step(Direction::None);
        assert!(game.ghosts_frightened());
        assert!(game.ghosts().iter().all(|g| g.is_frightened()));
    }

    #[test]
    fn hayatlar_bitince_oyun_biter() {
        let mut game = game();
        let ghost_pos = game.ghosts()[0].pos;
        game.lives = 1;
        game.pacman.pos = ghost_pos;
        let report = game.step(Direction::None);
        assert!(report.contains(&GameEvent::GameOver));
        assert_eq!(game.phase(), GamePhase::GameOver);
        assert_eq!(game.lives(), 0);
    }

    #[test]
    fn ekstra_hayat_verilir() {
        let mut game = game();
        game.score = EXTRA_LIFE_THRESHOLD - 1;
        let before = game.lives();
        let mut report = StepReport::default();
        game.add_score(1, &mut report);
        assert_eq!(game.lives(), before + 1);
        assert!(report.contains(&GameEvent::ExtraLife { lives: before + 1 }));
    }
}
