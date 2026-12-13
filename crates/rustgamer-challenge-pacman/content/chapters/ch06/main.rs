//! Bölüm 6 demosu — oyun döngüsü.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{Direction, Event, Game, GreedyPolicy, Policy};

fn main() {
    println!("=== RustGamer: Bölüm 6 — Oyun Döngüsü ===");
    println!();

    let mut game = Game::new(2024);
    let mut policy = GreedyPolicy::new();

    println!(
        "menzil: {} / {}  yem: {}  can: {}",
        game.level_index() + 1,
        game.level_count(),
        game.pellets_remaining(),
        game.lives()
    );
    println!();

    for step in 1..=40 {
        let direction = policy.choose(game.world());
        let events = game.step(direction);

        for event in &events {
            println!("{:>3}. {event:?}", step);
        }

        if game.phase() != pacman_challenge::Phase::Playing {
            break;
        }
    }

    println!();
    println!(
        "puan: {}  can: {}  tik: {}  faz: {:?}  menzil: {}",
        game.score(),
        game.lives(),
        game.tick(),
        game.phase(),
        game.level_index() + 1
    );
}
