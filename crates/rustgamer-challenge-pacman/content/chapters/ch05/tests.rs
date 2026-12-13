//! Bölüm 5 — Hayaletler (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_05.rs` olarak çalıştırılır.

use pacman_challenge::{
    choose_ghost_direction, frighten_ghosts, ghost_target, move_ghosts, Direction, GhostMode,
    GridPos, World, TICKS_PER_SECOND,
};

/// Bölüm 5 testleri için yardımcı: hayaletleri belirli bir noktaya koyar.
fn hazirla(modu: GhostMode, konum: GridPos, pacman: GridPos) -> World {
    let mut world = World::new(0, 1);
    world.pacman.pos = pacman;
    world.pacman.direction = Direction::Right;
    for ghost in &mut world.ghosts {
        ghost.mode = modu;
        ghost.pos = konum;
        ghost.direction = Direction::Right;
        ghost.progress = 0.0;
    }
    world
}

#[test]
fn dagilma_hedefi_kosedir() {
    let world = hazirla(GhostMode::Scatter, GridPos::new(13, 23), GridPos::new(13, 23));
    assert_eq!(ghost_target(&world, 0), GridPos::new(26, 1));
    assert_eq!(ghost_target(&world, 1), GridPos::new(1, 1));
    assert_eq!(ghost_target(&world, 2), GridPos::new(26, 29));
    assert_eq!(ghost_target(&world, 3), GridPos::new(1, 29));
}

#[test]
fn blinky_dogrudan_pacmani_hedefler() {
    let world = hazirla(GhostMode::Chase, GridPos::new(10, 5), GridPos::new(20, 5));
    assert_eq!(ghost_target(&world, 0), GridPos::new(20, 5));
}

#[test]
fn pinky_pacmanin_dort_hucre_onunu_hedefler() {
    let mut world = hazirla(GhostMode::Chase, GridPos::new(10, 5), GridPos::new(20, 5));
    world.pacman.direction = Direction::Right;
    assert_eq!(ghost_target(&world, 1), GridPos::new(24, 5));

    world.pacman.direction = Direction::Left;
    assert_eq!(ghost_target(&world, 1), GridPos::new(16, 5));
}

#[test]
fn inky_blinky_ile_koseden_koseye_hesaplar() {
    let mut world = hazirla(GhostMode::Chase, GridPos::new(10, 5), GridPos::new(20, 5));
    world.ghosts[0].pos = GridPos::new(15, 5); // Blinky
    // Vektör: Pacman - Blinky = (5, 0); iki katı = (10, 0); hedef = (30, 5).
    assert_eq!(ghost_target(&world, 2), GridPos::new(30, 5));
}

#[test]
fn clyde_yakin_ken_kacir_uzakken_pacmani_hedefler() {
    let mut world = hazirla(GhostMode::Chase, GridPos::new(10, 5), GridPos::new(20, 5));
    // Uzakta: Pacman'ı hedefler.
    assert_eq!(ghost_target(&world, 3), GridPos::new(20, 5));

    // Yakında (8 hücreden kısa mesafe): köşesine kaçar.
    world.ghosts[3].pos = GridPos::new(18, 5);
    assert_eq!(ghost_target(&world, 3), GridPos::new(1, 29));
}

#[test]
fn yenilen_hayalet_evini_hedefler() {
    let world = hazirla(GhostMode::Eaten, GridPos::new(10, 5), GridPos::new(20, 5));
    assert_eq!(ghost_target(&world, 0), world.ghosts[0].home);
}

#[test]
fn secilen_yon_gecerli_bir_yoldur() {
    let world = hazirla(GhostMode::Chase, GridPos::new(10, 5), GridPos::new(20, 5));
    let yon = choose_ghost_direction(&world, 0).expect("bir yon secilmeli");
    assert!(yon.is_moving());
    assert_eq!(yon, Direction::Right);
}

#[test]
fn korku_modunda_ters_yon_serbesttir() {
    let mut world = hazirla(GhostMode::Frightened, GridPos::new(10, 5), GridPos::new(20, 5));
    world.ghosts[0].direction = Direction::Left;
    let yon = choose_ghost_direction(&world, 0).expect("bir yon secilmeli");
    assert!(yon.is_moving());
}

#[test]
fn hayaletler_hizina_gore_ilerler() {
    // Pacman uzakta tutulur; yoksa Clyde 8 hücre kuralı gereği kaçmaya başlar.
    let mut world = hazirla(GhostMode::Chase, GridPos::new(10, 5), GridPos::new(25, 5));
    let baslangic = GridPos::new(10, 5);

    for _ in 0..4 {
        move_ghosts(&mut world);
    }

    // Blinky (hız 1.0) dört hücre, Clyde (hız 0.75) üç hücre ilerledi.
    assert_eq!(world.ghosts[0].pos, GridPos::new(baslangic.x + 4, baslangic.y));
    assert_eq!(world.ghosts[3].pos, GridPos::new(baslangic.x + 3, baslangic.y));
}

#[test]
fn korku_modu_hayyetleri_korkutur() {
    let mut world = World::new(0, 42);
    world.ghosts[3].mode = GhostMode::Eaten;

    frighten_ghosts(&mut world);

    assert_eq!(
        world.frightened_ticks,
        world.level().fright_seconds * TICKS_PER_SECOND
    );
    assert_eq!(world.ghosts[0].mode, GhostMode::Frightened);
    assert_eq!(world.ghosts[3].mode, GhostMode::Eaten);
}

#[test]
fn korkan_hayalet_yon_degistirir() {
    let mut world = World::new(0, 42);
    world.ghosts[0].direction = Direction::Right;

    frighten_ghosts(&mut world);

    assert_eq!(world.ghosts[0].direction, Direction::Left);
}
