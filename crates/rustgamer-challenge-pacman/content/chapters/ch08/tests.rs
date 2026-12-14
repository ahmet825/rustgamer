//! Bölüm 8 — Hareket (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_08.rs` olarak çalıştırılır.

use pacman_challenge::{move_pacman, Direction, Event, GridPos, PELLET_POINTS, World};

#[test]
fn pacman_bir_hucre_ilerler_ve_hareket_olayi_uretilir() {
    let mut world = World::new(0, 42);
    let baslangic = world.pacman.pos;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Left, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(12, 23));
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::PacmanMoved { from, to }
                if *from == baslangic && *to == GridPos::new(12, 23)
        )),
        "PacmanMoved olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn duvar_onunde_pacman_durur_konumu_degismez() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(1, 1);
    world.pacman.direction = Direction::Up;
    world.pacman.desired = Direction::None;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::None, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(1, 1));
    assert_eq!(world.pacman.direction, Direction::Up);
    assert!(!events.iter().any(|e| matches!(e, Event::PacmanMoved { .. })));
}

#[test]
fn ters_yon_girdisi_aninda_donus_yapir() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(1, 1);
    world.pacman.direction = Direction::Right;
    world.pacman.desired = Direction::None;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Left, &mut events);

    // Sol duvar olsa bile yön anında sola döner; konum değişmez.
    assert_eq!(world.pacman.direction, Direction::Left);
    assert_eq!(world.pacman.pos, GridPos::new(1, 1));
    assert!(!events.iter().any(|e| matches!(e, Event::PacmanMoved { .. })));
}

#[test]
fn duvara_karsi_istenen_yon_saklanir_ama_yon_degismez() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(1, 1);
    world.pacman.direction = Direction::Left;
    world.pacman.desired = Direction::None;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Up, &mut events);

    assert_eq!(world.pacman.desired, Direction::Up);
    assert_eq!(world.pacman.direction, Direction::Left);
    assert_eq!(world.pacman.pos, GridPos::new(1, 1));
}

#[test]
fn yem_yenildiginde_puan_artar_ve_olay_olusur() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(6, 5);
    world.pacman.direction = Direction::Right;
    world.pacman.desired = Direction::None;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::None, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(7, 5));
    assert_eq!(world.score, PELLET_POINTS);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::PelletEaten { pos, points }
                if *pos == GridPos::new(7, 5) && *points == PELLET_POINTS
        )),
        "PelletEaten olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn olay_sirasi_once_hareket_sonra_yem() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(6, 5);
    world.pacman.direction = Direction::Right;
    world.pacman.desired = Direction::None;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::None, &mut events);

    assert!(matches!(events.first(), Some(Event::PacmanMoved { .. })));
    assert!(matches!(events.get(1), Some(Event::PelletEaten { .. })));
}

#[test]
fn hiz_birden_kucukse_adim_atilmaz_ilerleme_birikir() {
    // Son menzilde Pacman'ın hızı 1.0 değil; ilerleme biriktirmesi gerekir.
    let mut world = World::new(2, 42);
    let baslangic = world.pacman.pos;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::Left, &mut events);

    assert_eq!(world.pacman.pos, baslangic);
    assert!(
        (world.pacman.progress - 0.95).abs() < 1e-6,
        "beklenen ilerleme 0.95, bulunan: {}",
        world.pacman.progress
    );
    assert!(!events.iter().any(|e| matches!(e, Event::PacmanMoved { .. })));

    // İkinci tikte ilerleme 1.0'a ulaşır ve Pacman bir hücre ilerler.
    move_pacman(&mut world, Direction::Left, &mut events);
    assert_ne!(world.pacman.pos, baslangic);
}

#[test]
fn tunelden_gecerken_konum_sarilir() {
    let mut world = World::new(0, 42);
    world.pacman.pos = GridPos::new(0, 14);
    world.pacman.direction = Direction::Left;
    world.pacman.desired = Direction::None;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::None, &mut events);

    assert_eq!(world.pacman.pos, GridPos::new(27, 14));
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::PacmanMoved { from, to }
                if *from == GridPos::new(0, 14) && *to == GridPos::new(27, 14)
        )),
        "PacmanMoved olayı bekleniyordu: {events:?}"
    );
}

#[test]
fn hareket_etmeyen_girdi_istenen_yonu_degistirmez() {
    let mut world = World::new(0, 42);
    world.pacman.desired = Direction::Down;

    let mut events = Vec::new();
    move_pacman(&mut world, Direction::None, &mut events);

    // "Dur" girdisi, saklanan istenen yönü silmez.
    assert_eq!(world.pacman.desired, Direction::Down);
}
