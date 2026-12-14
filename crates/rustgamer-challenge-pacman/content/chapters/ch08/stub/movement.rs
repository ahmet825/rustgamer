//! Pacman'ın ızgarada ilerlemesi.
//!
//! Hareket, ızgaradaki tek adımlık ilerlemeyi yönetir: yön değiştirme,
//! duvara çarpma ve tünelden sarma burada ele alınır. Yeme işi
//! `scoring::eat_at` fonksiyonuna bırakılır.
//!
//! GÖREV: `move_pacman` fonksiyonunun gövdesini uygula.

use crate::direction::Direction;
use crate::scoring::eat_at;
use crate::world::{Event, World};

/// Pacman'ı verilen girdiye göre ilerletir.
///
/// İstenen yön mevcut yönün tersiyse anında dönüş yapılır; değilse yol varsa
/// yön değiştirilir. İlerleme hızı `world.level().pacman_speed` değeridir ve
/// bir hücrelik adım için `progress` birikimine yansır.
pub fn move_pacman(world: &mut World, input: Direction, events: &mut Vec<Event>) {
    todo!("Bölüm 8: move_pacman gövdesini uygula")
}
