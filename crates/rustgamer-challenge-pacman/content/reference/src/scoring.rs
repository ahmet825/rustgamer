//! Yem toplama ve puanlama.
//!
//! Pacman bir hücreye girdiğinde oradaki yemi yer, puan kazanır ve gerekirse
//! ekstra hayat elde eder. Güçlendirici yem yendiğinde hayaletler korku
//! moduna alınır.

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
    match world.maze.tile_at(pos) {
        Some(Tile::Pellet) => {
            world.maze.set_tile(pos, Tile::Empty);
            add_score(world, PELLET_POINTS, events);
            events.push(Event::PelletEaten {
                pos,
                points: PELLET_POINTS,
            });
        }
        Some(Tile::PowerPellet) => {
            world.maze.set_tile(pos, Tile::Empty);
            add_score(world, POWER_PELLET_POINTS, events);
            events.push(Event::PowerPelletEaten {
                pos,
                points: POWER_PELLET_POINTS,
            });
            frighten_ghosts(world);
        }
        _ => {}
    }
}

/// Puan ekler, gerekirse ekstra hayat verir.
pub fn add_score(world: &mut World, points: u32, events: &mut Vec<Event>) {
    world.score += points;
    while world.score >= world.next_extra_life {
        world.next_extra_life += EXTRA_LIFE_THRESHOLD;
        world.lives += 1;
        events.push(Event::ExtraLife { lives: world.lives });
    }
}
