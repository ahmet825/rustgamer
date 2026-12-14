//! Bölüm 4 — Labirent Gezinme (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_04.rs` olarak çalıştırılır.

use pacman_challenge::{Direction, GridPos, Maze, Tile};

/// Metin satırlarından `Vec<String>` üretir.
fn satirlar(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| line.to_string()).collect()
}

/// Kenarları tünel olan küçük bir labirent.
fn tunelli_labirent() -> Maze {
    let (maze, _, _) =
        Maze::parse_with_starts(&satirlar(&["=======", "=@KPMT=", "=.o.#.=", "======="])).unwrap();
    maze
}

/// Duvarlarla çevrili, tüneli olmayan küçük bir labirent.
fn duvarli_labirent() -> (Maze, GridPos) {
    let (maze, pacman, _) =
        Maze::parse_with_starts(&satirlar(&["#######", "#-@KPMT", "#######"])).unwrap();
    (maze, pacman)
}

#[test]
fn tile_at_labirent_ici_karoyu_dondurur() {
    let maze = tunelli_labirent();
    assert_eq!(maze.tile_at(GridPos::new(4, 2)), Some(Tile::Wall));
    assert_eq!(maze.tile_at(GridPos::new(1, 2)), Some(Tile::Pellet));
    assert_eq!(maze.tile_at(GridPos::new(2, 2)), Some(Tile::PowerPellet));
    assert_eq!(maze.tile_at(GridPos::new(0, 1)), Some(Tile::Tunnel));
    assert_eq!(maze.tile_at(GridPos::new(1, 1)), Some(Tile::Empty));
}

#[test]
fn tile_at_labirent_disi_konumlarda_none_verir() {
    let maze = tunelli_labirent();
    assert_eq!(maze.tile_at(GridPos::new(-1, 0)), None);
    assert_eq!(maze.tile_at(GridPos::new(0, -1)), None);
    assert_eq!(maze.tile_at(GridPos::new(7, 0)), None);
    assert_eq!(maze.tile_at(GridPos::new(0, 4)), None);
    assert_eq!(maze.tile_at(GridPos::new(-5, -5)), None);
}

#[test]
fn set_tile_karoyu_degistirir() {
    let mut maze = tunelli_labirent();
    assert_eq!(maze.tile_at(GridPos::new(1, 2)), Some(Tile::Pellet));

    maze.set_tile(GridPos::new(1, 2), Tile::Empty);
    assert_eq!(maze.tile_at(GridPos::new(1, 2)), Some(Tile::Empty));

    maze.set_tile(GridPos::new(4, 2), Tile::Empty);
    assert_eq!(maze.tile_at(GridPos::new(4, 2)), Some(Tile::Empty));
}

#[test]
fn set_tile_labirent_disi_konumda_etkisiz_kalir() {
    let mut maze = tunelli_labirent();
    let once = maze.pellets_remaining();

    maze.set_tile(GridPos::new(-1, 0), Tile::Pellet);
    maze.set_tile(GridPos::new(0, -1), Tile::Pellet);
    maze.set_tile(GridPos::new(99, 99), Tile::Pellet);

    assert_eq!(maze.pellets_remaining(), once);
    assert_eq!(maze.tile_at(GridPos::new(-1, 0)), None);
}

#[test]
fn duvarlara_ve_hayalet_kapisina_gecilemez() {
    let (maze, pacman) = duvarli_labirent();

    assert!(!maze.can_move(pacman, Direction::Up));
    assert!(!maze.can_move(pacman, Direction::Down));
    assert!(!maze.can_move(pacman, Direction::Left));
    assert!(maze.can_move(pacman, Direction::Right));
}

#[test]
fn none_yonu_her_zaman_yasak() {
    let (maze, pacman) = duvarli_labirent();
    let tunelli = tunelli_labirent();

    assert!(!maze.can_move(pacman, Direction::None));
    assert!(!tunelli.can_move(GridPos::new(1, 1), Direction::None));
}

#[test]
fn tunel_karsi_uca_sarar() {
    let maze = tunelli_labirent();
    let sol = GridPos::new(0, 1);
    let sag = GridPos::new(6, 1);

    assert!(maze.can_move(sol, Direction::Left));
    assert!(maze.can_move(sag, Direction::Right));
    assert_eq!(maze.wrap(sol, Direction::Left), GridPos::new(6, 1));
    assert_eq!(maze.wrap(sag, Direction::Right), GridPos::new(0, 1));
}

#[test]
fn tunelsiz_kenardan_disa_cikilmaz() {
    let (maze, _) = duvarli_labirent();
    let sol = GridPos::new(0, 1);

    assert!(!maze.can_move(sol, Direction::Left));
    assert_eq!(maze.wrap(sol, Direction::Left), GridPos::new(-1, 1));
}

#[test]
fn is_tunnel_edge_sadece_tunel_karosunda_true() {
    let maze = tunelli_labirent();

    assert!(maze.is_tunnel_edge(GridPos::new(0, 1)));
    assert!(maze.is_tunnel_edge(GridPos::new(6, 1)));
    assert!(!maze.is_tunnel_edge(GridPos::new(1, 1)));
    assert!(!maze.is_tunnel_edge(GridPos::new(4, 2)));
    assert!(!maze.is_tunnel_edge(GridPos::new(100, 100)));
}

#[test]
fn yem_sayaclari_turleri_ayirt_eder() {
    let (mut maze, _, _) =
        Maze::parse_with_starts(&satirlar(&["########", "#@o.KPMT", "########"])).unwrap();

    assert_eq!(maze.pellets_remaining(), 1);
    assert_eq!(maze.power_pellets_remaining(), 1);
    assert_eq!(maze.collectibles_remaining(), 2);

    maze.set_tile(GridPos::new(3, 1), Tile::Empty);
    assert_eq!(maze.pellets_remaining(), 0);
    assert_eq!(maze.power_pellets_remaining(), 1);
    assert_eq!(maze.collectibles_remaining(), 1);
}

#[test]
fn toplanabilir_kalem_sayisi_toplamdir() {
    let tunelli = tunelli_labirent();
    assert_eq!(
        tunelli.collectibles_remaining(),
        tunelli.pellets_remaining() + tunelli.power_pellets_remaining()
    );

    let (duvarli, _) = duvarli_labirent();
    assert_eq!(
        duvarli.collectibles_remaining(),
        duvarli.pellets_remaining() + duvarli.power_pellets_remaining()
    );
    assert_eq!(duvarli.collectibles_remaining(), 0);
}

#[test]
fn iter_positions_satir_sirasina_gecer() {
    let maze = tunelli_labirent();
    let konumlar: Vec<GridPos> = maze.iter_positions().collect();

    assert_eq!(konumlar.len(), maze.width() * maze.height());
    assert_eq!(konumlar.first(), Some(&GridPos::new(0, 0)));
    assert_eq!(konumlar.last(), Some(&GridPos::new(6, 3)));
    assert_eq!(konumlar[7], GridPos::new(0, 1));
    assert_eq!(konumlar[8], GridPos::new(1, 1));
    assert_eq!(konumlar[15], GridPos::new(1, 2));
}
