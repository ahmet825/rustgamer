//! Pacman'ın ızgarada ilerlemesi, yem toplama ve puanlama.

use crate::direction::Direction;
use crate::entities::GhostMode;
use crate::grid::{GridPos, Tile};
use crate::world::{Event, World, EXTRA_LIFE_THRESHOLD, TICKS_PER_SECOND};

/// Normal bir yemin puanı.
pub const PELLET_POINTS: u32 = 10;

/// Güçlendirici yemin puanı.
pub const POWER_PELLET_POINTS: u32 = 50;

/// Yenilen hayaletin puanı.
pub const GHOST_POINTS: u32 = 200;

/// Pacman'ı verilen girdiye göre ilerletir.
///
/// İstenen yön mevcut yönün tersiyse anında dönüş yapılır; değilse yol varsa
/// yön değiştirilir. İlerleme hızı `world.level().pacman_speed` değeridir ve
/// bir hücrelik adım için `progress` birikimine yansır.
pub fn move_pacman(world: &mut World, input: Direction, events: &mut Vec<Event>) {
    if input.is_moving() {
        world.pacman.desired = input;
    }

    // İstenen yön ters yönse anında dönüş; değilse yol varsa dön.
    if world.pacman.desired.is_moving() {
        if world.pacman.direction.is_opposite(world.pacman.desired) {
            world.pacman.direction = world.pacman.desired;
        } else if world.maze.can_move(world.pacman.pos, world.pacman.desired) {
            world.pacman.direction = world.pacman.desired;
        }
    }

    let speed = world.level().pacman_speed;
    world.pacman.progress += speed;
    if world.pacman.progress < 1.0 {
        return;
    }
    world.pacman.progress -= 1.0;

    // Duvara çarpınca dur.
    if !world.maze.can_move(world.pacman.pos, world.pacman.direction) {
        return;
    }

    let from = world.pacman.pos;
    let to = world.maze.wrap(from, world.pacman.direction);
    world.pacman.pos = to;
    events.push(Event::PacmanMoved { from, to });
    eat_at(world, to, events);
}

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

/// Güçlendirici yem yendiğinde hayaletleri korku moduna alır.
///
/// Korku süresi `fright_seconds * TICKS_PER_SECOND` tik olarak hesaplanır.
/// Evine dönmeye çalışan (`Eaten`) hayaletler korkmaz.
fn frighten_ghosts(world: &mut World) {
    let duration = world.level().fright_seconds * TICKS_PER_SECOND;
    world.frightened_ticks = duration;
    for ghost in &mut world.ghosts {
        if ghost.mode != GhostMode::Eaten {
            ghost.mode = GhostMode::Frightened;
            // Korkan hayaletler yön değiştirir.
            ghost.direction = ghost.direction.opposite();
        }
    }
}
