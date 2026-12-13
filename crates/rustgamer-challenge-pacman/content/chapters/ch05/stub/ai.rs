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
//!
//! GÖREV: Aşağıdaki fonksiyonların gövdelerini uygula.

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
    todo!("Bölüm 5: frighten_ghosts gövdesini uygula")
}

/// Hayaletin hedeflediği hücre.
pub fn ghost_target(world: &World, index: usize) -> GridPos {
    todo!("Bölüm 5: ghost_target gövdesini uygula")
}

/// Hayaletin bir sonraki yönünü seçer.
///
/// Korku modunda rastgele bir yön seçilir; diğer modlarda hedefe en yakın
/// yön seçilir. Eşit mesafede birden fazla yol varsa `Direction::ALL` sırası
/// kullanılır (klasik Pacman davranışı).
pub fn choose_ghost_direction(world: &World, index: usize) -> Option<Direction> {
    todo!("Bölüm 5: choose_ghost_direction gövdesini uygula")
}

/// Tüm hayaletleri birer hücre ilerletir.
pub fn move_ghosts(world: &mut World) {
    todo!("Bölüm 5: move_ghosts gövdesini uygula")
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
