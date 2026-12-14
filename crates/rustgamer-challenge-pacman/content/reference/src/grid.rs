//! Izgara modeli: koordinatlar ve karo tipleri.
//!
//! Oyunun her yeri ızgara üzerindeki bir hücreyle adreslenir. Bu modül iki
//! temel tipi tanımlar:
//!
//! * [`GridPos`] — bir hücrenin adresi (sütun, satır).
//! * [`Tile`] — bir hücrenin içeriği (duvar, yem, tünel, ...).
//!
//! Labirentin kendisi [`crate::maze::Maze`] türündedir.

use std::fmt;

use crate::direction::Direction;

/// Izgaradaki bir hücrenin konumu.
///
/// `x` sütun (soldan sağa), `y` satır (yukarıdan aşağı) numarasıdır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GridPos {
    /// Sütun (soldan sağa).
    pub x: i32,
    /// Satır (yukarıdan aşağı).
    pub y: i32,
}

impl GridPos {
    /// Yeni bir koordinat.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Verilen yönde bir adım ilerlenmiş konum (sınır kontrolü yapılmaz).
    pub fn stepped(self, dir: Direction) -> GridPos {
        GridPos::new(self.x + dir.dx(), self.y + dir.dy())
    }

    /// Manhattan (şehir) uzaklığı.
    pub fn manhattan(self, other: GridPos) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

impl fmt::Display for GridPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Bir hücrenin içeriği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tile {
    /// Duvar; Pacman ve hayaletler geçemez.
    Wall,
    /// Boş koridor.
    #[default]
    Empty,
    /// Normal yem (10 puan).
    Pellet,
    /// Güçlendirici yem (50 puan, hayaletleri kısa süreliğine korkutur).
    PowerPellet,
    /// Tünel: labirentin iki ucu birbirine bağlar.
    Tunnel,
    /// Hayalet evinin kapısı; Pacman geçemez, hayaletler geçebilir.
    GhostDoor,
}

impl Tile {
    /// Bu karo yem içerir mi? (normal yem veya güçlendirici)
    pub const fn is_pellet(self) -> bool {
        matches!(self, Tile::Pellet | Tile::PowerPellet)
    }

    /// Bu karo Pacman için yürünebilir mi? (duvar ve hayalet kapısı yürünebilir değildir)
    pub const fn is_walkable(self) -> bool {
        !matches!(self, Tile::Wall | Tile::GhostDoor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adim_yone_gore_kayar() {
        let pos = GridPos::new(3, 4);
        assert_eq!(pos.stepped(Direction::Right), GridPos::new(4, 4));
        assert_eq!(pos.stepped(Direction::Left), GridPos::new(2, 4));
        assert_eq!(pos.stepped(Direction::Up), GridPos::new(3, 3));
        assert_eq!(pos.stepped(Direction::Down), GridPos::new(3, 5));
        assert_eq!(pos.stepped(Direction::None), pos);
    }

    #[test]
    fn manhattan_uzaklik_eksen_toplamidir() {
        assert_eq!(GridPos::new(0, 0).manhattan(GridPos::new(3, 4)), 7);
        assert_eq!(GridPos::new(3, 4).manhattan(GridPos::new(3, 4)), 0);
        assert_eq!(GridPos::new(-2, 0).manhattan(GridPos::new(2, 0)), 4);
    }

    #[test]
    fn yem_karolari_isaretlenir() {
        assert!(Tile::Pellet.is_pellet());
        assert!(Tile::PowerPellet.is_pellet());
        assert!(!Tile::Empty.is_pellet());
        assert!(!Tile::Wall.is_pellet());
    }

    #[test]
    fn duvar_ve_hayalet_kapisi_yurunemez() {
        assert!(!Tile::Wall.is_walkable());
        assert!(!Tile::GhostDoor.is_walkable());
        assert!(Tile::Empty.is_walkable());
        assert!(Tile::Pellet.is_walkable());
        assert!(Tile::Tunnel.is_walkable());
    }
}
