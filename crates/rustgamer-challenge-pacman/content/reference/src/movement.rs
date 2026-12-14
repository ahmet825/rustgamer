//! Pacman'ın ızgarada ilerlemesi.
//!
//! Hareket, ızgaradaki tek adımlık ilerlemeyi yönetir: yön değiştirme,
//! duvara çarpma ve tünelden sarma burada ele alınır. Yeme işi
//! [`crate::scoring::eat_at`] fonksiyonuna bırakılır.

use crate::direction::Direction;
use crate::scoring::eat_at;
use crate::world::{Event, World};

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
