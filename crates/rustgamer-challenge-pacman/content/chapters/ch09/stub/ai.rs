//! Hayaletlerin hedef seçimi ve hareketi.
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
//! GÖREV: `ghost_target`, `choose_ghost_direction` ve `move_ghosts`
//! fonksiyonlarının gövdelerini uygula.

use crate::direction::Direction;
use crate::entities::{GhostMode, GhostPersonality};
use crate::grid::{GridPos, Tile};
use crate::maze::Maze;
use crate::world::World;

/// Clyde'nin kaçmaya başladığı mesafe (hücre).
pub const CLYDE_FLEE_DISTANCE: i32 = 8;

/// Pinky'nin Pacman'ın önünden nişan aldığı hücre sayısı.
pub const PINKY_LOOKAHEAD: i32 = 4;

/// Hayaletin hedeflediği hücre.
pub fn ghost_target(world: &World, index: usize) -> GridPos {
    todo!("Bölüm 9: ghost_target gövdesini uygula")
}

/// Hayaletin bir sonraki yönünü seçer.
///
/// Korku modunda rastgele bir yön seçilir; diğer modlarda hedefe en yakın
/// yön seçilir. Eşit mesafede birden fazla yol varsa `Direction::ALL` sırası
/// kullanılır (klasik Pacman davranışı).
pub fn choose_ghost_direction(world: &World, index: usize) -> Option<Direction> {
    todo!("Bölüm 9: choose_ghost_direction gövdesini uygula")
}

/// Tüm hayaletleri birer hücre ilerletir.
pub fn move_ghosts(world: &mut World) {
    todo!("Bölüm 9: move_ghosts gövdesini uygula")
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
