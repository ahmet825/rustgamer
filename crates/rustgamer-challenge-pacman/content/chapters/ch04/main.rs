//! Bölüm 4 demosu — Pacman'ın yürüyüşü ve puanlaması.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{move_pacman, Direction, Event, GridPos, World};

fn main() {
    println!("=== RustGamer: Bölüm 4 — Hareket ve Puanlama ===");
    println!();

    let mut world = World::new(0, 42);
    let mut events: Vec<Event> = Vec::new();

    println!("başlangıç: {}  puan: {}", world.pacman.pos, world.score);
    println!();

    for _ in 0..8 {
        events.clear();
        move_pacman(&mut world, Direction::Left, &mut events);

        for event in &events {
            println!("  olay: {event:?}");
        }
        println!(
            "  konum: {}  yön: {:?}  puan: {}  kalan yem: {}",
            world.pacman.pos,
            world.pacman.direction,
            world.score,
            world.maze.collectibles_remaining()
        );
    }

    println!();
    println!("güçlendirici yiyelim:");
    let pos = GridPos::new(1, 3);
    world.pacman.pos = pos;
    events.clear();
    pacman_challenge::eat_at(&mut world, pos, &mut events);
    for event in &events {
        println!("  olay: {event:?}");
    }
    println!(
        "  puan: {}  korku tik sayısı: {}",
        world.score, world.frightened_ticks
    );
}
