//! Bölüm 7 demosu — yem toplama ve puanlama.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{add_score, eat_at, Event, GridPos, Tile, World};

fn main() {
    println!("=== RustGamer: Bölüm 7 — Puanlama ===");
    println!();

    let mut world = World::new(0, 1);
    let mut events: Vec<Event> = Vec::new();

    let yem = GridPos::new(1, 1);
    world.maze.set_tile(yem, Tile::Pellet);
    println!("{} konumuna yem koyduk.", yem);

    eat_at(&mut world, yem, &mut events);
    println!("Yem yendikten sonra puan: {}", world.score);

    let guc = GridPos::new(2, 1);
    world.maze.set_tile(guc, Tile::PowerPellet);
    eat_at(&mut world, guc, &mut events);
    println!("Güçlendirici yendikten sonra puan: {}", world.score);

    add_score(&mut world, 500, &mut events);
    println!("500 puan daha eklendi -> toplam: {}", world.score);
    println!("Kalan can: {}", world.lives);

    println!();
    println!("Olaylar:");
    for event in &events {
        println!("  {event:?}");
    }
}
