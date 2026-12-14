//! Oyunun dünya durumu: labirent, varlıklar, puan, canlar ve oyun fazı.
//!
//! `World` oyunun tüm değişken durumunu taşır; hareket, yapay zekâ ve oyun
//! döngüsü modülleri bu durumu değiştirir.

use crate::entities::{Ghost, GhostMode, GhostPersonality, Pacman};
use crate::grid::GridPos;
use crate::level::{Level, LevelSet};
use crate::maze::Maze;
use crate::rng::Rng;

/// Saniyedeki oyun tik sayısı.
pub const TICKS_PER_SECOND: u32 = 60;

/// Bu puana ulaşıldığında bir ekstra hayat verilir.
pub const EXTRA_LIFE_THRESHOLD: u32 = 10_000;

/// Oyun başlangıcındaki hayat sayısı.
pub const STARTING_LIVES: u8 = 3;

/// Oyunun hangi aşamada olduğu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Oyun sürüyor.
    Playing,
    /// Bütün menziller bitti: kazanıldı.
    Victory,
    /// Hayatlar bitti: kaybedildi.
    GameOver,
}

/// Bir adımda gerçekleşen olaylar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Pacman bir hücre ilerledi.
    PacmanMoved {
        /// Önceki konum.
        from: GridPos,
        /// Yeni konum.
        to: GridPos,
    },
    /// Bir normal yem yendi.
    PelletEaten {
        /// Yemin bulunduğu konum.
        pos: GridPos,
        /// Kazanılan puan.
        points: u32,
    },
    /// Bir güçlendirici yem yendi.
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

/// Oyunun tam durumu.
#[derive(Debug, Clone)]
pub struct World {
    /// Oynanan labirent.
    pub maze: Maze,
    /// Pacman'ın durumu.
    pub pacman: Pacman,
    /// Hayaletlerin durumu.
    pub ghosts: Vec<Ghost>,
    /// Toplam puan.
    pub score: u32,
    /// Kalan hayat sayısı.
    pub lives: u8,
    /// Oyun fazı.
    pub phase: Phase,
    /// Deterministik rastgele sayı üreteci.
    pub rng: Rng,
    /// Geçen tik sayısı.
    pub tick: u64,
    /// Hayaletlerin korku modunda kalan süresi (tik).
    pub frightened_ticks: u32,
    /// Bir sonraki ekstra hayatın verileceği puan eşiği.
    pub next_extra_life: u32,
    /// Oynanan menzilin numarası.
    pub level_index: usize,
    /// Menzil koleksiyonu (yeni menzile geçiş için gerekir).
    levels: LevelSet,
}

impl World {
    /// Verilen menzilde yeni bir dünya kurar.
    ///
    /// `level_index` mevcut değilse son menzile sabitlenir.
    pub fn new(level_index: usize, seed: u64) -> Self {
        let levels = LevelSet::builtin();
        let index = level_index.min(levels.len().saturating_sub(1));
        let level = levels
            .get(index)
            .expect("gömülü menziller her zaman mevcut")
            .clone();

        let maze = level.to_maze().expect("gömülü menzil geçerli");
        let pacman = Pacman::new(level.pacman_start);
        let ghosts = level
            .ghost_starts
            .iter()
            .map(|(ch, pos)| {
                let personality =
                    GhostPersonality::from_char(*ch).expect("menzil karakteri geçerli");
                Ghost::new(personality, *pos)
            })
            .collect();

        Self {
            maze,
            pacman,
            ghosts,
            score: 0,
            lives: STARTING_LIVES,
            phase: Phase::Playing,
            rng: Rng::new(seed),
            tick: 0,
            frightened_ticks: 0,
            next_extra_life: EXTRA_LIFE_THRESHOLD,
            level_index: index,
            levels,
        }
    }

    /// Oynanan menzilin bilgileri.
    pub fn level(&self) -> &Level {
        self.levels
            .get(self.level_index)
            .expect("gömülü menziller her zaman mevcut")
    }

    /// Menzil sayısı.
    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    /// Mevcut menzili baştan yükler (puana ve canlara dokunmadan).
    pub fn load_level(&mut self) {
        let level = self.level().clone();
        self.maze = level.to_maze().expect("gömülü menzil geçerli");
        self.reset_positions();
    }

    /// Pacman ve hayaletleri başlangıç konumlarına döndürür.
    pub fn reset_positions(&mut self) {
        let level = self.level().clone();
        self.pacman = Pacman::new(level.pacman_start);
        self.ghosts = level
            .ghost_starts
            .iter()
            .map(|(ch, pos)| {
                let personality =
                    GhostPersonality::from_char(*ch).expect("menzil karakteri geçerli");
                Ghost::new(personality, *pos)
            })
            .collect();
        self.frightened_ticks = 0;
    }

    /// Oyunu baştan başlatır: ilk menzile döner, puan ve canlar sıfırlanır.
    pub fn restart(&mut self) {
        self.level_index = 0;
        self.score = 0;
        self.lives = STARTING_LIVES;
        self.phase = Phase::Playing;
        self.tick = 0;
        self.frightened_ticks = 0;
        self.next_extra_life = EXTRA_LIFE_THRESHOLD;
        self.load_level();
    }
}

/// Hayaletin korku modunda olduğunu bildiren yardımcı.
pub fn ghosts_frightened(world: &World) -> bool {
    world.frightened_ticks > 0
        || world
            .ghosts
            .iter()
            .any(|ghost| ghost.mode == GhostMode::Frightened)
}
