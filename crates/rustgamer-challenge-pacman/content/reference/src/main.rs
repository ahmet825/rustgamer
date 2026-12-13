//! Terminal demosu: labirenti çizer ve greedy bir oyuncuyla birkaç adım oynar.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{Direction, Event, Game, GreedyPolicy, Policy, Tile, World};

/// Bir karo için ekranda gösterilecek karakter.
fn tile_char(tile: Tile) -> char {
    match tile {
        Tile::Wall => '#',
        Tile::Empty => ' ',
        Tile::Pellet => '.',
        Tile::PowerPellet => 'o',
        Tile::Tunnel => '=',
        Tile::GhostDoor => '-',
    }
}

/// Labirenti ve varlıkları terminale çizer.
fn render(world: &World) {
    let width = world.maze.width();
    let height = world.maze.height();
    let mut buffer: Vec<Vec<char>> = Vec::with_capacity(height);

    for y in 0..height {
        let row: Vec<char> = (0..width)
            .map(|x| {
                world
                    .maze
                    .tile_at(pacman_challenge::GridPos::new(x as i32, y as i32))
                    .map(tile_char)
                    .unwrap_or(' ')
            })
            .collect();
        buffer.push(row);
    }

    let pacman = world.pacman.pos;
    if pacman.x >= 0 && pacman.y >= 0 {
        let (x, y) = (pacman.x as usize, pacman.y as usize);
        if y < buffer.len() && x < buffer[y].len() {
            buffer[y][x] = '@';
        }
    }

    for ghost in &world.ghosts {
        let (x, y) = (ghost.pos.x as usize, ghost.pos.y as usize);
        if y < buffer.len() && x < buffer[y].len() {
            buffer[y][x] = ghost.personality.char();
        }
    }

    for row in buffer {
        println!("{}", row.into_iter().collect::<String>());
    }
}

/// Olayları okunur bir satıra çevirir.
fn describe(event: &Event) -> String {
    match event {
        Event::PacmanMoved { from, to } => format!("Pacman {from} -> {to}"),
        Event::PelletEaten { pos, points } => format!("yem yendi @{pos} (+{points})"),
        Event::PowerPelletEaten { pos, points } => {
            format!("güçlendirici yendi @{pos} (+{points})")
        }
        Event::GhostEaten { ghost, points } => format!("hayalet #{ghost} yenildi (+{points})"),
        Event::PacmanDied { remaining_lives } => format!("Pacman öldü (kalan can: {remaining_lives})"),
        Event::LevelComplete { level_index } => format!("menzil {level_index} tamamlandı"),
        Event::LevelStarted { level_index } => format!("menzil {level_index} başladı"),
        Event::ExtraLife { lives } => format!("ekstra hayat! (can: {lives})"),
        Event::Victory => "kazanıldı!".to_string(),
        Event::GameOver => "oyun bitti!".to_string(),
    }
}

fn main() {
    let mut game = Game::new(2024);
    let mut policy = GreedyPolicy::new();

    println!("=== RustGamer: Klasik Pacman ===");
    println!(
        "menzil: {} / {}  yem: {}  can: {}",
        game.level_index() + 1,
        game.level_count(),
        game.pellets_remaining(),
        game.lives()
    );
    render(game.world());
    println!();

    for step in 1..=60 {
        let direction = policy.choose(game.world());
        let events = game.step(direction);

        for event in &events {
            println!("{:>3}. {}", step, describe(event));
        }

        if game.phase() != pacman_challenge::Phase::Playing {
            break;
        }
    }

    println!();
    println!("--- son durum ---");
    render(game.world());
    println!();
    println!(
        "puan: {}  can: {}  tik: {}  faz: {:?}",
        game.score(),
        game.lives(),
        game.tick(),
        game.phase()
    );

    // Tüm labirent yemlerini temizleyip zaferi gösterelim.
    let mut demo = Game::new(7);
    let positions: Vec<pacman_challenge::GridPos> =
        demo.world().maze.iter_positions().collect();
    for pos in positions {
        demo.world_mut().maze.set_tile(pos, Tile::Empty);
    }
    let events = demo.step(Direction::None);
    println!();
    println!("labirent boşaltıldıktan sonraki olaylar:");
    for event in &events {
        println!("  {}", describe(event));
    }
}
