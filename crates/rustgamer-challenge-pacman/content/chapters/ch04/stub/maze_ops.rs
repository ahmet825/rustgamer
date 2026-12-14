//! Labirenti sorgulama ve gezinme yardımcıları.
//!
//! Bu modül [`Maze`] türüne ek metotlar ekler: bir hücrede ne var, bir yöne
//! hareket edilebilir mi, tünelden nasıl çıkılır ve kalan yem sayısı ne
//! kadar.
//!
//! GÖREV: Aşağıdaki metotların gövdelerini uygula.
//!
//! `Maze` alanları `pub(crate)` olduğu için bu modül onlara doğrudan
//! erişebilir.

use crate::direction::Direction;
use crate::grid::{GridPos, Tile};
use crate::maze::Maze;

impl Maze {
    /// Koordinattaki karo. Labirent dışındaysa `None`.
    pub fn tile_at(&self, pos: GridPos) -> Option<Tile> {
        todo!("Bölüm 4: tile_at gövdesini uygula")
    }

    /// Koordinattaki karoyu değiştirir. Labirent dışındaysa görmezden gelinir.
    pub fn set_tile(&mut self, pos: GridPos, tile: Tile) {
        todo!("Bölüm 4: set_tile gövdesini uygula")
    }

    /// Bu konumdan verilen yöne hareket edilebilir mi?
    ///
    /// Labirentin dışına çıkan tek geçerli yol tüneldir: tünelin ağzındaki
    /// bir hücreden dışarı yöne hareket edilebilir.
    pub fn can_move(&self, pos: GridPos, dir: Direction) -> bool {
        todo!("Bölüm 4: can_move gövdesini uygula")
    }

    /// Verilen konum tünelin ağzında mı? (labirentin dışına bakan konum)
    pub fn is_tunnel_edge(&self, pos: GridPos) -> bool {
        todo!("Bölüm 4: is_tunnel_edge gövdesini uygula")
    }

    /// Bir adım sonrasındaki konum; tünelde labirentin karşı ucuna sarar.
    pub fn wrap(&self, pos: GridPos, dir: Direction) -> GridPos {
        todo!("Bölüm 4: wrap gövdesini uygula")
    }

    /// Kalan **normal** yem sayısı.
    ///
    /// Güçlendirici yemler bu sayıya dahil değildir; toplam toplanabilir kalem
    /// sayısı için [`Maze::collectibles_remaining`] kullanılır.
    pub fn pellets_remaining(&self) -> usize {
        todo!("Bölüm 4: pellets_remaining gövdesini uygula")
    }

    /// Kalan güçlendirici yem sayısı.
    pub fn power_pellets_remaining(&self) -> usize {
        todo!("Bölüm 4: power_pellets_remaining gövdesini uygula")
    }

    /// Kalan toplanabilir kalem sayısı (normal yem + güçlendirici).
    pub fn collectibles_remaining(&self) -> usize {
        todo!("Bölüm 4: collectibles_remaining gövdesini uygula")
    }

    /// Labirentin tüm hücrelerini satır sırasıyla gezen yardımcı.
    pub fn iter_positions(&self) -> impl Iterator<Item = GridPos> + '_ {
        let konumlar: Vec<GridPos> = todo!();
        konumlar.into_iter()
    }
}
