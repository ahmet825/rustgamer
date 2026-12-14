//! Bölüm 8 demosu — Pacman'ın ızgarada yürüyüşü.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{move_pacman, Direction, Event, World};

fn main() {
    println!("=== RustGamer: Bölüm 8 — Hareket ===");
    println!();

    let mut world = World::new(0, 7);
    println!(
        "Başlangıç: konum = {}, yön = {:?}",
        world.pacman.pos, world.pacman.direction
    );

    let mut events: Vec<Event> = Vec::new();
    for _ in 0..8 {
        move_pacman(&mut world, Direction::Left, &mut events);
    }

    println!();
    println!(
        "8 adım sonra: konum = {}, yön = {:?}, puan = {}",
        world.pacman.pos, world.pacman.direction, world.score
    );

    println!();
    println!("Olaylar:");
    for event in &events {
        println!("  {event:?}");
    }
}
