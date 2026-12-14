//! Çarpışmalar, canlar ve menzil geçişi.
//!
//! Pacman bir hayaletin üstüne geldiğinde ne olacağına burada karar verilir:
//! korku modundaki hayalet yenilir, diğer durumlarda Pacman bir can kaybeder.

use crate::entities::GhostMode;
use crate::scoring::{add_score, GHOST_POINTS};
use crate::world::{Event, Phase, World};

/// Çarpışmaları çözer.
///
/// Korku modundaki hayalet yenir (200 puan). Evine dönmeye çalışan hayalet
/// dokunmaz. Diğer durumlarda Pacman bir can kaybeder; canlar biterse oyun
/// biter, kalmışsa konumlar başlangıca döner.
pub fn resolve_collisions(world: &mut World, events: &mut Vec<Event>) {
    let pacman_pos = world.pacman.pos;
    for index in 0..world.ghosts.len() {
        if world.ghosts[index].pos != pacman_pos {
            continue;
        }
        match world.ghosts[index].mode {
            GhostMode::Frightened => {
                world.ghosts[index].mode = GhostMode::Eaten;
                add_score(world, GHOST_POINTS, events);
                events.push(Event::GhostEaten {
                    ghost: index,
                    points: GHOST_POINTS,
                });
            }
            GhostMode::Eaten => {}
            _ => {
                world.lives = world.lives.saturating_sub(1);
                events.push(Event::PacmanDied {
                    remaining_lives: world.lives,
                });
                if world.lives == 0 {
                    world.phase = Phase::GameOver;
                    events.push(Event::GameOver);
                } else {
                    world.reset_positions();
                }
                return;
            }
        }
    }
}

/// Menzilde toplanacak bir şey kalmadıysa sonraki menzile geçilir.
///
/// Son menzil de bittiyse oyun kazanılmış olur.
pub fn check_level_complete(world: &mut World, events: &mut Vec<Event>) {
    if world.maze.collectibles_remaining() > 0 {
        return;
    }

    events.push(Event::LevelComplete {
        level_index: world.level_index,
    });

    if world.level_index + 1 < world.level_count() {
        world.level_index += 1;
        world.load_level();
        events.push(Event::LevelStarted {
            level_index: world.level_index,
        });
    } else {
        world.phase = Phase::Victory;
        events.push(Event::Victory);
    }
}
