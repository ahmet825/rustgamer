//! Oyun döngüsü: adım orkestrasyonu, çarpışmalar, canlar ve menzil geçişi.

use crate::ai::move_ghosts;
use crate::direction::Direction;
use crate::entities::GhostMode;
use crate::movement::{add_score, move_pacman, GHOST_POINTS};
use crate::world::{Event, Phase, World};

/// Oyunun tam durumunu taşıyan cephe (facade).
///
/// `Game` ince bir sarmalayıcıdır; tün durum [`World`] içinde yaşar.
#[derive(Debug, Clone)]
pub struct Game {
    world: World,
}

impl Game {
    /// Birinci menzilden başlayan yeni oyun.
    pub fn new(seed: u64) -> Self {
        Self::with_level(0, seed)
    }

    /// Belirli bir menzilden başlayan yeni oyun.
    pub fn with_level(level_index: usize, seed: u64) -> Self {
        Self {
            world: World::new(level_index, seed),
        }
    }

    /// Oyunu bir tik ilerletir ve adımda gerçekleşen olayları döndürür.
    ///
    /// Sıra: korku sayacı → Pacman hareketi → hayalet hareketi → çarpışmalar →
    /// menzil kontrolü.
    pub fn step(&mut self, input: Direction) -> Vec<Event> {
        let mut events = Vec::new();
        if self.world.phase != Phase::Playing {
            return events;
        }

        self.world.tick += 1;

        // Korku sayacı: süre bitince korkan hayaletler tekrar peşine düşer.
        if self.world.frightened_ticks > 0 {
            self.world.frightened_ticks -= 1;
            if self.world.frightened_ticks == 0 {
                for ghost in &mut self.world.ghosts {
                    if ghost.mode == GhostMode::Frightened {
                        ghost.mode = GhostMode::Chase;
                    }
                }
            }
        }

        move_pacman(&mut self.world, input, &mut events);
        move_ghosts(&mut self.world);
        resolve_collisions(&mut self.world, &mut events);
        check_level_complete(&mut self.world, &mut events);

        events
    }

    /// Oyun durumu.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Değiştirilebilir oyun durumu.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Toplam puan.
    pub fn score(&self) -> u32 {
        self.world.score
    }

    /// Kalan hayat sayısı.
    pub fn lives(&self) -> u8 {
        self.world.lives
    }

    /// Oyun fazı.
    pub fn phase(&self) -> Phase {
        self.world.phase
    }

    /// Geçen tik sayısı.
    pub fn tick(&self) -> u64 {
        self.world.tick
    }

    /// Kalan normal yem sayısı.
    pub fn pellets_remaining(&self) -> usize {
        self.world.maze.pellets_remaining()
    }

    /// Oynanan menzilin numarası.
    pub fn level_index(&self) -> usize {
        self.world.level_index
    }

    /// Menzil sayısı.
    pub fn level_count(&self) -> usize {
        self.world.level_count()
    }
}

/// `Game`, dünya durumuna `Deref` eder; böylece `&game` yerine `&game.world()`
/// yazmadan politikalara verebilirsiniz.
impl std::ops::Deref for Game {
    type Target = World;

    fn deref(&self) -> &World {
        &self.world
    }
}

/// Çarpışmaları çözer.
///
/// Korku modundaki hayalet yenir (200 puan). Evine dönmeye çalışan hayalet
/// dokunmaz. Diğer durumlarda Pacman bir can kaybeder; canlar biterse oyun
/// biter, kalmışsa konumlar başlangıca döner.
pub fn resolve_collisions(world: &mut World, events: &mut Vec<Event>) {
    let pacman_pos = world.pacman.pos;
    for index in 0..world.ghosts.len() {
        if world.ghosts[index].pos != pacman_pos {
            continue;
        }
        match world.ghosts[index].mode {
            GhostMode::Frightened => {
                world.ghosts[index].mode = GhostMode::Eaten;
                add_score(world, GHOST_POINTS, events);
                events.push(Event::GhostEaten {
                    ghost: index,
                    points: GHOST_POINTS,
                });
            }
            GhostMode::Eaten => {}
            _ => {
                world.lives = world.lives.saturating_sub(1);
                events.push(Event::PacmanDied {
                    remaining_lives: world.lives,
                });
                if world.lives == 0 {
                    world.phase = Phase::GameOver;
                    events.push(Event::GameOver);
                } else {
                    world.reset_positions();
                }
                return;
            }
        }
    }
}

/// Menzilde toplanacak bir şey kalmadıysa sonraki menzile geçilir.
///
/// Son menzil de bittiyse oyun kazanılmış olur.
pub fn check_level_complete(world: &mut World, events: &mut Vec<Event>) {
    if world.maze.collectibles_remaining() > 0 {
        return;
    }

    events.push(Event::LevelComplete {
        level_index: world.level_index,
    });

    if world.level_index + 1 < world.level_count() {
        world.level_index += 1;
        world.load_level();
        events.push(Event::LevelStarted {
            level_index: world.level_index,
        });
    } else {
        world.phase = Phase::Victory;
        events.push(Event::Victory);
    }
}
