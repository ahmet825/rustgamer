//! Bölüm 7 — Puanlama (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_07.rs` olarak çalıştırılır.

use pacman_challenge::{
    add_score, eat_at, Event, GhostMode, GridPos, Tile, World, EXTRA_LIFE_THRESHOLD,
    GHOST_POINTS, PELLET_POINTS, POWER_PELLET_POINTS, STARTING_LIVES, TICKS_PER_SECOND,
};

#[test]
fn normal_yem_puan_ekler_karoyu_bosaltir_ve_olay_uretir() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(1, 1);
    world.maze.set_tile(pos, Tile::Pellet);

    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, PELLET_POINTS);
    assert_eq!(world.maze.tile_at(pos), Some(Tile::Empty));
    assert!(events.contains(&Event::PelletEaten {
        pos,
        points: PELLET_POINTS
    }));
    assert_eq!(events.len(), 1);
}

#[test]
fn guc_lendirici_yem_hayaletleri_korkutur() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(1, 3);
    world.maze.set_tile(pos, Tile::PowerPellet);

    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, POWER_PELLET_POINTS);
    assert_eq!(world.maze.tile_at(pos), Some(Tile::Empty));
    assert!(events.contains(&Event::PowerPelletEaten {
        pos,
        points: POWER_PELLET_POINTS
    }));
    assert_eq!(
        world.frightened_ticks,
        world.level().fright_seconds * TICKS_PER_SECOND
    );
    for ghost in &world.ghosts {
        assert_eq!(ghost.mode, GhostMode::Frightened);
    }
}

#[test]
fn yem_olmayan_karoda_hicbir_sey_olmaz() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(2, 1);
    world.maze.set_tile(pos, Tile::Empty);

    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, 0);
    assert_eq!(world.maze.tile_at(pos), Some(Tile::Empty));
    assert!(events.is_empty());
}

#[test]
fn duvar_karosunda_hicbir_sey_olmaz() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(0, 0);
    assert_eq!(world.maze.tile_at(pos), Some(Tile::Wall));

    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, 0);
    assert_eq!(world.maze.tile_at(pos), Some(Tile::Wall));
    assert!(events.is_empty());
}

#[test]
fn labirent_disi_konumda_hicbir_sey_olmaz() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();

    eat_at(&mut world, GridPos::new(-1, 5), &mut events);
    eat_at(&mut world, GridPos::new(999, 999), &mut events);

    assert_eq!(world.score, 0);
    assert!(events.is_empty());
}

#[test]
fn ayni_yem_ikinci_kez_puan_vermez() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(1, 1);
    world.maze.set_tile(pos, Tile::Pellet);

    eat_at(&mut world, pos, &mut events);
    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, PELLET_POINTS);
    assert_eq!(events.len(), 1);
}

#[test]
fn ardisik_yemler_puan_toplar() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let bir = GridPos::new(1, 1);
    let iki = GridPos::new(2, 1);
    world.maze.set_tile(bir, Tile::Pellet);
    world.maze.set_tile(iki, Tile::Pellet);

    eat_at(&mut world, bir, &mut events);
    eat_at(&mut world, iki, &mut events);

    assert_eq!(world.score, 2 * PELLET_POINTS);
    assert_eq!(events.len(), 2);
}

#[test]
fn puan_ekleme_sadece_puani_gunceller() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();

    add_score(&mut world, 250, &mut events);

    assert_eq!(world.score, 250);
    assert_eq!(world.lives, STARTING_LIVES);
    assert!(events.is_empty());
}

#[test]
fn esik_asilirsa_ekstra_hayat_verilir() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    world.score = EXTRA_LIFE_THRESHOLD - 10;
    world.next_extra_life = EXTRA_LIFE_THRESHOLD;

    add_score(&mut world, 10, &mut events);

    assert_eq!(world.score, EXTRA_LIFE_THRESHOLD);
    assert_eq!(world.lives, STARTING_LIVES + 1);
    assert_eq!(world.next_extra_life, EXTRA_LIFE_THRESHOLD * 2);
    assert!(events.contains(&Event::ExtraLife {
        lives: STARTING_LIVES + 1
    }));
    assert_eq!(events.len(), 1);
}

#[test]
fn birden_fazla_esik_asilirsa_her_biri_ekstra_hayat_verir() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();

    // Varsayılan eşik 10.000; 25.000 puan iki eşiği (10.000 ve 20.000) aşar.
    add_score(&mut world, 25_000, &mut events);

    assert_eq!(world.score, 25_000);
    assert_eq!(world.lives, STARTING_LIVES + 2);
    assert_eq!(world.next_extra_life, 30_000);
    let ekstra = events
        .iter()
        .filter(|e| matches!(e, Event::ExtraLife { .. }))
        .count();
    assert_eq!(ekstra, 2);
}

#[test]
fn esik_altinda_ekstra_hayat_verilmez() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    world.next_extra_life = 1000;

    add_score(&mut world, 999, &mut events);

    assert_eq!(world.score, 999);
    assert_eq!(world.lives, STARTING_LIVES);
    assert_eq!(world.next_extra_life, 1000);
    assert!(events.is_empty());
}

#[test]
fn puan_sabitleri_klasik_degerlerdir() {
    assert_eq!(PELLET_POINTS, 10);
    assert_eq!(POWER_PELLET_POINTS, 50);
    assert_eq!(GHOST_POINTS, 200);

    // Sabitler, oyunda kazanılan puanla birebir aynı.
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(1, 1);
    world.maze.set_tile(pos, Tile::Pellet);
    eat_at(&mut world, pos, &mut events);
    assert_eq!(world.score, PELLET_POINTS);
}
