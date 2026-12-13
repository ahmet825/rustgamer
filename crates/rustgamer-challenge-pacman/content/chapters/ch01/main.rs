//! Bölüm 1 demosu — yön bilgisi.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::Direction;

fn main() {
    println!("=== RustGamer: Bölüm 1 — Yönler ===");
    println!();

    println!("Tüm yönler (Direction::ALL):");
    for direction in Direction::ALL {
        println!(
            "  {:?}: dx = {}, dy = {}, hareket ediyor mu = {}",
            direction,
            direction.dx(),
            direction.dy(),
            direction.is_moving()
        );
    }

    println!();
    println!("Ters yönler:");
    for direction in Direction::ALL {
        println!(
            "  {:?} <-> {:?}  (ters mi: {})",
            direction,
            direction.opposite(),
            direction.is_opposite(direction.opposite())
        );
    }

    println!();
    println!(
        "None yönü hareket ediyor mu? {}",
        Direction::None.is_moving()
    );
}
