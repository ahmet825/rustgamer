//! Bölüm 5 demosu — hayaletlerin hedefleri ve hareketi.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{choose_ghost_direction, ghost_target, move_ghosts, World};

fn main() {
    println!("=== RustGamer: Bölüm 5 — Hayaletler ===");
    println!();

    let mut world = World::new(0, 42);
    println!("Pacman: {}", world.pacman.pos);
    for (index, ghost) in world.ghosts.iter().enumerate() {
        println!(
            "  {} ({}) konum: {} mod: {:?} hedef: {} yön: {:?}",
            ghost.personality.name(),
            ghost.personality.char(),
            ghost.pos,
            ghost.mode,
            ghost_target(&world, index),
            choose_ghost_direction(&world, index)
        );
    }
    println!();

    for _ in 0..10 {
        move_ghosts(&mut world);
    }

    println!("on adım sonra:");
    for (index, ghost) in world.ghosts.iter().enumerate() {
        println!(
            "  {} konum: {} hedef: {} yön: {:?}",
            ghost.personality.name(),
            ghost.pos,
            ghost_target(&world, index),
            ghost.direction
        );
    }
}
