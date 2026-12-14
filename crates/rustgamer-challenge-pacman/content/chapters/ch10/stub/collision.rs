//! Çarpışmalar, canlar ve menzil geçişi.
//!
//! Pacman bir hayaletin üstüne geldiğinde ne olacağına burada karar verilir:
//! korku modundaki hayalet yenilir, diğer durumlarda Pacman bir can kaybeder.
//!
//! GÖREV: `resolve_collisions` ve `check_level_complete` fonksiyonlarının
//! gövdelerini uygula.

use crate::entities::GhostMode;
use crate::scoring::{add_score, GHOST_POINTS};
use crate::world::{Event, Phase, World};

/// Çarpışmaları çözer.
///
/// Korku modundaki hayalet yenir (200 puan). Evine dönmeye çalışan hayalet
/// dokunmaz. Diğer durumlarda Pacman bir can kaybeder; canlar biterse oyun
/// biter, kalmışsa konumlar başlangıca döner.
pub fn resolve_collisions(world: &mut World, events: &mut Vec<Event>) {
    todo!("Bölüm 10: resolve_collisions gövdesini uygula")
}

/// Menzilde toplanacak bir şey kalmadıysa sonraki menzile geçilir.
///
/// Son menzil de bittiyse oyun kazanılmış olur.
pub fn check_level_complete(world: &mut World, events: &mut Vec<Event>) {
    todo!("Bölüm 10: check_level_complete gövdesini uygula")
}
