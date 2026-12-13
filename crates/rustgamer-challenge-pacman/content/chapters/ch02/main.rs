//! Bölüm 2 demosu — labirenti çözümlemek.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{Direction, GridPos, LevelSet, Tile};

fn main() {
    println!("=== RustGamer: Bölüm 2 — Labirent ===");
    println!();

    let levels = LevelSet::builtin();
    let level = &levels.levels()[0];
    let maze = level.to_maze().expect("menzil çözümlenemedi");

    println!("menzil: {}", level.name);
    println!(
        "boyut: {} x {}  hücre: {}",
        maze.width(),
        maze.height(),
        maze.len()
    );
    println!(
        "yem: {}  güçlendirici: {}  toplam: {}",
        maze.pellets_remaining(),
        maze.power_pellets_remaining(),
        maze.collectibles_remaining()
    );
    println!();

    println!("labirent:");
    for pos in maze.iter_positions() {
        let ch = match maze.tile_at(pos) {
            Some(Tile::Wall) => '#',
            Some(Tile::Empty) => ' ',
            Some(Tile::Pellet) => '.',
            Some(Tile::PowerPellet) => 'o',
            Some(Tile::Tunnel) => '=',
            Some(Tile::GhostDoor) => '-',
            None => '?',
        };
        print!("{ch}");
        if pos.x as usize == maze.width() - 1 {
            println!();
        }
    }
    println!();

    let start = level.pacman_start;
    println!("Pacman başlangıcı: {start}");
    for dir in Direction::ALL {
        let next = maze.wrap(start, dir);
        println!(
            "  {:?} -> {} (geçilebilir mi: {})",
            dir,
            next,
            maze.can_move(start, dir)
        );
    }

    println!();
    println!(
        "tünel sarması: sol kenar {:?} -> {:?}",
        maze.wrap(GridPos::new(0, 14), Direction::Left),
        maze.wrap(GridPos::new(maze.width() as i32 - 1, 14), Direction::Right)
    );
}
