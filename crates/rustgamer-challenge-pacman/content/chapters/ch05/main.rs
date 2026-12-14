//! Bölüm 5 demosu — oyunun aktörleri.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::{Ghost, GhostPersonality, GridPos, Pacman};

fn main() {
    println!("=== RustGamer: Bölüm 5 — Varlıklar ===");
    println!();

    println!("Hayalet kişilikleri:");
    for personality in GhostPersonality::ALL {
        println!(
            "  {:<6} karakter = {:?}  hız = {}",
            personality.name(),
            personality.char(),
            personality.speed()
        );
    }

    println!();
    println!("Dağılma hedefleri (28x31 labirent):");
    for personality in GhostPersonality::ALL {
        println!(
            "  {:<6} -> {}",
            personality.name(),
            personality.scatter_target(28, 31)
        );
    }

    println!();
    let pacman = Pacman::new(GridPos::new(13, 23));
    println!(
        "Pacman: konum = {}, yön = {:?}, bekleyen = {:?}",
        pacman.pos, pacman.direction, pacman.desired
    );

    let ghost = Ghost::new(GhostPersonality::Inky, GridPos::new(15, 14));
    println!(
        "Hayalet (Inky): konum = {}, ev = {}, mod = {:?}",
        ghost.pos, ghost.home, ghost.mode
    );
}
