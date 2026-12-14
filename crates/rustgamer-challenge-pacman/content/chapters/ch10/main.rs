//! Bölüm 10 demosu — çarpışmalar, canlar ve menzil geçişi.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{check_level_complete, resolve_collisions, Event, World};

fn main() {
    println!("=== RustGamer: Bölüm 10 — Çarpışma ve Zafer ===");
    println!();

    let mut world = World::new(0, 5);
    let mut events: Vec<Event> = Vec::new();

    println!(
        "Başlangıç: can = {}, menzil = {}/{}",
        world.lives,
        world.level_index + 1,
        world.level_count()
    );

    // Pacman'ı bir hayaletin üstüne taşı: bir çarpışma çözülsün.
    world.pacman.pos = world.ghosts[0].pos;
    resolve_collisions(&mut world, &mut events);
    println!("Çarpışma sonrası can: {}", world.lives);

    // Menzildeki bütün yemleri temizle: menzil tamamlansın.
    let konumlar: Vec<_> = world.maze.iter_positions().collect();
    for pos in konumlar {
        world.maze.set_tile(pos, pacman_challenge::Tile::Empty);
    }
    check_level_complete(&mut world, &mut events);
    println!(
        "Menzil bitti -> şimdi {} . menzil, faz = {:?}",
        world.level_index + 1,
        world.phase
    );

    println!();
    println!("Olaylar:");
    for event in &events {
        println!("  {event:?}");
    }
}
