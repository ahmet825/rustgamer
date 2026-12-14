//! Bölüm 3 demosu — metinden labirent okuma.
//!
//! Çalıştırmak için: `cargo run --release`

use pacman_challenge::Maze;

fn main() {
    println!("=== RustGamer: Bölüm 3 — Labirent Okuma ===");
    println!();

    let satirlar: Vec<String> = ["#####", "#@KPMT", "#.o.#", "#####"]
        .iter()
        .map(|s| s.to_string())
        .collect();

    let (maze, pacman, hayaletler) = Maze::parse_with_starts(&satirlar)
        .expect("menzil geçerli olmalı");

    println!("Boyut: {} sütun x {} satır", maze.width(), maze.height());
    println!("Toplam hücre: {}", maze.len());
    println!("Pacman başlangıcı: {pacman}");
    for (karakter, konum) in &hayaletler {
        println!("Hayalet {karakter}: {konum}");
    }

    println!();
    println!("Karakter sözlüğü:");
    println!("  # duvar   . yem   o güçlendirici   = tünel");
    println!("  - hayalet kapısı   @ pacman   K P M T hayaletler");
}
