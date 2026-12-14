//! Bölüm 1 — Yönler (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_01.rs` olarak çalıştırılır.

use pacman_challenge::Direction;

/// `Direction::ALL` dışında `None` de dahil tüm yönler.
const TUM_YONLER: [Direction; 5] = [
    Direction::None,
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

#[test]
fn hareket_eden_yonler_belirtilir() {
    assert!(!Direction::None.is_moving());
    for direction in Direction::ALL {
        assert!(direction.is_moving(), "{direction:?} hareket etmeli");
    }
}

#[test]
fn varsayilan_yon_hareket_etmez() {
    assert_eq!(Direction::default(), Direction::None);
    assert!(!Direction::default().is_moving());
}

#[test]
fn eksen_degerleri_kart_koordinatinda_tutarli() {
    assert_eq!(Direction::Up.dx(), 0);
    assert_eq!(Direction::Up.dy(), -1);
    assert_eq!(Direction::Down.dx(), 0);
    assert_eq!(Direction::Down.dy(), 1);
    assert_eq!(Direction::Left.dx(), -1);
    assert_eq!(Direction::Left.dy(), 0);
    assert_eq!(Direction::Right.dx(), 1);
    assert_eq!(Direction::Right.dy(), 0);
}

#[test]
fn none_yonunun_eksenleri_sifirdir() {
    assert_eq!(Direction::None.dx(), 0);
    assert_eq!(Direction::None.dy(), 0);
}

#[test]
fn eksen_degerleri_yalnizca_tek_eksende_degisir() {
    for direction in Direction::ALL {
        let (dx, dy) = (direction.dx(), direction.dy());
        assert!(
            dx == 0 || dy == 0,
            "{direction:?} yalnızca tek eksende değişmeli"
        );
        assert_eq!(
            dx.abs() + dy.abs(),
            1,
            "{direction:?} tam bir adım olmalı"
        );
    }
}

#[test]
fn ters_yon_kendisiyle_tekrar_tekrar_ters() {
    for direction in Direction::ALL {
        assert_eq!(direction.opposite().opposite(), direction);
        assert!(direction.is_opposite(direction.opposite()));
    }
}

#[test]
fn bir_yon_kendisiyle_ters_degildir() {
    for direction in TUM_YONLER {
        assert!(!direction.is_opposite(direction), "{direction:?}");
    }
}

#[test]
fn none_hicbir_yonun_tersi_sayilmaz() {
    for direction in TUM_YONLER {
        assert!(!Direction::None.is_opposite(direction));
        assert!(!direction.is_opposite(Direction::None));
    }
}

#[test]
fn komsu_yonler_birbirinin_tersi_degildir() {
    assert!(!Direction::Up.is_opposite(Direction::Left));
    assert!(!Direction::Up.is_opposite(Direction::Right));
    assert!(!Direction::Down.is_opposite(Direction::Left));
    assert!(!Direction::Down.is_opposite(Direction::Right));
    assert!(!Direction::Left.is_opposite(Direction::Up));
    assert!(!Direction::Left.is_opposite(Direction::Down));
    assert!(!Direction::Right.is_opposite(Direction::Up));
    assert!(!Direction::Right.is_opposite(Direction::Down));
}

#[test]
fn ters_iliskisi_simetriktir() {
    for a in TUM_YONLER {
        for b in TUM_YONLER {
            assert_eq!(
                a.is_opposite(b),
                b.is_opposite(a),
                "{a:?} ve {b:?} çifti simetrik olmalı"
            );
        }
    }
}

#[test]
fn ters_iliskisi_sadece_karsili_ikili_yonlerdedir() {
    for a in TUM_YONLER {
        for b in TUM_YONLER {
            let beklenen = matches!(
                (a, b),
                (Direction::Up, Direction::Down)
                    | (Direction::Down, Direction::Up)
                    | (Direction::Left, Direction::Right)
                    | (Direction::Right, Direction::Left)
            );
            assert_eq!(a.is_opposite(b), beklenen, "{a:?} ve {b:?}");
        }
    }
}
