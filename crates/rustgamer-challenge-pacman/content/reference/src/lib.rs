//! # pacman-challenge
//!
//! RustGamer "Klasik Pacman" coding challenge'ının çalışan referans
//! uygulaması. Oyun mantığı oyun motorundan bağımsızdır: ızgara, hareket,
//! hayalet yapay zekâsı, puanlama ve menzil geçişleri burada yaşar.
//!
//! ## Hızlı başlangıç
//!
//! ```
//! use pacman_challenge::{Direction, Game};
//!
//! let mut game = Game::new(42); // 42 tohumlu deterministik oyun
//! let events = game.step(Direction::Left);
//! println!("puan: {}, yem kaldı: {}", game.score(), game.pellets_remaining());
//! # let _ = events;
//! ```

#![forbid(unsafe_code)]

pub mod ai;
pub mod direction;
pub mod entities;
pub mod game;
pub mod grid;
pub mod level;
pub mod movement;
pub mod policy;
pub mod rng;
pub mod world;

pub use ai::{choose_ghost_direction, frighten_ghosts, ghost_target, move_ghosts};
pub use direction::Direction;
pub use entities::{Ghost, GhostMode, GhostPersonality, Pacman};
pub use game::{check_level_complete, resolve_collisions, Game};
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
