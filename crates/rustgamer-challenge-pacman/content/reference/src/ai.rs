//! Hayaletlerin hareketi, hedef seçimi ve korku modu.
//!
//! Klasik Pacman davranışı:
//!
//! * **Scatter**: hayalet kendi köşesine dağılır.
//! * **Chase**: Blinky doğrudan Pacman'ı hedefler, Pinky 4 hücre önden
//!   nişan alır, Inky Blinky ile birlikte köşeden köşeye hesap yapar, Clyde
//!   8 hücreden yakınsa köşesine kaçar.
//! * **Frightened**: hayalet rastgele kaçar.
//! * **Eaten**: yenilen hayalet evine döner.

use crate::direction::Direction;
use crate::entities::{GhostMode, GhostPersonality};
use crate::grid::{GridPos, Maze, Tile};
use crate::world::{World, TICKS_PER_SECOND};

/// Clyde'nin kaçmaya başladığı mesafe (hücre).
pub const CLYDE_FLEE_DISTANCE: i32 = 8;

/// Pinky'nin Pacman'ın önünden nişan aldığı hücre sayısı.
pub const PINKY_LOOKAHEAD: i32 = 4;

/// Hayaletleri korku moduna alır.
///
/// Korku süresi `fright_seconds * TICKS_PER_SECOND` tik olarak hesaplanır.
/// Evine dönmeye çalışan (`Eaten`) hayaletler korkmaz.
pub fn frighten_ghosts(world: &mut World) {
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

/// Hayaletin hedeflediği hücre.
pub fn ghost_target(world: &World, index: usize) -> GridPos {
    let ghost = &world.ghosts[index];
    let width = world.maze.width() as i32;
    let height = world.maze.height() as i32;

    match ghost.mode {
        GhostMode::Scatter => ghost.personality.scatter_target(width, height),
        GhostMode::Chase => match ghost.personality {
            GhostPersonality::Clyde => {
                // Pacman'a 8 hücreden yakınsa köşeye kaçar.
                if world.pacman.pos.manhattan(ghost.pos) > CLYDE_FLEE_DISTANCE {
                    world.pacman.pos
                } else {
                    ghost.personality.scatter_target(width, height)
                }
            }
            GhostPersonality::Pinky => {
                // Pacman'ın baktığı yönün 4 hücre önü.
                let direction = world.pacman.direction;
                if direction.is_moving() {
                    GridPos::new(
                        world.pacman.pos.x + PINKY_LOOKAHEAD * direction.dx(),
                        world.pacman.pos.y + PINKY_LOOKAHEAD * direction.dy(),
                    )
                } else {
                    world.pacman.pos
                }
            }
            _ => {
                let blinky_pos = world
                    .ghosts
                    .iter()
                    .find(|g| g.personality == GhostPersonality::Blinky)
                    .map(|g| g.pos)
                    .unwrap_or(ghost.pos);
                ghost.personality.chase_target(world.pacman.pos, blinky_pos)
            }
        },
        GhostMode::Eaten => ghost.home,
        GhostMode::Frightened => ghost.pos,
    }
}

/// Hayaletin bir sonraki yönünü seçer.
///
/// Korku modunda rastgele bir yön seçilir; diğer modlarda hedefe en yakın
/// yön seçilir. Eşit mesafede birden fazla yol varsa `Direction::ALL` sırası
/// kullanılır (klasik Pacman davranışı).
pub fn choose_ghost_direction(world: &World, index: usize) -> Option<Direction> {
    let ghost = &world.ghosts[index];
    let allow_reverse = ghost.mode.is_frightened();

    let candidates: Vec<Direction> = Direction::ALL
        .iter()
        .copied()
        .filter(|dir| {
            (allow_reverse || !ghost.direction.is_opposite(*dir))
                && ghost_can_move(&world.maze, ghost.pos, *dir)
        })
        .collect();

    if candidates.is_empty() {
        // Dönüş yolu yoksa ters yöne dön; o da kapalıysa dur.
        let opposite = ghost.direction.opposite();
        return if ghost_can_move(&world.maze, ghost.pos, opposite) {
            Some(opposite)
        } else {
            None
        };
    }

    if ghost.mode.is_frightened() {
        let pick = world.rng.gen_range(candidates.len());
        return Some(candidates[pick]);
    }

    let target = ghost_target(world, index);
    let mut best = candidates[0];
    let mut best_distance = i32::MAX;
    for direction in candidates {
        let next = world.maze.wrap(ghost.pos, direction);
        let distance = next.manhattan(target);
        if distance < best_distance {
            best_distance = distance;
            best = direction;
        }
    }
    Some(best)
}

/// Tüm hayaletleri birer hücre ilerletir.
pub fn move_ghosts(world: &mut World) {
    for index in 0..world.ghosts.len() {
        let ghost = world.ghosts[index];
        let speed = ghost.personality.speed();

        let mut progress = ghost.progress + speed;
        if progress < 1.0 {
            world.ghosts[index].progress = progress;
            continue;
        }
        progress -= 1.0;

        let Some(direction) = choose_ghost_direction(world, index) else {
            world.ghosts[index].progress = progress;
            continue;
        };

        let next = world.maze.wrap(ghost.pos, direction);
        world.ghosts[index].progress = progress;
        world.ghosts[index].pos = next;
        world.ghosts[index].direction = direction;

        // Evine dönen hayalet tekrar normal moda geçer.
        if world.ghosts[index].mode == GhostMode::Eaten && next == world.ghosts[index].home {
            world.ghosts[index].mode = GhostMode::Scatter;
        }
    }
}

/// Hayalet bu yöne girebilir mi?
///
/// Hayaletler Pacman'ın giremediği hayalet kapısından geçebilir.
fn ghost_can_move(maze: &Maze, pos: GridPos, dir: Direction) -> bool {
    if !dir.is_moving() {
        return false;
    }
    if maze.can_move(pos, dir) {
        return true;
    }
    matches!(maze.tile_at(pos.stepped(dir)), Some(Tile::GhostDoor))
}
