//! Bölüm 6 — Oyun Döngüsü (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_06.rs` olarak çalıştırılır.

use pacman_challenge::{
    check_level_complete, resolve_collisions, Direction, Event, Game, GhostMode, GridPos,
    Phase, Tile, World,
};

#[test]
fn yeni_oyun_baslangic_durumunda() {
    let game = Game::new(1234);
    assert_eq!(game.score(), 0);
    assert_eq!(game.lives(), 3);
    assert_eq!(game.phase(), Phase::Playing);
    assert_eq!(game.tick(), 0);
    assert_eq!(game.level_index(), 0);
    assert_eq!(game.level_count(), 3);
    assert_eq!(game.pellets_remaining(), 240);
}

#[test]
fn belirli_menzilden_baslamak_mumkun() {
    let game = Game::with_level(1, 7);
    assert_eq!(game.level_index(), 1);
    assert_eq!(game.world().level().index, 1);
}

#[test]
fn adim_tik_sayacini_artirir() {
    let mut game = Game::new(1);
    game.step(Direction::None);
    assert_eq!(game.tick(), 1);
    game.step(Direction::None);
    assert_eq!(game.tick(), 2);
}

#[test]
fn adimda_pacman_hareket_eder_ve_yem_yer() {
    let mut game = Game::new(42);
    let events = game.step(Direction::Left);

    assert!(events
        .iter()
        .any(|e| matches!(e, Event::PacmanMoved { .. })));
    assert_eq!(game.score(), 10);
}

#[test]
fn hayalet_carpismasi_can_azaltir() {
    let mut world = World::new(0, 1);
    let pos = world.pacman.pos;
    world.ghosts[0].pos = pos;
    world.ghosts[0].mode = GhostMode::Chase;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.lives, 2);
    assert!(events.contains(&Event::PacmanDied { remaining_lives: 2 }));
    // Konumlar başlangıca döner.
    assert_eq!(world.pacman.pos, world.level().pacman_start);
}

#[test]
fn korku_modundaki_haylet_yenir() {
    let mut world = World::new(0, 1);
    let pos = world.pacman.pos;
    world.ghosts[0].pos = pos;
    world.ghosts[0].mode = GhostMode::Frightened;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.score, 200);
    assert!(events.contains(&Event::GhostEaten {
        ghost: 0,
        points: 200
    }));
    assert_eq!(world.ghosts[0].mode, GhostMode::Eaten);
    assert_eq!(world.lives, 3);
}

#[test]
fn yenilen_haylet_dokunmaz() {
    let mut world = World::new(0, 1);
    let pos = world.pacman.pos;
    world.ghosts[0].pos = pos;
    world.ghosts[0].mode = GhostMode::Eaten;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.lives, 3);
    assert!(events.is_empty());
}

#[test]
fn canlar_bitince_oyun_biter() {
    let mut world = World::new(0, 1);
    world.lives = 1;
    let pos = world.pacman.pos;
    world.ghosts[0].pos = pos;
    world.ghosts[0].mode = GhostMode::Chase;

    let mut events = Vec::new();
    resolve_collisions(&mut world, &mut events);

    assert_eq!(world.lives, 0);
    assert_eq!(world.phase, Phase::GameOver);
    assert!(events.contains(&Event::GameOver));
}

#[test]
fn bittiginde_adimlar_durdurulur() {
    let mut game = Game::new(1);
    game.world_mut().phase = Phase::GameOver;
    let events = game.step(Direction::None);
    assert!(events.is_empty());
}

#[test]
fn yemler_bitince_sonraki_menzile_gecilir() {
    let mut game = Game::new(1);
    let konumlar: Vec<GridPos> = game.world().maze.iter_positions().collect();
    for pos in konumlar {
        game.world_mut().maze.set_tile(pos, Tile::Empty);
    }

    let events = game.step(Direction::None);

    assert!(events.contains(&Event::LevelComplete { level_index: 0 }));
    assert!(events.contains(&Event::LevelStarted { level_index: 1 }));
    assert_eq!(game.level_index(), 1);
    assert_eq!(game.pellets_remaining(), 240);
}

#[test]
fn son_menzil_bitince_zafer_olur() {
    let mut game = Game::with_level(2, 1);
    let konumlar: Vec<GridPos> = game.world().maze.iter_positions().collect();
    for pos in konumlar {
        game.world_mut().maze.set_tile(pos, Tile::Empty);
    }

    let events = game.step(Direction::None);

    assert!(events.contains(&Event::LevelComplete { level_index: 2 }));
    assert!(events.contains(&Event::Victory));
    assert_eq!(game.phase(), Phase::Victory);
}

#[test]
fn menzil_kontrolu_yem_kalincaya_olay_uretmez() {
    let mut world = World::new(0, 1);
    let mut events = Vec::new();
    check_level_complete(&mut world, &mut events);
    assert!(events.is_empty());
    assert_eq!(world.level_index, 0);
}

#[test]
fn ayni_tohum_ayni_oyun_uretir() {
    let mut a = Game::new(7);
    let mut b = Game::new(7);
    for _ in 0..30 {
        a.step(Direction::Right);
        b.step(Direction::Right);
    }
    assert_eq!(a.score(), b.score());
    assert_eq!(a.world().pacman.pos, b.world().pacman.pos);
    assert_eq!(a.lives(), b.lives());
}

#[test]
fn oyun_bittikten_sonra_faz_degismez() {
    let mut game = Game::with_level(2, 1);
    let konumlar: Vec<GridPos> = game.world().maze.iter_positions().collect();
    for pos in konumlar {
        game.world_mut().maze.set_tile(pos, Tile::Empty);
    }
    game.step(Direction::None);
    assert_eq!(game.phase(), Phase::Victory);

    let events = game.step(Direction::None);
    assert!(events.is_empty());
    assert_eq!(game.phase(), Phase::Victory);
}
