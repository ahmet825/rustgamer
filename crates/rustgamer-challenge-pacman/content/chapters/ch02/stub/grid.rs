//! Izgara modeli: koordinatlar ve karo tipleri.
//!
//! Oyunun her yeri ızgara üzerindeki bir hücreyle adreslenir. Bu modül iki
//! temel tipi tanımlar:
//!
//! * [`GridPos`] — bir hücrenin adresi (sütun, satır).
//! * [`Tile`] — bir hücrenin içeriği (duvar, yem, tünel, ...).
//!
//! Labirentin kendisi `maze` modülündedir.
//!
//! GÖREV: `GridPos::stepped`, `GridPos::manhattan`, `Tile::is_pellet` ve
//! `Tile::is_walkable` fonksiyonlarının gövdelerini uygula.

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
        todo!("Bölüm 2: stepped gövdesini uygula")
    }

    /// Manhattan (şehir) uzaklığı.
    pub fn manhattan(self, other: GridPos) -> i32 {
        todo!("Bölüm 2: manhattan gövdesini uygula")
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
    pub fn is_pellet(self) -> bool {
        todo!("Bölüm 2: is_pellet gövdesini uygula")
    }

    /// Bu karo Pacman için yürünebilir mi? (duvar ve hayalet kapısı yürünebilir değildir)
    pub fn is_walkable(self) -> bool {
        todo!("Bölüm 2: is_walkable gövdesini uygula")
    }
}
