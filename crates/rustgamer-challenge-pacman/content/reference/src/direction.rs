//! Yön bilgisi.
//!
//! Pacman ve hayaletler dört yöne (ve "dur"a) bakabilir. Bu modül yönleri
//! tek bir yerde tanımlar; ızgara, hareket ve yapay zekâ katmanları hep aynı
//! eşlemeyi kullanır.
//!
//! `x` ekseni sağa, `y` ekseni aşağı doğru artar.

/// Pacman'in ve hayaletlerin hareket yönü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    /// Hareket yok; oyuncu bu tur için bir yön vermedi.
    #[default]
    None,
    /// Yukarı (ekranda yukarı).
    Up,
    /// Aşağı.
    Down,
    /// Sola.
    Left,
    /// Sağa.
    Right,
}

impl Direction {
    /// Tüm hareket yönleri: Yukarı, Aşağı, Sol, Sağ.
    ///
    /// Hayaletler karar verirken eşit mesafede birden fazla yol varsa bu
    /// sırayı kullanır (klasik Pacman davranışı).
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    /// Yön hareket eden bir yön mü? (`None` için `false`)
    pub const fn is_moving(self) -> bool {
        !matches!(self, Direction::None)
    }

    /// İki yön birbirinin tersi mi?
    ///
    /// `None` hiçbir yönün tersi sayılmaz.
    pub const fn is_opposite(self, other: Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }

    /// Yönün yatay (x) eksenindeki değişimi: sağa `1`, sola `-1`.
    pub const fn dx(self) -> i32 {
        match self {
            Direction::Right => 1,
            Direction::Left => -1,
            _ => 0,
        }
    }

    /// Yönün dikey (y) eksenindeki değişimi: aşağı `1`, yukarı `-1`.
    pub const fn dy(self) -> i32 {
        match self {
            Direction::Down => 1,
            Direction::Up => -1,
            _ => 0,
        }
    }

    /// Yönün tam tersi. `None` için `None` döner.
    pub const fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::None => Direction::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(Direction::None.dx(), 0);
        assert_eq!(Direction::None.dy(), 0);
    }

    #[test]
    fn ters_yon_kendisiyle_tekrar_tekrar_ters() {
        for dir in Direction::ALL {
            assert_eq!(dir.opposite().opposite(), dir);
            assert!(dir.is_opposite(dir.opposite()));
            assert!(!dir.is_opposite(dir));
        }
    }

    #[test]
    fn none_hareket_kontrolu() {
        assert!(!Direction::None.is_moving());
        assert!(!Direction::None.is_opposite(Direction::Up));
        assert_eq!(Direction::None.opposite(), Direction::None);
        for dir in Direction::ALL {
            assert!(dir.is_moving());
        }
    }
}
