//! Korku modu: güçlendirici yem yendiğinde hayaletler korkar.
//!
//! Korku modundaki hayaletler rastgele kaçar ve Pacman onları yiyebilir.
//! Korku süresi menzil bilgisindeki `fright_seconds` değerinden hesaplanır.

use crate::entities::GhostMode;
use crate::world::{World, TICKS_PER_SECOND};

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
