//! # pacman-core
//!
//! Pacman oyununun oyun motoru bağımsız mantığı.
//!
//! Bu krate oyunu "nasıl oynanır" kısmından ayırır: ızgara, hareket,
//! yem toplama, hayalet yapay zekâsı, menzil geçişleri ve oyun sonu
//! kuralları burada yaşar. Üstünde hiçbir oyun motoru yoktur; bu sayede
//!
//! * testler saniyeler yerine milisaniyelerde çalışır,
//! * aynı mantık hem pencere hem terminal hem de headsiz olarak kullanılır,
//! * CLI aracı oyunu gerçekten açmadan da aynı kuralları uygulayabilir.
//!
//! ## Hızlı başlangıç
//!
//! ```
//! use pacman_core::{Direction, Game};
//!
//! let mut game = Game::new(42); // 42 tohumlu deterministik oyun
//! let report = game.step(Direction::Left);
//! println!("puan: {}, yem kaldı: {}", game.score(), game.pellets_remaining());
//! # let _ = report;
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod direction;
pub mod entities;
pub mod game;
pub mod grid;
pub mod level;
pub mod policy;
pub mod rng;

pub use direction::Direction;
pub use entities::{Ghost, GhostMode, GhostPersonality, Pacman};
pub use game::{
    Game, GameEvent, GamePhase, StepReport, EXTRA_LIFE_THRESHOLD, GHOST_POINTS,
    PELLET_POINTS, POWER_PELLET_POINTS, STARTING_LIVES, TICKS_PER_SECOND,
};
pub use grid::{GridPos, Maze, MazeError, Tile};
pub use level::{Level, LevelSet};
pub use policy::{GreedyPolicy, Policy, RandomPolicy};
pub use rng::Rng;
