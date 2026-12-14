//! Bölüm 6 — Korku Modu (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_06.rs` olarak çalıştırılır.

use pacman_challenge::{frighten_ghosts, Direction, GhostMode, World, TICKS_PER_SECOND};

#[test]
fn korku_suresi_menzilden_tik_olarak_hesaplanir() {
    let mut world = World::new(0, 42);
    let beklenen = world.level().fright_seconds * TICKS_PER_SECOND;

    frighten_ghosts(&mut world);

    assert_eq!(world.frightened_ticks, beklenen);
    assert_eq!(world.frightened_ticks, 6 * TICKS_PER_SECOND);
}

#[test]
fn ilerleyen_menzillerde_korku_suresi_kisalir() {
    let mut bir = World::new(1, 42);
    let mut iki = World::new(2, 42);

    frighten_ghosts(&mut bir);
    frighten_ghosts(&mut iki);

    assert_eq!(bir.frightened_ticks, 5 * TICKS_PER_SECOND);
    assert_eq!(iki.frightened_ticks, 4 * TICKS_PER_SECOND);
    assert!(bir.frightened_ticks > iki.frightened_ticks);
}

#[test]
fn tum_hayaletler_korku_moduna_girer() {
    let mut world = World::new(0, 42);

    frighten_ghosts(&mut world);

    assert_eq!(world.ghosts.len(), 4);
    for ghost in &world.ghosts {
        assert_eq!(ghost.mode, GhostMode::Frightened);
        assert!(ghost.is_frightened());
    }
}

#[test]
fn yenilen_hayalet_korkmaz() {
    let mut world = World::new(0, 42);
    world.ghosts[3].mode = GhostMode::Eaten;

    frighten_ghosts(&mut world);

    assert_eq!(world.ghosts[3].mode, GhostMode::Eaten);
    assert!(world.ghosts[3].is_eaten());
    assert!(!world.ghosts[3].is_frightened());
    assert_eq!(world.ghosts[0].mode, GhostMode::Frightened);
}

#[test]
fn korkan_hayalet_yon_degistirir() {
    let mut world = World::new(0, 42);
    world.ghosts[0].direction = Direction::Right;
    world.ghosts[1].direction = Direction::Up;
    world.ghosts[2].direction = Direction::Left;
    world.ghosts[3].direction = Direction::None;

    frighten_ghosts(&mut world);

    assert_eq!(world.ghosts[0].direction, Direction::Left);
    assert_eq!(world.ghosts[1].direction, Direction::Down);
    assert_eq!(world.ghosts[2].direction, Direction::Right);
    assert_eq!(world.ghosts[3].direction, Direction::None);
}

#[test]
fn korku_modu_konumlari_degistirmez() {
    let mut world = World::new(0, 42);
    let konumlar: Vec<_> = world.ghosts.iter().map(|g| g.pos).collect();

    frighten_ghosts(&mut world);

    let yeni_konumlar: Vec<_> = world.ghosts.iter().map(|g| g.pos).collect();
    assert_eq!(yeni_konumlar, konumlar);
}

#[test]
fn korku_modu_tekrar_uygulandiginda_durum_kalir() {
    let mut world = World::new(0, 42);

    frighten_ghosts(&mut world);
    frighten_ghosts(&mut world);

    assert_eq!(
        world.frightened_ticks,
        world.level().fright_seconds * TICKS_PER_SECOND
    );
    for ghost in &world.ghosts {
        assert_eq!(ghost.mode, GhostMode::Frightened);
    }
}

#[test]
fn pacmanin_durumu_korku_modundan_etkilenmez() {
    let mut world = World::new(0, 42);
    let pos = world.pacman.pos;
    let yon = world.pacman.direction;

    frighten_ghosts(&mut world);

    assert_eq!(world.pacman.pos, pos);
    assert_eq!(world.pacman.direction, yon);
}

#[test]
fn yeni_dunyada_korku_suresi_sifirdan_baslar() {
    let mut world = World::new(0, 42);
    assert_eq!(world.frightened_ticks, 0);

    frighten_ghosts(&mut world);

    assert_eq!(
        world.frightened_ticks,
        world.level().fright_seconds * TICKS_PER_SECOND
    );
}
