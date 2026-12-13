//! Bölüm 2 — Labirent (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_02.rs` olarak çalıştırılır.

use pacman_challenge::{Direction, GridPos, LevelSet, Maze, MazeError, Tile};

fn rows(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|l| l.to_string()).collect()
}

#[test]
fn metin_labirent_cozumleniyor() {
    let (maze, start, ghosts) = Maze::parse_with_starts(&rows(&[
        "######",
        "#@KPMT",
        "#....#",
        "######",
    ]))
    .unwrap();

    assert_eq!(maze.width(), 6);
    assert_eq!(maze.height(), 4);
    assert_eq!(maze.len(), 24);
    assert_eq!(start, GridPos::new(1, 1));
    assert_eq!(ghosts.len(), 4);
    assert_eq!(maze.tile_at(GridPos::new(0, 0)), Some(Tile::Wall));
    assert_eq!(maze.tile_at(GridPos::new(1, 2)), Some(Tile::Pellet));
}

#[test]
fn satir_uzunluklari_farkliysa_hata_verir() {
    let err = Maze::parse_with_starts(&rows(&["#####", "#@KP"])).unwrap_err();
    assert_eq!(
        err,
        MazeError::RaggedRows {
            expected: 5,
            actual: 4,
            row: 1
        }
    );
}

#[test]
fn bilinmeyen_karakter_hata_verir() {
    let err = Maze::parse_with_starts(&rows(&["#####", "#@x.#"])).unwrap_err();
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
fn pacman_baslangici_yoksa_hata_verir() {
    let err = Maze::parse_with_starts(&rows(&["#####", "#.KMT", "#####"])).unwrap_err();
    assert_eq!(err, MazeError::MissingPacmanStart);
}

#[test]
fn eksik_hayalet_hata_verir() {
    let err = Maze::parse_with_starts(&rows(&["#####", "#@K.#", "#####"])).unwrap_err();
    assert_eq!(err, MazeError::MissingGhostStart { ch: 'P' });
}

#[test]
fn disaridaki_konumda_karo_yoktur() {
    let (maze, ..) = Maze::parse_with_starts(&rows(&["######", "@KPMT#", "######"])).unwrap();
    assert_eq!(maze.tile_at(GridPos::new(-1, 0)), None);
    assert_eq!(maze.tile_at(GridPos::new(0, -1)), None);
    assert_eq!(maze.tile_at(GridPos::new(6, 0)), None);
    assert_eq!(maze.tile_at(GridPos::new(0, 3)), None);
}

#[test]
fn karo_degistirilebilir() {
    let (mut maze, ..) = Maze::parse_with_starts(&rows(&["######", "@KPMT#", "######"])).unwrap();
    let pos = GridPos::new(2, 1);
    maze.set_tile(pos, Tile::Empty);
    assert_eq!(maze.tile_at(pos), Some(Tile::Empty));
    // Labirent dışındaki değişiklikler yok sayılır.
    maze.set_tile(GridPos::new(9, 9), Tile::Wall);
    assert_eq!(maze.tile_at(GridPos::new(9, 9)), None);
}

#[test]
fn duvarlar_ve_kapilar_yurunemez() {
    let (maze, ..) = Maze::parse_with_starts(&rows(&[
        "#######",
        "#@KPMT-",
        "#.....#",
        "#######",
    ]))
    .unwrap();

    let start = GridPos::new(1, 1);
    assert!(!maze.can_move(start, Direction::Up));
    assert!(!maze.can_move(start, Direction::Left));
    assert!(maze.can_move(start, Direction::Right));
    assert!(maze.can_move(start, Direction::Down));

    // Hayalet kapısı ('-') Pacman için geçilemez.
    let door = GridPos::new(6, 1);
    assert_eq!(maze.tile_at(door), Some(Tile::GhostDoor));
    assert!(!maze.can_move(door, Direction::Right));
}

#[test]
fn tunel_karsi_uca_sarar() {
    let (maze, ..) = Maze::parse_with_starts(&rows(&[
        "=======",
        "=@KPMT=",
        "=======",
    ]))
    .unwrap();

    let left = GridPos::new(0, 1);
    let right = GridPos::new(6, 1);
    assert!(maze.can_move(left, Direction::Left));
    assert!(maze.can_move(right, Direction::Right));
    assert_eq!(maze.wrap(left, Direction::Left), right);
    assert_eq!(maze.wrap(right, Direction::Right), left);
}

#[test]
fn tunelsiz_kenar_disa_cikamaz() {
    let (maze, ..) = Maze::parse_with_starts(&rows(&[
        "######",
        ".@KPMT",
        "######",
    ]))
    .unwrap();

    let edge = GridPos::new(0, 1);
    assert!(!maze.can_move(edge, Direction::Left));
    assert_eq!(maze.wrap(edge, Direction::Left), GridPos::new(-1, 1));
}

#[test]
fn yem_sayimlari_dogru() {
    let (mut maze, ..) =
        Maze::parse_with_starts(&rows(&["########", "#@o.KPMT", "########"])).unwrap();
    assert_eq!(maze.pellets_remaining(), 1);
    assert_eq!(maze.power_pellets_remaining(), 1);
    assert_eq!(maze.collectibles_remaining(), 2);

    maze.set_tile(GridPos::new(3, 1), Tile::Empty);
    assert_eq!(maze.pellets_remaining(), 0);
    assert_eq!(maze.collectibles_remaining(), 1);
}

#[test]
fn is_pellet_normal_ve_guclendirici_icin_dogru() {
    assert!(Tile::Pellet.is_pellet());
    assert!(Tile::PowerPellet.is_pellet());
    assert!(!Tile::Empty.is_pellet());
    assert!(!Tile::Wall.is_pellet());
    assert!(!Tile::Tunnel.is_pellet());
    assert!(!Tile::GhostDoor.is_pellet());
}

#[test]
fn koordinat_hesaplari_dogru() {
    let pos = GridPos::new(3, 4);
    assert_eq!(pos.stepped(Direction::Up), GridPos::new(3, 3));
    assert_eq!(pos.stepped(Direction::Down), GridPos::new(3, 5));
    assert_eq!(pos.stepped(Direction::Left), GridPos::new(2, 4));
    assert_eq!(pos.stepped(Direction::Right), GridPos::new(4, 4));
    assert_eq!(pos.manhattan(GridPos::new(0, 0)), 7);
}

#[test]
fn tum_konumlar_yurunur() {
    let (maze, ..) = Maze::parse_with_starts(&rows(&[
        "######",
        "#@KPMT",
        "#....#",
        "######",
    ]))
    .unwrap();
    let konumlar: Vec<GridPos> = maze.iter_positions().collect();
    assert_eq!(konumlar.len(), 24);
    assert!(konumlar.contains(&GridPos::new(0, 0)));
    assert!(konumlar.contains(&GridPos::new(5, 3)));
}

#[test]
fn klasik_labirent_ozellikleri() {
    let levels = LevelSet::builtin();
    let level = &levels.levels()[0];
    let maze = level.to_maze().unwrap();

    assert_eq!(maze.width(), 28);
    assert_eq!(maze.height(), 31);
    assert_eq!(maze.pellets_remaining(), 240);
    assert_eq!(maze.power_pellets_remaining(), 4);
    assert_eq!(maze.collectibles_remaining(), 244);
}
