//! Yön bilgisi.
//!
//! Pacman ve hayaletler dört yöne (ve "dur"a) bakabilir. Bu modül yönleri
//! tek bir yerde tanımlar; ızgara, hareket ve yapay zekâ katmanları hep aynı
//! eşlemeyi kullanır.
//!
//! `x` ekseni sağa, `y` ekseni aşağı doğru artar.
//!
//! GÖREV: `is_moving`, `is_opposite`, `dx` ve `dy` fonksiyonlarının
//! gövdelerini uygula.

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
    pub fn is_moving(self) -> bool {
        // TODO: Bölüm 1: is_moving gövdesini uygula
        todo!()
    }

    /// İki yön birbirinin tersi mi?
    ///
    /// `None` hiçbir yönün tersi sayılmaz.
    pub fn is_opposite(self, other: Direction) -> bool {
        // TODO: Bölüm 1: is_opposite gövdesini uygula
        todo!()
    }

    /// Yönün yatay (x) eksenindeki değişimi: sağa `1`, sola `-1`.
    pub fn dx(self) -> i32 {
        // TODO: Bölüm 1: dx gövdesini uygula
        todo!()
    }

    /// Yönün dikey (y) eksenindeki değişimi: aşağı `1`, yukarı `-1`.
    pub fn dy(self) -> i32 {
        // TODO: Bölüm 1: dy gövdesini uygula
        todo!()
    }

    /// Yönün tam tersi. `None` için `None` döner.
    ///
    /// Bu yardımcı hazır verilmiştir; `is_opposite` fonksiyonunu
    /// `opposite()` üzerinden de yazabilirsin.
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
