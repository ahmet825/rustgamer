//! Labirenti sorgulama ve gezinme yardımcıları.
//!
//! Bu modül [`crate::maze::Maze`] türüne ek metotlar ekler: bir hücrede ne
//! var, bir yöne hareket edilebilir mi, tünelden nasıl çıkılır ve kalan yem
//! sayısı ne kadar.

use crate::direction::Direction;
use crate::grid::{GridPos, Tile};
use crate::maze::Maze;

impl Maze {
    /// Koordinattaki karo. Labirent dışındaysa `None`.
    pub fn tile_at(&self, pos: GridPos) -> Option<Tile> {
        if pos.x < 0 || pos.y < 0 {
            return None;
        }
        let (x, y) = (pos.x as usize, pos.y as usize);
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.tiles[y * self.width + x])
    }

    /// Koordinattaki karoyu değiştirir. Labirent dışındaysa görmezden gelinir.
    pub fn set_tile(&mut self, pos: GridPos, tile: Tile) {
        if pos.x < 0 || pos.y < 0 {
            return;
        }
        let (x, y) = (pos.x as usize, pos.y as usize);
        if x >= self.width || y >= self.height {
            return;
        }
        self.tiles[y * self.width + x] = tile;
    }

    /// Bu konumdan verilen yöne hareket edilebilir mi?
    ///
    /// Labirentin dışına çıkan tek geçerli yol tüneldir: tünelin ağzındaki
    /// bir hücreden dışarı yöne hareket edilebilir.
    pub fn can_move(&self, pos: GridPos, dir: Direction) -> bool {
        if !dir.is_moving() {
            return false;
        }
        let next = pos.stepped(dir);
        match self.tile_at(next) {
            Some(tile) => tile.is_walkable(),
            None => self.is_tunnel_edge(pos),
        }
    }

    /// Verilen konum tünelin ağzında mı? (labirentin dışına bakan konum)
    pub fn is_tunnel_edge(&self, pos: GridPos) -> bool {
        matches!(self.tile_at(pos), Some(Tile::Tunnel))
    }

    /// Bir adım sonrasındaki konum; tünelde labirentin karşı ucuna sarar.
    pub fn wrap(&self, pos: GridPos, dir: Direction) -> GridPos {
        let next = pos.stepped(dir);
        if self.tile_at(next).is_some() {
            return next;
        }
        match dir {
            Direction::Left if pos.x == 0 && self.is_tunnel_edge(pos) => {
                GridPos::new(self.width as i32 - 1, pos.y)
            }
            Direction::Right if pos.x == self.width as i32 - 1 && self.is_tunnel_edge(pos) => {
                GridPos::new(0, pos.y)
            }
            _ => next,
        }
    }

    /// Kalan **normal** yem sayısı.
    ///
    /// Güçlendirici yemler bu sayıya dahil değildir; toplam toplanabilir kalem
    /// sayısı için [`Maze::collectibles_remaining`] kullanılır.
    pub fn pellets_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| **t == Tile::Pellet).count()
    }

    /// Kalan güçlendirici yem sayısı.
    pub fn power_pellets_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| **t == Tile::PowerPellet).count()
    }

    /// Kalan toplanabilir kalem sayısı (normal yem + güçlendirici).
    pub fn collectibles_remaining(&self) -> usize {
        self.tiles.iter().filter(|t| t.is_pellet()).count()
    }

    /// Labirentin tüm hücrelerini satır sırasıyla gezen yardımcı.
    pub fn iter_positions(&self) -> impl Iterator<Item = GridPos> + '_ {
        let (w, h) = (self.width as i32, self.height as i32);
        (0..h).flat_map(move |y| (0..w).map(move |x| GridPos::new(x, y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|l| l.to_string()).collect()
    }

    #[test]
    fn duvarlar_yurunemez_yemler_yurunebilir() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "######",
            "#@KPMT",
            "......",
            "######",
        ]))
        .unwrap();
        let start = GridPos::new(1, 1);
        assert!(!maze.can_move(start, Direction::Up));
        assert!(!maze.can_move(start, Direction::Left));
        assert!(maze.can_move(start, Direction::Right));
        assert!(maze.can_move(start, Direction::Down));
    }

    #[test]
    fn tunel_karsi_uca_sarar() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "=======",
            "=@KPMT=",
            "=======",
        ]))
        .unwrap();
        let left_edge = GridPos::new(0, 1);
        let right_edge = GridPos::new(6, 1);
        assert!(maze.can_move(left_edge, Direction::Left));
        assert!(maze.can_move(right_edge, Direction::Right));
        assert_eq!(maze.wrap(left_edge, Direction::Left), GridPos::new(6, 1));
        assert_eq!(maze.wrap(right_edge, Direction::Right), GridPos::new(0, 1));
    }

    #[test]
    fn tunelsiz_kenar_disa_cikamaz() {
        let (maze, ..) = Maze::parse_with_starts(&rows(&[
            "######",
            ".@KPMT",
            "######",
        ]))
        .unwrap();
        assert!(!maze.can_move(GridPos::new(0, 1), Direction::Left));
        assert_eq!(maze.wrap(GridPos::new(0, 1), Direction::Left), GridPos::new(-1, 1));
    }

    #[test]
    fn yem_sayimi_azalir() {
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
    fn hucreler_satir_sirasina_gecilir() {
        let maze = Maze::parse(&rows(&["###", "#.K", "###"])).unwrap();
        let konumlar: Vec<GridPos> = maze.iter_positions().collect();
        assert_eq!(konumlar.len(), 9);
        assert_eq!(konumlar[0], GridPos::new(0, 0));
        assert_eq!(konumlar[4], GridPos::new(1, 1));
    }
}
