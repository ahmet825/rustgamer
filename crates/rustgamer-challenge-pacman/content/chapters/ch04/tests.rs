//! Bölüm 4 — Hareket ve Puanlama (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_04.rs` olarak çalıştırılır.

use pacman_challenge::{
    add_score, eat_at, move_pacman, Direction, Event, GhostMode, GridPos, Tile, World,
    EXTRA_LIFE_THRESHOLD, PELLET_POINTS, POWER_PELLET_POINTS, TICKS_PER_SECOND,
};

#[test]
fn pacman_bir_tickte_bir_hucre_ilerler() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let start = world.pacman.pos;

    move_pacman(&mut world, Direction::Left, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(start.x - 1, start.y));
    assert!(events.contains(&Event::PacmanMoved {
        from: start,
        to: world.pacman.pos
    }));
}

#[test]
fn yem_yenince_puan_artar_ve_karo_bosalir() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let start = world.pacman.pos;

    move_pacman(&mut world, Direction::Left, &mut events);

    let hedef = GridPos::new(start.x - 1, start.y);
    assert_eq!(world.score, PELLET_POINTS);
    assert_eq!(world.maze.tile_at(hedef), Some(Tile::Empty));
    assert!(events.contains(&Event::PelletEaten {
        pos: hedef,
        points: PELLET_POINTS
    }));
}

#[test]
fn duvara_carpma_hareketi_durdurur() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(1, 23);
    world.pacman.direction = Direction::Left;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Left, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(1, 23));
    assert!(!events.iter().any(|e| matches!(e, Event::PacmanMoved { .. })));
}

#[test]
fn ters_yon_aninda_donus_yapar() {
    let mut world = World::new(0, 42);
    world.pacman.direction = Direction::Left;
    let start = world.pacman.pos;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Right, &mut events);

    assert_eq!(world.pacman.direction, Direction::Right);
    assert_eq!(world.pacman.pos, GridPos::new(start.x + 1, start.y));
}

#[test]
fn yol_yoksa_yon_degismez() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(13, 23);
    world.pacman.direction = Direction::Left;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Up, &mut events);

    // Yukarıda duvar var: yön değişmez, Pacman sola ilerlemeye devam eder.
    assert_eq!(world.pacman.direction, Direction::Left);
    assert_eq!(world.pacman.pos, GridPos::new(12, 23));
}

#[test]
fn tunel_karsi_uca_sarar() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(0, 14);
    world.pacman.direction = Direction::Left;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Left, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(27, 14));
    assert!(events.contains(&Event::PacmanMoved {
        from: GridPos::new(0, 14),
        to: GridPos::new(27, 14)
    }));
}

#[test]
fn bos_karoda_yem_yenmez() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(14, 23); // boş koridor

    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, 0);
    assert!(events.is_empty());
}

#[test]
fn guclendirici_yem_korku_modunu_baslatir() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let pos = GridPos::new(1, 3); // güçlendirici
    world.ghosts[0].mode = GhostMode::Chase;

    eat_at(&mut world, pos, &mut events);

    assert_eq!(world.score, POWER_PELLET_POINTS);
    assert_eq!(world.maze.tile_at(pos), Some(Tile::Empty));
    assert_eq!(
        world.frightened_ticks,
        world.level().fright_seconds * TICKS_PER_SECOND
    );
    assert!(events.contains(&Event::PowerPelletEaten {
        pos,
        points: POWER_PELLET_POINTS
    }));
    for ghost in &world.ghosts {
        assert_eq!(ghost.mode, GhostMode::Frightened);
    }
}

#[test]
fn ekstra_can_10_000_puanda_verilir() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let canlar = world.lives;

    add_score(&mut world, EXTRA_LIFE_THRESHOLD, &mut events);

    assert_eq!(world.score, EXTRA_LIFE_THRESHOLD);
    assert_eq!(world.lives, canlar + 1);
    assert!(events.contains(&Event::ExtraLife { lives: canlar + 1 }));
    assert_eq!(world.next_extra_life, EXTRA_LIFE_THRESHOLD * 2);
}

#[test]
fn ekstra_can_esigi_her_gecildiginde_artar() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();
    let canlar = world.lives;

    add_score(&mut world, EXTRA_LIFE_THRESHOLD * 3, &mut events);

    assert_eq!(world.lives, canlar + 3);
    assert_eq!(events.len(), 3);
    assert_eq!(world.next_extra_life, EXTRA_LIFE_THRESHOLD * 4);
}

#[test]
fn puan_ekleme_sadece_puani_gunceller() {
    let mut world = World::new(0, 42);
    let mut events = Vec::new();

    add_score(&mut world, 30, &mut events);

    assert_eq!(world.score, 30);
    assert_eq!(world.lives, 3);
    assert!(events.is_empty());
}
