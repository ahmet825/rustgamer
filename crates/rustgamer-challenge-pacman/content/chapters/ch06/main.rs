//! Bölüm 6 demosu — korku modu.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{frighten_ghosts, World};

fn main() {
    println!("=== RustGamer: Bölüm 6 — Korku Modu ===");
    println!();

    let mut world = World::new(0, 42);

    println!("Başlangıç:");
    for ghost in &world.ghosts {
        println!("  {:?}  mod = {:?}", ghost.personality, ghost.mode);
    }

    frighten_ghosts(&mut world);

    println!();
    println!("Güçlendirici yem yendikten sonra:");
    for ghost in &world.ghosts {
        println!("  {:?}  mod = {:?}", ghost.personality, ghost.mode);
    }
    println!("Kalan korku süresi: {} tik", world.frightened_ticks);
}
