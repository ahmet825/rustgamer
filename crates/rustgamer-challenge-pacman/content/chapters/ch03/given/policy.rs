//! Otomatik oyuncular (policy).
//!
//! Terminal demoları ve testler, Pacman'ın "düşüncesini" bu politikalardan
//! biriyle taklit eder. Böylece oyun arayüz olmadan da baştan sona oynatılabilir.
//!
//! `Policy` imzası `&World` alır; `Game` türü `World`'e `Deref` eder, bu
//! yüzden `policy.choose(&game)` da çalışır.

use std::collections::VecDeque;

use crate::direction::Direction;
use crate::grid::{GridPos, Tile};
use crate::rng::Rng;
use crate::world::World;

/// Pacman'ın bir sonraki yönünü seçen strateji.
pub trait Policy {
    /// Verilen oyun durumuna göre bir yön döndürür.
    fn choose(&mut self, game: &World) -> Direction;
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
    fn choose(&mut self, game: &World) -> Direction {
        let Some(distance) = nearest_pellet_distances(game) else {
            return Direction::None;
        };

        let pos = game.pacman.pos;
        let mut best = Direction::None;
        let mut best_distance = i32::MAX;
        for direction in Direction::ALL {
            if !game.maze.can_move(pos, direction) {
                continue;
            }
            let next = game.maze.wrap(pos, direction);
            let index = next.y as usize * game.maze.width() + next.x as usize;
            let d = distance[index];
            if d >= 0 && d < best_distance {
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
    fn choose(&mut self, game: &World) -> Direction {
        let pos = game.pacman.pos;
        let options: Vec<Direction> = Direction::ALL
            .iter()
            .copied()
            .filter(|d| game.maze.can_move(pos, *d))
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
pub fn nearest_pellet_distances(game: &World) -> Option<Vec<i32>> {
    let maze = &game.maze;
    let width = maze.width();
    let height = maze.height();
    let mut distance = vec![-1i32; width * height];

    // Yemlerden başlayarak geriye doğru BFS.
    let mut queue: VecDeque<GridPos> = VecDeque::new();
    for pos in maze.iter_positions() {
        if matches!(maze.tile_at(pos), Some(Tile::Pellet) | Some(Tile::PowerPellet)) {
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
