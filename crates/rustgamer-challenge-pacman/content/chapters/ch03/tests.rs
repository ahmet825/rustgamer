//! Bölüm 3 — Varlıklar (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_03.rs` olarak çalıştırılır.

use pacman_challenge::{
    Direction, Ghost, GhostMode, GhostPersonality, GridPos, Pacman, Phase, World,
    STARTING_LIVES,
};

#[test]
fn korku_modu_tespit_ediliyor() {
    assert!(GhostMode::Frightened.is_frightened());
    assert!(!GhostMode::Scatter.is_frightened());
    assert!(!GhostMode::Chase.is_frightened());
    assert!(!GhostMode::Eaten.is_frightened());
}

#[test]
fn karakterler_kisiliklere_cevriliyor() {
    assert_eq!(GhostPersonality::from_char('K'), Some(GhostPersonality::Blinky));
    assert_eq!(GhostPersonality::from_char('P'), Some(GhostPersonality::Pinky));
    assert_eq!(GhostPersonality::from_char('M'), Some(GhostPersonality::Inky));
    assert_eq!(GhostPersonality::from_char('T'), Some(GhostPersonality::Clyde));
    assert_eq!(GhostPersonality::from_char('X'), None);
}

#[test]
fn karakter_karsiliklari_tutarli() {
    for personality in GhostPersonality::ALL {
        assert_eq!(
            GhostPersonality::from_char(personality.char()),
            Some(personality)
        );
    }
}

#[test]
fn hayalet_isimleri_klasik() {
    assert_eq!(GhostPersonality::Blinky.name(), "Blinky");
    assert_eq!(GhostPersonality::Pinky.name(), "Pinky");
    assert_eq!(GhostPersonality::Inky.name(), "Inky");
    assert_eq!(GhostPersonality::Clyde.name(), "Clyde");
}

#[test]
fn dagilma_hedefleri_koselerdir() {
    let (w, h) = (28, 31);
    assert_eq!(
        GhostPersonality::Blinky.scatter_target(w, h),
        GridPos::new(26, 1)
    );
    assert_eq!(GhostPersonality::Pinky.scatter_target(w, h), GridPos::new(1, 1));
    assert_eq!(
        GhostPersonality::Inky.scatter_target(w, h),
        GridPos::new(26, 29)
    );
    assert_eq!(
        GhostPersonality::Clyde.scatter_target(w, h),
        GridPos::new(1, 29)
    );
}

#[test]
fn inky_hedefi_iki_kat_vektordur() {
    let pacman = GridPos::new(10, 10);
    let blinky = GridPos::new(8, 10);
    assert_eq!(
        GhostPersonality::Inky.chase_target(pacman, blinky),
        GridPos::new(14, 10)
    );
}

#[test]
fn diger_kisiliklerin_hedefi_pacman_konumudur() {
    let pacman = GridPos::new(10, 10);
    let blinky = GridPos::new(8, 10);
    assert_eq!(
        GhostPersonality::Blinky.chase_target(pacman, blinky),
        pacman
    );
    assert_eq!(GhostPersonality::Pinky.chase_target(pacman, blinky), pacman);
    assert_eq!(GhostPersonality::Clyde.chase_target(pacman, blinky), pacman);
}

#[test]
fn hizlar_kisilige_gore_azalir() {
    assert!(GhostPersonality::Blinky.speed() > GhostPersonality::Pinky.speed());
    assert!(GhostPersonality::Pinky.speed() > GhostPersonality::Inky.speed());
    assert!(GhostPersonality::Inky.speed() > GhostPersonality::Clyde.speed());
}

#[test]
fn pacman_baslangic_durumu() {
    let pacman = Pacman::new(GridPos::new(13, 23));
    assert_eq!(pacman.pos, GridPos::new(13, 23));
    assert_eq!(pacman.direction, Direction::Left);
    assert_eq!(pacman.desired, Direction::None);
    assert_eq!(pacman.progress, 0.0);
}

#[test]
fn hayalet_baslangic_durumu() {
    let ghost = Ghost::new(GhostPersonality::Inky, GridPos::new(15, 13));
    assert_eq!(ghost.personality, GhostPersonality::Inky);
    assert_eq!(ghost.pos, GridPos::new(15, 13));
    assert_eq!(ghost.home, GridPos::new(15, 13));
    assert_eq!(ghost.mode, GhostMode::Scatter);
    assert_eq!(ghost.progress, 0.0);
}

#[test]
fn yeni_dunya_baslangic_durumunda() {
    let world = World::new(0, 42);
    assert_eq!(world.score, 0);
    assert_eq!(world.lives, STARTING_LIVES);
    assert_eq!(world.phase, Phase::Playing);
    assert_eq!(world.tick, 0);
    assert_eq!(world.ghosts.len(), 4);
    assert_eq!(world.level_count(), 3);
    assert_eq!(world.level_index, 0);
    assert_eq!(world.pacman.pos, world.level().pacman_start);
}

#[test]
fn dunya_klasik_labirenti_yukler() {
    let world = World::new(0, 1);
    assert_eq!(world.maze.width(), 28);
    assert_eq!(world.maze.height(), 31);
    assert_eq!(world.maze.pellets_remaining(), 240);
    assert_eq!(world.maze.power_pellets_remaining(), 4);
}

#[test]
fn hayaletler_kendi_kisilikleriyle_basliyor() {
    let world = World::new(0, 5);
    let kisilikler: Vec<GhostPersonality> = world.ghosts.iter().map(|g| g.personality).collect();
    for personality in GhostPersonality::ALL {
        assert!(kisilikler.contains(&personality), "{personality:?} eksik");
    }
}

#[test]
fn konumlar_sifirlanabiliyor() {
    let mut world = World::new(0, 5);
    world.pacman.pos = GridPos::new(1, 1);
    world.ghosts[0].pos = GridPos::new(2, 2);
    world.reset_positions();

    assert_eq!(world.pacman.pos, world.level().pacman_start);
    assert_eq!(world.ghosts[0].pos, world.ghosts[0].home);
}

#[test]
fn yeniden_baslatma_durumu_sifirlar() {
    let mut world = World::new(0, 5);
    world.score = 5000;
    world.lives = 1;
    world.phase = Phase::GameOver;
    world.level_index = 2;
    world.restart();

    assert_eq!(world.score, 0);
    assert_eq!(world.lives, STARTING_LIVES);
    assert_eq!(world.phase, Phase::Playing);
    assert_eq!(world.level_index, 0);
    assert_eq!(world.tick, 0);
}

#[test]
fn menzil_yukleme_konumlari_sifirlar() {
    let mut world = World::new(0, 5);
    world.pacman.pos = GridPos::new(1, 1);
    world.load_level();
    assert_eq!(world.pacman.pos, world.level().pacman_start);
    assert_eq!(world.maze.pellets_remaining(), 240);
}
