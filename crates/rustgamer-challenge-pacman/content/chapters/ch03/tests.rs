//! Bölüm 3 — Labirent Okuma (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_03.rs` olarak çalıştırılır.

use pacman_challenge::{GridPos, Maze, MazeError};

/// Metin satırlarından `Vec<String>` üretir.
fn satirlar(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| line.to_string()).collect()
}

#[test]
fn metin_cozumlenir_ve_boyutlar_dogru() {
    let (maze, pacman, hayaletler) =
        Maze::parse_with_starts(&satirlar(&["######", "#@KPMT", "#....#", "######"])).unwrap();

    assert_eq!(maze.width(), 6);
    assert_eq!(maze.height(), 4);
    assert_eq!(maze.len(), 24);
    assert!(!maze.is_empty());
    assert_eq!(pacman, GridPos::new(1, 1));
    assert_eq!(hayaletler.len(), 4);
}

#[test]
fn pacman_baslangici_bulunur() {
    let (_, pacman, _) =
        Maze::parse_with_starts(&satirlar(&["#######", "#.KPMT@", "#######"])).unwrap();
    assert_eq!(pacman, GridPos::new(6, 1));
}

#[test]
fn hayalet_baslangiclari_sira_ile_donusur() {
    let (_, _, hayaletler) =
        Maze::parse_with_starts(&satirlar(&["######", "#@KPMT", "#....#", "######"])).unwrap();

    assert_eq!(
        hayaletler,
        vec![
            ('K', GridPos::new(2, 1)),
            ('P', GridPos::new(3, 1)),
            ('M', GridPos::new(4, 1)),
            ('T', GridPos::new(5, 1)),
        ]
    );
}

#[test]
fn baslangic_karolari_bos_koridor_olarak_kaydedilir() {
    let baslangicli = Maze::parse(&satirlar(&["######", "#@KPMT", "######"])).unwrap();
    let bos_koridorlu = Maze::parse(&satirlar(&["######", "# KPMT", "######"])).unwrap();

    assert_eq!(baslangicli, bos_koridorlu);
}

#[test]
fn ikinci_pacman_baslangici_yoksayilir() {
    let (maze, pacman, hayaletler) =
        Maze::parse_with_starts(&satirlar(&["#######", "#@.@..#", "#KPMT.#", "#######"])).unwrap();

    assert_eq!(pacman, GridPos::new(1, 1));
    assert_eq!(hayaletler.len(), 4);
    assert_eq!(maze.width(), 7);
}

#[test]
fn ragged_satirlar_hata_verir() {
    let err = Maze::parse_with_starts(&satirlar(&["######", "#@KPMT", "#....#", "###"])).unwrap_err();
    assert_eq!(
        err,
        MazeError::RaggedRows {
            expected: 6,
            actual: 3,
            row: 3
        }
    );
}

#[test]
fn bilinmeyen_karakter_hata_verir() {
    let err = Maze::parse_with_starts(&satirlar(&["######", "#@xP.M", "######"])).unwrap_err();
    assert_eq!(
        err,
        MazeError::UnknownChar {
            row: 1,
            col: 2,
            ch: 'x'
        }
    );
}

#[test]
fn eksik_hayalet_hata_verir() {
    let err = Maze::parse_with_starts(&satirlar(&["#####", "#@KMT", "#####"])).unwrap_err();
    assert_eq!(err, MazeError::MissingGhostStart { ch: 'P' });
}

#[test]
fn pacman_baslangici_olmayan_menzil_hata_verir() {
    let err = Maze::parse_with_starts(&satirlar(&["#####", "#.KMT", "#####"])).unwrap_err();
    assert_eq!(err, MazeError::MissingPacmanStart);
}

#[test]
fn parse_baslangic_konumlarini_zorlamaz() {
    let maze = Maze::parse(&satirlar(&["#####", "#.KMT", "#####"])).unwrap();
    assert_eq!(maze.width(), 5);
    assert_eq!(maze.height(), 3);
    assert_eq!(maze.len(), 15);
    assert!(!maze.is_empty());
}

#[test]
fn bos_labirent_bos_sayilir() {
    let maze = Maze::parse(&[]).unwrap();
    assert!(maze.is_empty());
    assert_eq!(maze.len(), 0);
    assert_eq!(maze.width(), 0);
    assert_eq!(maze.height(), 0);
}

#[test]
fn tek_satirlik_labirent_cozumlenir() {
    let (maze, pacman, hayaletler) = Maze::parse_with_starts(&satirlar(&["@KPMT"])).unwrap();
    assert_eq!(maze.width(), 5);
    assert_eq!(maze.height(), 1);
    assert_eq!(maze.len(), 5);
    assert_eq!(pacman, GridPos::new(0, 0));
    assert_eq!(hayaletler.len(), 4);
}
