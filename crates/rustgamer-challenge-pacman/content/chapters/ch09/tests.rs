//! Bölüm 9 — Hayalet Zekâsı (gizli test dosyası).
//!
//! Bu dosya `tests/chapter_09.rs` olarak çalıştırılır.

use pacman_challenge::{
    choose_ghost_direction, ghost_target, move_ghosts, Direction, GhostMode, GhostPersonality,
    GridPos, Tile, World,
};

/// Kişiliğe göre hayaletin dizindeki yerini bulur.
fn indeks(world: &World, personality: GhostPersonality) -> usize {
    world
        .ghosts
        .iter()
        .position(|g| g.personality == personality)
        .expect("hayalet bulunamadı")
}

/// Korku modunda, konumu sabit bir hayalet hazırlar.
fn korku_hazirligi() -> (World, usize) {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    world.ghosts[i].pos = GridPos::new(6, 5);
    world.ghosts[i].mode = GhostMode::Frightened;
    (world, i)
}

#[test]
fn scatter_modunda_hayaletler_koselere_hedeflenir() {
    let world = World::new(0, 42);
    let genislik = world.maze.width() as i32;
    let yukseklik = world.maze.height() as i32;

    assert_eq!(
        ghost_target(&world, indeks(&world, GhostPersonality::Blinky)),
        GridPos::new(genislik - 2, 1)
    );
    assert_eq!(
        ghost_target(&world, indeks(&world, GhostPersonality::Pinky)),
        GridPos::new(1, 1)
    );
    assert_eq!(
        ghost_target(&world, indeks(&world, GhostPersonality::Inky)),
        GridPos::new(genislik - 2, yukseklik - 2)
    );
    assert_eq!(
        ghost_target(&world, indeks(&world, GhostPersonality::Clyde)),
        GridPos::new(1, yukseklik - 2)
    );
}

#[test]
fn chase_modunda_blinky_pacmanin_konumunu_hedefler() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    world.ghosts[i].mode = GhostMode::Chase;

    assert_eq!(ghost_target(&world, i), world.pacman.pos);
}

#[test]
fn pinky_pacmanin_onunde_dort_hucre_onu_hedefler() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Pinky);
    world.ghosts[i].mode = GhostMode::Chase;

    world.pacman.direction = Direction::Left;
    let hedef = ghost_target(&world, i);
    assert_eq!(hedef, GridPos::new(world.pacman.pos.x - 4, world.pacman.pos.y));

    // Pacman bir yöne bakmıyorsa hedef doğrudan kendi konumudur.
    world.pacman.direction = Direction::None;
    assert_eq!(ghost_target(&world, i), world.pacman.pos);
}

#[test]
fn inky_blinky_pacman_vektorunun_iki_kati_hedefler() {
    let mut world = World::new(0, 42);
    let inky = indeks(&world, GhostPersonality::Inky);
    let blinky = indeks(&world, GhostPersonality::Blinky);
    world.ghosts[inky].mode = GhostMode::Chase;

    world.pacman.pos = GridPos::new(13, 23);
    world.ghosts[blinky].pos = GridPos::new(10, 23);

    // Vektör (3, 0); iki katı (6, 0) olduğu için hedef (19, 23).
    assert_eq!(ghost_target(&world, inky), GridPos::new(19, 23));
}

#[test]
fn clyde_yakinlik_ve_uzaklikta_farkli_hedef_chozer() {
    let mut world = World::new(0, 42);
    let clyde = indeks(&world, GhostPersonality::Clyde);
    world.ghosts[clyde].mode = GhostMode::Chase;

    // Uzakken Pacman'ı hedefler.
    world.ghosts[clyde].pos = GridPos::new(1, 5);
    world.pacman.pos = GridPos::new(13, 23);
    assert!(world.pacman.pos.manhattan(world.ghosts[clyde].pos) > 8);
    assert_eq!(ghost_target(&world, clyde), world.pacman.pos);

    // Yaklaşınca kendi köşesine kaçar.
    world.ghosts[clyde].pos = GridPos::new(13, 24);
    assert_eq!(
        ghost_target(&world, clyde),
        GridPos::new(1, world.maze.height() as i32 - 2)
    );
}

#[test]
fn eaten_modunda_hedef_evi_korku_modunda_hedef_kendi_konumudur() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);

    // Evine dönen hayaletin hedefi evidir.
    world.ghosts[i].mode = GhostMode::Eaten;
    assert_eq!(ghost_target(&world, i), world.ghosts[i].home);

    // Korkan hayalet rastgele kaçtığı için hedef kendi konumudur.
    world.ghosts[i].mode = GhostMode::Frightened;
    assert_eq!(ghost_target(&world, i), world.ghosts[i].pos);
}

#[test]
fn hedefe_en_yakin_yon_secilir() {
    let mut world = World::new(0,  42);
    let i = indeks(&world, GhostPersonality::Blinky);
    world.ghosts[i].pos = GridPos::new(6, 5);
    world.ghosts[i].direction = Direction::Down;
    world.ghosts[i].mode = GhostMode::Chase;
    world.pacman.pos = GridPos::new(12, 5);

    // Adaylar: aşağı, sol, sağ (yukarı, dönüş yolu olduğu için elenir).
    // Sağ adayı hedefe en yakın olanıdır.
    let yon = choose_ghost_direction(&world, i).expect("bir yön seçilmeli");
    assert_eq!(yon, Direction::Right);
}

#[test]
fn korku_modunda_yon_rastgele_ama_tekrarlanabilir() {
    let (bir, i) = korku_hazirligi();
    let (iki, j) = korku_hazirligi();

    let yon_bir = choose_ghost_direction(&bir, i).expect("bir yön seçilmeli");
    let yon_iki = choose_ghost_direction(&iki, j).expect("bir yön seçilmeli");

    assert!(Direction::ALL.contains(&yon_bir));
    assert!(Direction::ALL.contains(&yon_iki));
    assert_eq!(yon_bir, yon_iki, "aynı tohum aynı yönü seçmeli");
}

#[test]
fn kilitli_koridorlarda_ter_yone_donusulur() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    world.ghosts[i].pos = GridPos::new(6, 5);
    world.ghosts[i].direction = Direction::Left;
    world.ghosts[i].mode = GhostMode::Chase;
    world.pacman.pos = GridPos::new(12, 5);

    // Sol, yukarı ve aşağı kapatılır: yalnızca sağ açık kalır.
    world.maze.set_tile(GridPos::new(5, 5), Tile::Wall);
    world.maze.set_tile(GridPos::new(6, 4), Tile::Wall);
    world.maze.set_tile(GridPos::new(6, 6), Tile::Wall);

    // Aday kalmayınca hayalet ters yöne döner.
    let yon = choose_ghost_direction(&world, i).expect("bir yön seçilmeli");
    assert_eq!(yon, Direction::Right);
}

#[test]
fn hayalet_bir_hucre_ilerler_ve_yonunu_gunceller() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    world.ghosts[i].pos = GridPos::new(6, 5);
    world.ghosts[i].direction = Direction::Down;
    world.ghosts[i].mode = GhostMode::Chase;
    world.pacman.pos = GridPos::new(12, 5);

    move_ghosts(&mut world);

    assert_eq!(world.ghosts[i].pos, GridPos::new(7, 5));
    assert_eq!(world.ghosts[i].direction, Direction::Right);
}

#[test]
fn yavas_haylet_bir_adimda_ilerlemez() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Clyde);
    world.ghosts[i].pos = GridPos::new(6, 5);
    world.ghosts[i].direction = Direction::Down;
    world.ghosts[i].mode = GhostMode::Chase;
    world.pacman.pos = GridPos::new(12, 5);

    move_ghosts(&mut world);

    // Clyde'nin hızı 0.75; ilk tikte yalnızca ilerleme birikir.
    assert_eq!(world.ghosts[i].pos, GridPos::new(6, 5));
    assert!(
        (world.ghosts[i].progress - 0.75).abs() < 1e-6,
        "beklenen ilerleme 0.75, bulunan: {}",
        world.ghosts[i].progress
    );
}

#[test]
fn evine_donen_hayalet_scatter_moduna_geri_doner() {
    let mut world = World::new(0, 42);
    let i = indeks(&world, GhostPersonality::Blinky);
    let ev = world.ghosts[i].home;
    world.ghosts[i].pos = GridPos::new(ev.x - 1, ev.y);
    world.ghosts[i].direction = Direction::Down;
    world.ghosts[i].mode = GhostMode::Eaten;

    move_ghosts(&mut world);

    assert_eq!(world.ghosts[i].pos, ev);
    assert_eq!(world.ghosts[i].mode, GhostMode::Scatter);
}
