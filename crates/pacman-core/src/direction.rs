//! Oyun mantığının yön bilgisi.
//!
//! Pacman dört yöne (ve "dur"a) bakabilir. Bu modül yönleri tek bir yerde
//! tanımlar; hem oyun mantığı hem de arayüz katmanı aynı eşlemeyi kullanır.

/// Pacman'in ve hayaletlerin hareket yönü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    /// Yukarı (ekranda yukarı).
    Up,
    /// Aşağı.
    Down,
    /// Sola.
    Left,
    /// Sağa.
    Right,
    /// Hareket yok; oyuncu bu tur için bir yön vermedi.
    #[default]
    None,
}

impl Direction {
    /// Tüm yönler, öncelik sırasıyla: Yukarı, Sol, Aşağı, Sağ.
    ///
    /// Hayaletler karar verirken eşit mesafede birden fazla yol varsa
    /// bu sırayı kullanır (klasik Pacman davranışı).
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Left,
        Direction::Down,
        Direction::Right,
    ];

    /// Yönün ızgara koordinatındaki değişimi `(dx, dy)`.
    ///
    /// `x` sağa, `y` aşağı doğru artar.
    pub const fn delta(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::None => (0, 0),
        }
    }

    /// Tam ters yön. `None` için `None` döner.
    pub const fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::None => Direction::None,
        }
    }

    /// İki yön birbirinin tersi mi?
    pub fn is_opposite(self, other: Direction) -> bool {
        !matches!(self, Direction::None)
            && !matches!(other, Direction::None)
            && self.opposite() == other
    }

    /// Yön hareket eden bir yön mü? (`None` için `false`)
    pub const fn is_moving(self) -> bool {
        !matches!(self, Direction::None)
    }

    /// Yönün radyan cinsinden açısı. Ekran koordinatlarında `x` sağa,
    /// `y` yukarı doğru artar.
    pub const fn angle(self) -> f32 {
        match self {
            Direction::Up => std::f32::consts::FRAC_PI_2,
            Direction::Left => std::f32::consts::PI,
            Direction::Down => -std::f32::consts::FRAC_PI_2,
            Direction::Right => 0.0,
            Direction::None => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltalar_kart_coordinatinda_tutarli() {
        assert_eq!(Direction::Up.delta(), (0, -1));
        assert_eq!(Direction::Down.delta(), (0, 1));
        assert_eq!(Direction::Left.delta(), (-1, 0));
        assert_eq!(Direction::Right.delta(), (1, 0));
        assert_eq!(Direction::None.delta(), (0, 0));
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
    fn none_ters_yon_ve_hareket_kontrolu() {
        assert_eq!(Direction::None.opposite(), Direction::None);
        assert!(!Direction::None.is_moving());
        assert!(!Direction::None.is_opposite(Direction::Up));
    }

    #[test]
    fn acilar_kart_yonleriyle_uyumlu() {
        assert!((Direction::Right.angle() - 0.0).abs() < f32::EPSILON);
        assert!((Direction::Up.angle() - std::f32::consts::FRAC_PI_2).abs() < f32::EPSILON);
        assert!((Direction::Down.angle() + std::f32::consts::FRAC_PI_2).abs() < f32::EPSILON);
    }
}
