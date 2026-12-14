//! Bölüm 11 — Oyun Döngüsü
//!
//! Oyunu bir tik ilerleten cephe (facade) katmanı.
//!
//! Bu bölümde src/ altındaki görevli fonksiyonların gövdelerini uygularsın.
//! Tip tanımları ve imzalar hazırdır; gövdeleri 	odo!() ile doldurman gerekir.

pub mod ai;
pub mod collision;
pub mod direction;
pub mod entities;
pub mod fright;
pub mod game;
pub mod grid;
pub mod level;
pub mod maze;
pub mod maze_ops;
pub mod movement;
pub mod policy;
pub mod rng;
pub mod scoring;
pub mod world;

pub use ai::{choose_ghost_direction, ghost_target, move_ghosts};
pub use collision::{check_level_complete, resolve_collisions};
pub use direction::Direction;
pub use entities::{Ghost, GhostMode, GhostPersonality, Pacman};
pub use fright::frighten_ghosts;
pub use game::Game;
pub use grid::{GridPos, Tile};
pub use level::{Level, LevelSet};
pub use maze::{Maze, MazeError};
pub use movement::move_pacman;
pub use policy::{GreedyPolicy, Policy, RandomPolicy};
pub use rng::Rng;
pub use scoring::{add_score, eat_at, GHOST_POINTS, PELLET_POINTS, POWER_PELLET_POINTS};
pub use world::{Event, Phase, World, EXTRA_LIFE_THRESHOLD, STARTING_LIVES, TICKS_PER_SECOND};