//! Bölüm 3 demosu — varlıklar ve dünya durumu.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{GhostMode, GhostPersonality, GridPos, Pacman, World};

fn main() {
    println!("=== RustGamer: Bölüm 3 — Varlıklar ===");
    println!();

    println!("Hayalet kişilikleri:");
    for personality in GhostPersonality::ALL {
        println!(
            "  {:<7} ({}) hız: {:.2} dağılma hedefi: {}",
            personality.name(),
            personality.char(),
            personality.speed(),
            personality.scatter_target(28, 31)
        );
    }
    println!();

    let pacman = Pacman::new(GridPos::new(13, 23));
    println!("Pacman: {:?} yön: {:?}", pacman.pos, pacman.direction);
    println!();

    let mut world = World::new(0, 42);
    println!("menzil: {}", world.level().name);
    println!("puan: {}  can: {}  faz: {:?}", world.score, world.lives, world.phase);
    println!("Pacman: {}", world.pacman.pos);
    for ghost in &world.ghosts {
        println!(
            "  {} ({}) konum: {} ev: {} mod: {:?}",
            ghost.personality.name(),
            ghost.personality.char(),
            ghost.pos,
            ghost.home,
            ghost.mode
        );
    }
    println!();
    println!("korku modunda mı? {}", GhostMode::Frightened.is_frightened());
}
