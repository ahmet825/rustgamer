//! Bölüm 4 — Hareket ve Puanlama
//!
//! Pacman'ın ızgarada yürüyüşü, yem toplaması ve puanlaması.
//!
//! Bu bölümde `src/movement.rs` dosyasındaki görevli fonksiyonları uygularsın.
//! Tip tanımları ve imzalar hazırdır; gövdeleri `todo!()` ile doldurman gerekir.

pub mod direction;
pub mod entities;
pub mod grid;
pub mod level;
pub mod movement;
pub mod policy;
pub mod rng;
pub mod world;

pub use direction::Direction;
pub use entities::{Ghost, GhostMode, GhostPersonality, Pacman};
pub use grid::{GridPos, Maze, MazeError, Tile};
pub use level::{Level, LevelSet};
pub use movement::{
    add_score, eat_at, move_pacman, GHOST_POINTS, PELLET_POINTS, POWER_PELLET_POINTS,
};
pub use policy::{GreedyPolicy, Policy, RandomPolicy};
pub use rng::Rng;
pub use world::{
    Event, Phase, World, EXTRA_LIFE_THRESHOLD, STARTING_LIVES, TICKS_PER_SECOND,
};
