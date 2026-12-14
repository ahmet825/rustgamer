//! Bölüm 4 demosu — labirenti sorgulamak ve gezmek.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{Direction, GridPos, Maze, Tile};

fn main() {
    println!("=== RustGamer: Bölüm 4 — Labirent Gezinme ===");
    println!();

    let satirlar: Vec<String> = [
        "=======",
        "=@KPMT=",
        "=.o.#.=",
        "=======",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let (maze, pacman, _) = Maze::parse_with_starts(&satirlar).expect("menzil geçerli olmalı");

    println!("Harita:");
    for y in 0..maze.height() as i32 {
        let satir: String = (0..maze.width() as i32)
            .map(|x| match maze.tile_at(GridPos::new(x, y)) {
                Some(Tile::Wall) => '#',
                Some(Tile::Empty) => ' ',
                Some(Tile::Pellet) => '.',
                Some(Tile::PowerPellet) => 'o',
                Some(Tile::Tunnel) => '=',
                Some(Tile::GhostDoor) => '-',
                None => ' ',
            })
            .collect();
        println!("{satir}");
    }

    println!();
    println!("Pacman {pacman} konumundan:");
    for direction in Direction::ALL {
        println!(
            "  {:?} -> yürünebilir mi = {}",
            direction,
            maze.can_move(pacman, direction)
        );
    }

    println!();
    println!(
        "Kalan yem: {}, güçlendirici: {}, toplam: {}",
        maze.pellets_remaining(),
        maze.power_pellets_remaining(),
        maze.collectibles_remaining()
    );

    println!();
    println!("Tünelden sarma:");
    let sol = GridPos::new(0, 1);
    println!("  {} sola -> {}", sol, maze.wrap(sol, Direction::Left));
}
