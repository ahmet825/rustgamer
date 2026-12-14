//! Korku modu: güçlendirici yem yendiğinde hayaletler korkar.
//!
//! Korku modundaki hayaletler rastgele kaçar ve Pacman onları yiyebilir.
//! Korku süresi menzil bilgisindeki `fright_seconds` değerinden hesaplanır.
//!
//! GÖREV: `frighten_ghosts` fonksiyonunun gövdesini uygula.

use crate::entities::GhostMode;
use crate::world::{World, TICKS_PER_SECOND};

/// Hayaletleri korku moduna alır.
///
/// Korku süresi `fright_seconds * TICKS_PER_SECOND` tik olarak hesaplanır.
/// Evine dönmeye çalışan (`Eaten`) hayaletler korkmaz.
pub fn frighten_ghosts(world: &mut World) {
    todo!("Bölüm 6: frighten_ghosts gövdesini uygula")
}
