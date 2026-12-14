//! Bölüm 10 — Çarpışma ve Zafer (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_10.rs` olarak çalıştırılır.

use pacman_challenge::{
    check_level_complete, resolve_collisions, Event, GhostMode, GhostPersonality, GridPos, Phase,
    Tile, World, GHOST_POINTS, STARTING_LIVES,
};

/// Kişiliğe göre hayaletin dizindeki yerini bulur.
fn indeks(world: &World, personality: GhostPersonality) -> usize {
    world
        .ghosts
        .iter()
        .position(|g| g.personality == personality)
        .expect("hayalet bulunamadı")
}

/// Labirentteki bütün yemleri kaldırır.
fn yemleri_temizle(world: &mut World) {
    let konumlar: Vec<GridPos> = world.maze.iter_positions().collect();
    for konum in konumlar {
        world.maze.set_tile(konum, Tile::Empty);
    }
}

#[test]
fn korku_modundaki_haylet_yenir_ve_puan_artar() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    let pacman_pos = world.pacman.pos;
    world.ghosts[i].pos = pacman_pos;
    world.ghosts[i].mode = GhostMode::Frightened;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.ghosts[i].mode, GhostMode::Eaten);
    assert_eq!(world.score, GHOST_POINTS);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::GhostEaten { ghost, points } if *ghost == i && *points == GHOST_POINTS
        )),
        "GhostEaten olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn eaten_modundaki_haylet_dokunmaz() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    let pacman_pos = world.pacman.pos;
    world.ghosts[i].pos = pacman_pos;
    world.ghosts[i].mode = GhostMode::Eaten;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert!(events.is_empty(), "olay beklenmiyordu: {events:?}");
    assert_eq!(world.lives, STARTING_LIVES);
    assert_eq!(world.phase, Phase::Playing);
}

#[test]
fn haylet_carpismasinda_can_azalir() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    let pacman_pos = world.pacman.pos;
    world.ghosts[i].pos = pacman_pos;
    world.ghosts[i].mode = GhostMode::Chase;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.lives, STARTING_LIVES - 1);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::PacmanDied { remaining_lives } if *remaining_lives == STARTING_LIVES - 1
        )),
        "PacmanDied olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn canlar_bitince_oyun_biter() {
    let mut world = World::new(0, 42);
    world.lives = 1;
    let i = indeks(&world, GhostPersonality::Blinky);
    let pacman_pos = world.pacman.pos;
    world.ghosts[i].pos = pacman_pos;
    world.ghosts[i].mode = GhostMode::Chase;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.lives, 0);
    assert_eq!(world.phase, Phase::GameOver);
    assert!(
        events.iter().any(|e| matches!(e, Event::GameOver)),
        "GameOver olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn can_kaldiginda_konumlar_baslangica_doner() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    world.pacman.pos = GridPos::new(10, 23);
    world.ghosts[i].pos = GridPos::new(10, 23);
    world.ghosts[i].mode = GhostMode::Chase;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(13, 23));
    assert_eq!(world.ghosts[i].pos, GridPos::new(13, 11));
    assert_eq!(world.phase, Phase::Playing);
}

#[test]
fn can_sifiriyken_azalmaz() {
    let mut world = World::new(0, 42);
    world.lives = 0;
    let i = indeks(&world, GhostPersonality::Blinky);
    let pacman_pos = world.pacman.pos;
    world.ghosts[i].pos = pacman_pos;
    world.ghosts[i].mode = GhostMode::Chase;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.lives, 0);
    assert_eq!(world.phase, Phase::GameOver);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::PacmanDied { remaining_lives } if *remaining_lives == 0
        )),
        "PacmanDied olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn yem_kaldiginda_menzil_tamamlanmaz() {
    let mut world = World::new(0, 42);

    let mut events = Vec::new();
    check_level_complete(&mut world, &mut events);

    assert!(events.is_empty(), "olay beklenmiyordu: {events:?}");
    assert_eq!(world.level_index, 0);
    assert_eq!(world.phase, Phase::Playing);
}

#[test]
fn menzil_tamamlaninca_sonraki_menzil_baslar() {
    let mut world = World::new(0, 42);
    yemleri_temizle(&mut world);

    let mut events = Vec::new();
    check_level_complete(&mut world, &mut events);

    let tamamlandi = events
        .iter()
        .position(|e| matches!(e, Event::LevelComplete { level_index } if *level_index == 0))
        .expect("LevelComplete olayı bekleniyordu");
    let basladi = events
        .iter()
        .position(|e| matches!(e, Event::LevelStarted { level_index } if *level_index == 1))
        .expect("LevelStarted olayı bekleniyordu");

    assert!(tamamlandi < basladi, "önce menzil tamamlanmalı: {events:?}");
    assert_eq!(world.level_index, 1);
    assert_eq!(world.phase, Phase::Playing);
}

#[test]
fn son_menzilde_zafere_ulasilir() {
    let mut world = World::new(2, 42);
    yemleri_temizle(&mut world);

    let mut events = Vec::new();
    check_level_complete(&mut world, &mut events);

    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::LevelComplete { level_index } if *level_index == 2)),
        "LevelComplete olayı bekleniyordu: {events:?}"
    );
    assert!(
        events.iter().any(|e| matches!(e, Event::Victory)),
        "Victory olayı bekleniyordu: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, Event::LevelStarted { .. })),
        "son menzilden sonra yeni menzil başlamaz: {events:?}"
    );
    assert_eq!(world.phase, Phase::Victory);
}
