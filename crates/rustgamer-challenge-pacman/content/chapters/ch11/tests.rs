//! Bölüm 11 — Oyun Döngüsü (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_11.rs` olarak çalıştırılır.

use pacman_challenge::{
    Direction, Event, Game, GhostMode, GhostPersonality, GridPos, Phase, Tile, World,
    STARTING_LIVES,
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
fn yeni_oyun_baslangic_durumunda() {
    let game = Game::new(42);

    assert_eq!(game.phase(), Phase::Playing);
    assert_eq!(game.tick(), 0);
    assert_eq!(game.lives(), STARTING_LIVES);
    assert_eq!(game.score(), 0);
    assert_eq!(game.level_index(), 0);
    assert_eq!(game.level_count(), 3);
    assert!(game.pellets_remaining() > 0);
}

#[test]
fn bir_tik_konum_ilerletir_ve_hareket_olayi_doner() {
    let mut game = Game::new(42);

    let events = game.step(Direction::Left);

    assert_eq!(game.tick(), 1);
    assert!(
        events.iter().any(|e| matches!(e, Event::PacmanMoved { .. })),
        "PacmanMoved olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn oyun_bittiginde_adim_bos_doner() {
    let mut game = Game::new(42);
    game.world_mut().phase = Phase::GameOver;

    let events = game.step(Direction::Left);

    assert!(events.is_empty(), "olay beklenmiyordu: {events:?}");
    assert_eq!(game.tick(), 0);
}

#[test]
fn korku_sayaci_azalir() {
    let mut game = Game::new(42);
    game.world_mut().frightened_ticks = 10;

    game.step(Direction::None);

    assert_eq!(game.world().frightened_ticks, 9);
}

#[test]
fn korku_sayaci_bitince_hayaletler_chase_moduna_doner() {
    let mut game = Game::new(42);
    game.world_mut().frightened_ticks = 1;
    {
        let world = game.world_mut();
        for hayalet in world.ghosts.iter_mut() {
            hayalet.mode = GhostMode::Frightened;
        }
    }

    game.step(Direction::None);

    assert_eq!(game.world().frightened_ticks, 0);
    assert!(
        game.world().ghosts.iter().all(|g| g.mode == GhostMode::Chase),
        "korku modundaki hayaletler peşine dönmeli"
    );
}

#[test]
fn adim_sirasi_pacman_haylet_carpisma_menzil() {
    let mut game = Game::new(42);
    yemleri_temizle(game.world_mut());

    let events = game.step(Direction::None);

    let hareket = events
        .iter()
        .position(|e| matches!(e, Event::PacmanMoved { .. }))
        .expect("PacmanMoved olayı bekleniyordu");
    let menzil = events
        .iter()
        .position(|e| matches!(e, Event::LevelComplete { .. }))
        .expect("LevelComplete olayı bekleniyordu");
    let baslangic = events
        .iter()
        .position(|e| matches!(e, Event::LevelStarted { .. }))
        .expect("LevelStarted olayı bekleniyordu");

    assert!(hareket < menzil, "önce Pacman hareket etmeli: {events:?}");
    assert!(menzil < baslangic, "menzil bitmeden yeni menzil başlamaz: {events:?}");
}

#[test]
fn menzil_tamamlaninca_sonraki_menzile_gecilir() {
    let mut game = Game::new(42);
    yemleri_temizle(game.world_mut());

    let events = game.step(Direction::None);

    assert_eq!(game.level_index(), 1);
    assert_eq!(game.phase(), Phase::Playing);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::LevelComplete { level_index } if *level_index == 0)),
        "LevelComplete olayı bekleniyordu: {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::LevelStarted { level_index } if *level_index == 1)),
        "LevelStarted olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn haylet_carpismasi_can_azaltir() {
    let mut game = Game::new(42);
    let pacman_pos = game.world().pacman.pos;
    let blinky = indeks(game.world(), GhostPersonality::Blinky);
    {
        let world = game.world_mut();
        // Pacman'ın ve hayaletin çevresi kapatılır: ikisi de yerinde kalır.
        world.pacman.direction = Direction::Up;
        world.maze.set_tile(GridPos::new(pacman_pos.x - 1, pacman_pos.y), Tile::Wall);
        world.maze.set_tile(GridPos::new(pacman_pos.x + 1, pacman_pos.y), Tile::Wall);
        world.maze.set_tile(GridPos::new(pacman_pos.x, pacman_pos.y - 1), Tile::Wall);
        world.maze.set_tile(GridPos::new(pacman_pos.x, pacman_pos.y + 1), Tile::Wall);
        world.ghosts[blinky].pos = pacman_pos;
        world.ghosts[blinky].mode = GhostMode::Chase;
    }

    let events = game.step(Direction::None);

    assert_eq!(game.lives(), STARTING_LIVES - 1);
    assert!(
        events.iter().any(|e| matches!(e, Event::PacmanDied { .. })),
        "PacmanDied olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn yem_yenilince_puan_ve_yem_sayisi_guncellenir() {
    let mut game = Game::new(42);
    let onceki = game.pellets_remaining();

    let events = game.step(Direction::Left);

    assert!(game.score() > 0, "puan artmalıydı");
    assert!(game.pellets_remaining() < onceki, "yem sayısı azalmalıydı");
    assert!(
        events.iter().any(|e| matches!(e, Event::PelletEaten { .. })),
        "PelletEaten olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn with_level_ile_ozgul_menzil_baslar() {
    let mut game = Game::with_level(1, 42);

    assert_eq!(game.level_index(), 1);
    assert_eq!(game.phase(), Phase::Playing);

    game.step(Direction::Left);

    assert_eq!(game.tick(), 1);
}

#[test]
fn game_dunya_durumuna_erisir() {
    let game = Game::new(42);

    // `Game`, `World`'e `Deref` ettiği için `&game` bir `&World` gibi kullanılır.
    let world: &World = &game;
    assert_eq!(world.level_index, 0);
    assert_eq!(world.pacman.pos, GridPos::new(13, 23));
}
