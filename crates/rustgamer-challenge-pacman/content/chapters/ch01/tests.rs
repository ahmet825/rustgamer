//! Bölüm 1 — Yönler (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_01.rs` olarak çalıştırılır.

use pacman_challenge::Direction;

#[test]
fn all_dort_yonu_isterilen_sirada_tutuyor() {
    assert_eq!(
        Direction::ALL,
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right
        ]
    );
}

#[test]
fn none_yonu_hareket_etmiyor() {
    assert!(!Direction::None.is_moving());
}

#[test]
fn dort_yon_de_hareket_ediyor() {
    for direction in Direction::ALL {
        assert!(direction.is_moving(), "{direction:?} hareket etmeli");
    }
}

#[test]
fn karsi_yonler_ters() {
    assert!(Direction::Up.is_opposite(Direction::Down));
    assert!(Direction::Down.is_opposite(Direction::Up));
    assert!(Direction::Left.is_opposite(Direction::Right));
    assert!(Direction::Right.is_opposite(Direction::Left));
}

#[test]
fn ayni_yon_kendisiyle_ters_degil() {
    for direction in Direction::ALL {
        assert!(!direction.is_opposite(direction));
        assert!(!direction.is_opposite(Direction::None));
    }
    assert!(!Direction::None.is_opposite(Direction::None));
    assert!(!Direction::None.is_opposite(Direction::Up));
}

#[test]
fn yatay_eksen_sadece_saga_sola_degisiyor() {
    assert_eq!(Direction::Right.dx(), 1);
    assert_eq!(Direction::Left.dx(), -1);
    assert_eq!(Direction::Up.dx(), 0);
    assert_eq!(Direction::Down.dx(), 0);
    assert_eq!(Direction::None.dx(), 0);
}

#[test]
fn dikey_eksen_sadece_asagi_yukari_degisiyor() {
    assert_eq!(Direction::Down.dy(), 1);
    assert_eq!(Direction::Up.dy(), -1);
    assert_eq!(Direction::Left.dy(), 0);
    assert_eq!(Direction::Right.dy(), 0);
    assert_eq!(Direction::None.dy(), 0);
}

#[test]
fn varsayilan_yon_none() {
    assert_eq!(Direction::default(), Direction::None);
}

#[test]
fn yonler_kopyalanabilir_ve_karsilastirilabilir() {
    let direction = Direction::Up;
    let copy = direction;
    assert_eq!(direction, copy);
    assert_eq!(format!("{:?}", Direction::Down), "Down");
}
