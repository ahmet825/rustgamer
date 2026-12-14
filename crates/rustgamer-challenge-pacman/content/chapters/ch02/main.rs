//! Bölüm 2 demosu — koordinatlar ve karo tipleri.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{Direction, GridPos, Tile};

fn main() {
    println!("=== RustGamer: Bölüm 2 — Izgara ===");
    println!();

    let baslangic = GridPos::new(13, 23);
    println!("Başlangıç konumu: {baslangic}");
    println!("Bir adım sonrası:");
    for direction in Direction::ALL {
        println!("  {:?} -> {}", direction, baslangic.stepped(direction));
    }

    println!();
    println!(
        "Manhattan uzaklık ({} -> {}): {}",
        baslangic,
        GridPos::new(1, 1),
        baslangic.manhattan(GridPos::new(1, 1))
    );

    println!();
    println!("Karo tipleri:");
    let karolar = [
        Tile::Wall,
        Tile::Empty,
        Tile::Pellet,
        Tile::PowerPellet,
        Tile::Tunnel,
        Tile::GhostDoor,
    ];
    for tile in karolar {
        println!(
            "  {:?}: yem mi = {}, yürünebilir mi = {}",
            tile,
            tile.is_pellet(),
            tile.is_walkable()
        );
    }
}
