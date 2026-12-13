//! Pacman'ın ızgarada ilerlemesi, yem toplama ve puanlama.
//!
//! GÖREV: `move_pacman`, `eat_at` ve `add_score` fonksiyonlarının gövdelerini
//! uygula.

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
    todo!("Bölüm 4: move_pacman gövdesini uygula")
}

/// Konumdaki yemi yer ve puanı ekler.
pub fn eat_at(world: &mut World, pos: GridPos, events: &mut Vec<Event>) {
    todo!("Bölüm 4: eat_at gövdesini uygula")
}

/// Puan ekler, gerekirse ekstra hayat verir.
pub fn add_score(world: &mut World, points: u32, events: &mut Vec<Event>) {
    todo!("Bölüm 4: add_score gövdesini uygula")
}

/// Güçlendirici yem yendiğinde hayaletleri korku moduna alır.
///
/// Korku süresi `fright_seconds * TICKS_PER_SECOND` tik olarak hesaplanır.
/// Evine dönmeye çalışan (`Eaten`) hayaletler korkmaz.
///
/// Bu yardımcı hazır verilmiştir; Bölüm 5'te `ai::frighten_ghosts` aynı işi
/// yapar.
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
