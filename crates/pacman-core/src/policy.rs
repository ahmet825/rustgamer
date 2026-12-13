//! Otomatik oyuncular (policy).
//!
//! CLI'nin `sim` komutu ve testler, Pacman'ın "düşüncesini" bu
//! politikalardan biriyle taklit eder. Böylece oyun arayüz olmadan da
//! baştan sona oynatılabilir.

use crate::direction::Direction;
use crate::game::Game;
use crate::grid::{GridPos, Tile};
use crate::rng::Rng;

/// Pacman'ın bir sonraki yönünü seçen strateji.
pub trait Policy {
    /// Verilen oyun durumuna göre bir yön döndürür.
    fn choose_direction(&mut self, game: &Game) -> Direction;
}

/// En yakın yeme giden strateji.
#[derive(Debug, Clone, Default)]
pub struct GreedyPolicy;

impl GreedyPolicy {
    /// Yeni bir greedy strateji.
    pub fn new() -> Self {
        Self
    }
}

impl Policy for GreedyPolicy {
    fn choose_direction(&mut self, game: &Game) -> Direction {
        let Some(distance) = nearest_pellet_distances(game) else {
            return Direction::None;
        };
        let pos = game.pacman().pos;
        let mut best = Direction::None;
        let mut best_distance = i32::MAX;
        for direction in Direction::ALL {
            if !game.maze().can_move(pos, direction) {
                continue;
            }
            let next = game.maze().wrap(pos, direction);
            let d = distance[next.y as usize * game.maze().width() + next.x as usize];
            if d < best_distance {
                best_distance = d;
                best = direction;
            }
        }
        best
    }
}

/// Rastgele yön seçen strateji.
#[derive(Debug, Clone)]
pub struct RandomPolicy {
    rng: Rng,
}

impl RandomPolicy {
    /// Verilen tohumla yeni bir rastgele strateji.
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed) }
    }
}

impl Default for RandomPolicy {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Policy for RandomPolicy {
    fn choose_direction(&mut self, game: &Game) -> Direction {
        let pos = game.pacman().pos;
        let options: Vec<Direction> = Direction::ALL
            .iter()
            .copied()
            .filter(|d| game.maze().can_move(pos, *d))
            .collect();
        if options.is_empty() {
            return Direction::None;
        }
        let index = self.rng.gen_range(options.len());
        options[index]
    }
}

/// Her hücre için "en yakın yeme uzaklık" haritası.
///
/// `None`, labirentte hiç yem kalmadığında döner.
pub fn nearest_pellet_distances(game: &Game) -> Option<Vec<i32>> {
    let maze = game.maze();
    let width = maze.width();
    let height = maze.height();
    let mut distance = vec![-1i32; width * height];

    // Yemlerden başlayarak geriye doğru BFS.
    let mut queue: std::collections::VecDeque<GridPos> = std::collections::VecDeque::new();
    for pos in maze.iter_positions() {
        if maze.tile_at(pos) == Some(Tile::Pellet) || maze.tile_at(pos) == Some(Tile::PowerPellet) {
            let index = pos.y as usize * width + pos.x as usize;
            distance[index] = 0;
            queue.push_back(pos);
        }
    }
    if queue.is_empty() {
        return None;
    }

    while let Some(pos) = queue.pop_front() {
        let index = pos.y as usize * width + pos.x as usize;
        let current = distance[index];
        for direction in Direction::ALL {
            if !maze.can_move(pos, direction) {
                continue;
            }
            let next = maze.wrap(pos, direction);
            let next_index = next.y as usize * width + next.x as usize;
            if distance[next_index] == -1 {
                distance[next_index] = current + 1;
                queue.push_back(next);
            }
        }
    }
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn greedy_policy_yeme_gider() {
        let mut game = Game::new(42);
        let mut policy = GreedyPolicy::new();
        let before = game.pacman().pos;
        let direction = policy.choose_direction(&game);
        assert!(direction.is_moving());
        game.step(direction);
        assert_ne!(game.pacman().pos, before);
        assert!(game.score() > 0, "greedy oyuncu yem toplamadı");
    }

    #[test]
    fn greedy_policy_her_tick_gecerli_yon_dondurur() {
        let mut game = Game::new(9);
        let mut policy = GreedyPolicy::new();
        for _ in 0..200 {
            let direction = policy.choose_direction(&game);
            assert!(direction.is_moving());
            game.step(direction);
        }
        assert!(game.score() > 0);
    }

    #[test]
    fn random_policy_tohumlu_calisir() {
        let game = Game::new(3);
        let mut a = RandomPolicy::new(5);
        let mut b = RandomPolicy::new(5);
        assert_eq!(a.choose_direction(&game), b.choose_direction(&game));
    }

    #[test]
    fn yem_kalmayinca_harita_yoktur() {
        let mut game = Game::new(1);
        let positions: Vec<GridPos> = game.maze().iter_positions().collect();
        for pos in positions {
            game.maze_mut().set_tile(pos, Tile::Empty);
        }
        assert!(nearest_pellet_distances(&game).is_none());
    }
}
