//! Bölüm 5 — Hayaletler
//!
//! Dört hayaletin hareketi, hedef seçimi ve korku modu.
//!
//! Bu bölümde `src/ai.rs` dosyasındaki görevli fonksiyonları uygularsın.
//! Tip tanımları ve imzalar hazırdır; gövdeleri `todo!()` ile doldurman gerekir.

pub mod ai;
pub mod direction;
pub mod entities;
pub mod grid;
pub mod level;
pub mod movement;
pub mod policy;
pub mod rng;
pub mod world;

pub use ai::{choose_ghost_direction, frighten_ghosts, ghost_target, move_ghosts};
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
