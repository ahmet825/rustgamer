//! Oyun döngüsü: adım orkestrasyonu.
//!
//! `Game` ince bir sarmalayıcıdır; tüm durum [`crate::world::World`] içinde
//! yaşar. `step` bu durumu bir tik ilerletir ve adımda gerçekleşen olayları
//! döndürür.

use crate::ai::move_ghosts;
use crate::collision::{check_level_complete, resolve_collisions};
use crate::direction::Direction;
use crate::entities::GhostMode;
use crate::movement::move_pacman;
use crate::world::{Event, Phase, World};

/// Oyunun tam durumunu taşıyan cephe (facade).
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
