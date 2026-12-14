//! Bölüm 2 — Izgara (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_02.rs` olarak çalıştırılır.

use pacman_challenge::{Direction, GridPos, Tile};

#[test]
fn adim_yone_gore_kayar() {
    let konum = GridPos::new(3, 4);
    assert_eq!(konum.stepped(Direction::Right), GridPos::new(4, 4));
    assert_eq!(konum.stepped(Direction::Left), GridPos::new(2, 4));
    assert_eq!(konum.stepped(Direction::Up), GridPos::new(3, 3));
    assert_eq!(konum.stepped(Direction::Down), GridPos::new(3, 5));
}

#[test]
fn none_yonu_konumu_degistirmez() {
    let konum = GridPos::new(7, 9);
    assert_eq!(konum.stepped(Direction::None), konum);
}

#[test]
fn adim_eksen_degerleriyle_tutarli() {
    let konum = GridPos::new(-2, 5);
    for direction in Direction::ALL {
        assert_eq!(
            konum.stepped(direction),
            GridPos::new(konum.x + direction.dx(), konum.y + direction.dy()),
            "{direction:?}"
        );
    }
}

#[test]
fn adim_konumu_sadece_bir_koordinat_degistirir() {
    let konum = GridPos::new(3, 4);
    for direction in Direction::ALL {
        let hedef = konum.stepped(direction);
        let yatay = (hedef.x - konum.x).abs();
        let dikey = (hedef.y - konum.y).abs();
        assert_eq!(yatay + dikey, 1, "{direction:?} tam bir adım olmalı");
    }
}

#[test]
fn manhattan_uzaklik_eksen_toplamidir() {
    assert_eq!(GridPos::new(0, 0).manhattan(GridPos::new(3, 4)), 7);
    assert_eq!(GridPos::new(3, 4).manhattan(GridPos::new(3, 4)), 0);
    assert_eq!(GridPos::new(-2, 0).manhattan(GridPos::new(2, 0)), 4);
    assert_eq!(GridPos::new(2, 5).manhattan(GridPos::new(4, 1)), 6);
}

#[test]
fn manhattan_uzaklik_simetriktir() {
    let a = GridPos::new(5, 9);
    let b = GridPos::new(-1, 2);
    assert_eq!(a.manhattan(b), b.manhattan(a));
    assert!(a.manhattan(b) >= 0);
}

#[test]
fn manhattan_negatif_koordinatlarda_dogru() {
    assert_eq!(GridPos::new(-1, -1).manhattan(GridPos::new(1, 1)), 4);
    assert_eq!(GridPos::new(-3, -3).manhattan(GridPos::new(-3, -3)), 0);
}

#[test]
fn yem_karolari_isaretlenir() {
    assert!(Tile::Pellet.is_pellet());
    assert!(Tile::PowerPellet.is_pellet());
    assert!(!Tile::Empty.is_pellet());
    assert!(!Tile::Wall.is_pellet());
    assert!(!Tile::Tunnel.is_pellet());
    assert!(!Tile::GhostDoor.is_pellet());
}

#[test]
fn duvar_ve_hayalet_kapisi_yurunemez() {
    assert!(!Tile::Wall.is_walkable());
    assert!(!Tile::GhostDoor.is_walkable());
    assert!(Tile::Empty.is_walkable());
    assert!(Tile::Pellet.is_walkable());
    assert!(Tile::PowerPellet.is_walkable());
    assert!(Tile::Tunnel.is_walkable());
}

#[test]
fn tunel_yurunebilir_ama_yem_degildir() {
    assert!(Tile::Tunnel.is_walkable());
    assert!(!Tile::Tunnel.is_pellet());
}

#[test]
fn pozisyonlar_karsilastirilabilir_ve_yazdirilabilir() {
    assert_eq!(GridPos::new(3, 4), GridPos::new(3, 4));
    assert_ne!(GridPos::new(3, 4), GridPos::new(4, 3));
    assert_eq!(GridPos::new(3, 4).to_string(), "(3, 4)");
    assert_eq!(GridPos::default(), GridPos::new(0, 0));
}
