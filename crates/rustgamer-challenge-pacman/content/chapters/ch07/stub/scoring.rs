//! Yem toplama ve puanlama.
//!
//! Pacman bir hücreye girdiğinde oradaki yemi yer, puan kazanır ve gerekirse
//! ekstra hayat elde eder. Güçlendirici yem yendiğinde hayaletler korku
//! moduna alınır.
//!
//! GÖREV: `eat_at` ve `add_score` fonksiyonlarının gövdelerini uygula.

use crate::fright::frighten_ghosts;
use crate::grid::{GridPos, Tile};
use crate::world::{Event, World, EXTRA_LIFE_THRESHOLD};

/// Normal bir yemin puanı.
pub const PELLET_POINTS: u32 = 10;

/// Güçlendirici yemin puanı.
pub const POWER_PELLET_POINTS: u32 = 50;

/// Yenilen hayaletin puanı.
pub const GHOST_POINTS: u32 = 200;

/// Konumdaki yemi yer ve puanı ekler.
pub fn eat_at(world: &mut World, pos: GridPos, events: &mut Vec<Event>) {
    todo!("Bölüm 7: eat_at gövdesini uygula")
}

/// Puan ekler, gerekirse ekstra hayat verir.
pub fn add_score(world: &mut World, points: u32, events: &mut Vec<Event>) {
    todo!("Bölüm 7: add_score gövdesini uygula")
}
