//! Bölüm 5 — Varlıklar (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_05.rs` olarak çalıştırılır.

use pacman_challenge::{Direction, Ghost, GhostMode, GhostPersonality, GridPos, Pacman};

#[test]
fn korku_modu_yalnizca_korku_modunda_dogru() {
    assert!(GhostMode::Frightened.is_frightened());
    assert!(!GhostMode::Scatter.is_frightened());
    assert!(!GhostMode::Chase.is_frightened());
    assert!(!GhostMode::Eaten.is_frightened());
}

#[test]
fn menzil_karakterleri_kisiliklere_ayrilir() {
    assert_eq!(
        GhostPersonality::from_char('K'),
        Some(GhostPersonality::Blinky)
    );
    assert_eq!(
        GhostPersonality::from_char('P'),
        Some(GhostPersonality::Pinky)
    );
    assert_eq!(GhostPersonality::from_char('M'), Some(GhostPersonality::Inky));
    assert_eq!(GhostPersonality::from_char('T'), Some(GhostPersonality::Clyde));
}

#[test]
fn bilinmeyen_karakter_none_dondurur() {
    assert_eq!(GhostPersonality::from_char('X'), None);
    assert_eq!(GhostPersonality::from_char('.'), None);
    assert_eq!(GhostPersonality::from_char(' '), None);
    assert_eq!(GhostPersonality::from_char('@'), None);
}

#[test]
fn karakter_kisilik_ile_birbirinin_tersidir() {
    for personality in GhostPersonality::ALL {
        assert_eq!(
            GhostPersonality::from_char(personality.char()),
            Some(personality)
        );
    }

    assert_eq!(GhostPersonality::Blinky.char(), 'K');
    assert_eq!(GhostPersonality::Pinky.char(), 'P');
    assert_eq!(GhostPersonality::Inky.char(), 'M');
    assert_eq!(GhostPersonality::Clyde.char(), 'T');
}

#[test]
fn isimler_klasik_pacman_adalaridir() {
    assert_eq!(GhostPersonality::Blinky.name(), "Blinky");
    assert_eq!(GhostPersonality::Pinky.name(), "Pinky");
    assert_eq!(GhostPersonality::Inky.name(), "Inky");
    assert_eq!(GhostPersonality::Clyde.name(), "Clyde");
}

#[test]
fn dagilma_hedefleri_koselerdir() {
    assert_eq!(
        GhostPersonality::Blinky.scatter_target(28, 31),
        GridPos::new(26, 1)
    );
    assert_eq!(GhostPersonality::Pinky.scatter_target(28, 31), GridPos::new(1, 1));
    assert_eq!(
        GhostPersonality::Inky.scatter_target(28, 31),
        GridPos::new(26, 29)
    );
    assert_eq!(
        GhostPersonality::Clyde.scatter_target(28, 31),
        GridPos::new(1, 29)
    );
}

#[test]
fn dagilma_hedefleri_labirent_olculerine_gore_hesaplanir() {
    assert_eq!(
        GhostPersonality::Blinky.scatter_target(10, 20),
        GridPos::new(8, 1)
    );
    assert_eq!(GhostPersonality::Pinky.scatter_target(10, 20), GridPos::new(1, 1));
    assert_eq!(
        GhostPersonality::Inky.scatter_target(10, 20),
        GridPos::new(8, 18)
    );
    assert_eq!(
        GhostPersonality::Clyde.scatter_target(10, 20),
        GridPos::new(1, 18)
    );
}

#[test]
fn inky_hedefi_iki_kat_vektordur() {
    let pacman = GridPos::new(10, 10);
    let blinky = GridPos::new(8, 10);

    // Vektör: Pacman - Blinky = (2, 0); iki katı = (4, 0); hedef = (14, 10).
    assert_eq!(
        GhostPersonality::Inky.chase_target(pacman, blinky),
        GridPos::new(14, 10)
    );

    // Dikey yönde de aynı kural geçerli.
    let blinky = GridPos::new(10, 12);
    assert_eq!(
        GhostPersonality::Inky.chase_target(pacman, blinky),
        GridPos::new(10, 6)
    );
}

#[test]
fn diger_kisilikler_pacmanin_konumunu_hedefler() {
    let pacman = GridPos::new(12, 20);
    let blinky = GridPos::new(5, 5);

    for personality in [
        GhostPersonality::Blinky,
        GhostPersonality::Pinky,
        GhostPersonality::Clyde,
    ] {
        assert_eq!(personality.chase_target(pacman, blinky), pacman);
    }
}

#[test]
fn hizlar_klasik_siralama_gore_azalir() {
    assert_eq!(GhostPersonality::Blinky.speed(), 1.0);
    assert_eq!(GhostPersonality::Pinky.speed(), 0.95);
    assert_eq!(GhostPersonality::Inky.speed(), 0.85);
    assert_eq!(GhostPersonality::Clyde.speed(), 0.75);

    assert!(GhostPersonality::Blinky.speed() > GhostPersonality::Pinky.speed());
    assert!(GhostPersonality::Pinky.speed() > GhostPersonality::Inky.speed());
    assert!(GhostPersonality::Inky.speed() > GhostPersonality::Clyde.speed());

    // Hayaletin hızı doğrudan kişiliğinden gelir.
    let blinky = Ghost::new(GhostPersonality::Blinky, GridPos::new(13, 11));
    let clyde = Ghost::new(GhostPersonality::Clyde, GridPos::new(11, 14));
    assert_eq!(blinky.speed(), 1.0);
    assert_eq!(clyde.speed(), 0.75);
}

#[test]
fn hayaletin_korku_modu_kendi_modundan_okunur() {
    let mut ghost = Ghost::new(GhostPersonality::Pinky, GridPos::new(13, 11));
    assert!(!ghost.is_frightened());

    ghost.mode = GhostMode::Frightened;
    assert!(ghost.is_frightened());

    ghost.mode = GhostMode::Eaten;
    assert!(ghost.is_eaten());
    assert!(!ghost.is_frightened());
}

#[test]
fn pacman_ve_hayalet_baslangic_durumunda_basar() {
    let pacman = Pacman::new(GridPos::new(13, 23));
    assert_eq!(pacman.pos, GridPos::new(13, 23));
    assert_eq!(pacman.direction, Direction::Left);
    assert_eq!(pacman.desired, Direction::None);
    assert_eq!(pacman.progress, 0.0);

    let ghost = Ghost::new(GhostPersonality::Inky, GridPos::new(15, 14));
    assert_eq!(ghost.home, GridPos::new(15, 14));
    assert_eq!(ghost.mode, GhostMode::Scatter);
    assert!(!ghost.is_frightened());
}
