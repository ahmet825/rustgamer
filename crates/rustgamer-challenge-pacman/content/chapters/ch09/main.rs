//! Bölüm 9 demosu — hayaletlerin hedefi ve hareketi.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{choose_ghost_direction, ghost_target, move_ghosts, Direction, World};

fn main() {
    println!("=== RustGamer: Bölüm 9 — Hayalet Zekâsı ===");
    println!();

    let mut world = World::new(0, 7);
    world.pacman.pos = pacman_challenge::GridPos::new(13, 23);

    println!("Dağılma hedefleri:");
    for index in 0..world.ghosts.len() {
        println!(
            "  {:?} -> {}",
            world.ghosts[index].personality,
            ghost_target(&world, index)
        );
    }

    println!();
    println!("Seçilen yönler:");
    for index in 0..world.ghosts.len() {
        let yon = choose_ghost_direction(&world, index);
        println!("  {:?} -> {:?}", world.ghosts[index].personality, yon);
    }

    println!();
    let oncekiler: Vec<_> = world.ghosts.iter().map(|g| g.pos).collect();
    move_ghosts(&mut world);
    println!("Hayaletler birer hücre ilerledi:");
    for (index, ghost) in world.ghosts.iter().enumerate() {
        println!("  {:?}: {} -> {}", ghost.personality, oncekiler[index], ghost.pos);
    }

    let _ = Direction::None;
}
