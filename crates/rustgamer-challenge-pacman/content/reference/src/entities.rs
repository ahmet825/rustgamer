//! Oyun varlıkları: Pacman, hayaletler ve hayalet kişilikleri.

use crate::direction::Direction;
use crate::grid::GridPos;

/// Hayaletin davranış modu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GhostMode {
    /// Kendi köşesine dağılmaya çalışır.
    Scatter,
    /// Pacman'ın peşinden koşar.
    Chase,
    /// Güçlendirici yem yendiğinde korkar; rastgele kaçar.
    Frightened,
    /// Yenildi: evine döner.
    Eaten,
}

impl GhostMode {
    /// Hayalet şu an korku modunda mı?
    pub const fn is_frightened(self) -> bool {
        matches!(self, GhostMode::Frightened)
    }
}

/// Hayaletin karakteri: hedef seçimini ve hızını belirler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GhostPersonality {
    /// Kırmızı hayalet; en hızlıdır, doğrudan peşine gelir.
    Blinky,
    /// Pembe hayalet; 4 hücre önden nişan alır.
    Pinky,
    /// Mavi hayalet; Blinky ile birlikte köşeden köşeye hesap yapar.
    Inky,
    /// Turuncu hayalet; 8 hücreden yakınsa kaçar.
    Clyde,
}

impl GhostPersonality {
    /// Dört hayaletin de sırasıyla.
    pub const ALL: [GhostPersonality; 4] = [
        GhostPersonality::Blinky,
        GhostPersonality::Pinky,
        GhostPersonality::Inky,
        GhostPersonality::Clyde,
    ];

    /// Menzil metnindeki karakterden kişiliği çözer.
    ///
    /// `K` kırmızı (Blinky), `P` pembe (Pinky), `M` mavi (Inky), `T` turuncu (Clyde).
    pub const fn from_char(ch: char) -> Option<Self> {
        match ch {
            'K' => Some(GhostPersonality::Blinky),
            'P' => Some(GhostPersonality::Pinky),
            'M' => Some(GhostPersonality::Inky),
            'T' => Some(GhostPersonality::Clyde),
            _ => None,
        }
    }

    /// Kişiliğin menzil metnindeki karakteri.
    pub const fn char(self) -> char {
        match self {
            GhostPersonality::Blinky => 'K',
            GhostPersonality::Pinky => 'P',
            GhostPersonality::Inky => 'M',
            GhostPersonality::Clyde => 'T',
        }
    }

    /// Hayaletin günlük adı.
    pub const fn name(self) -> &'static str {
        match self {
            GhostPersonality::Blinky => "Blinky",
            GhostPersonality::Pinky => "Pinky",
            GhostPersonality::Inky => "Inky",
            GhostPersonality::Clyde => "Clyde",
        }
    }

    /// Dağılma (scatter) modunda hedeflenen köşe.
    pub const fn scatter_target(self, width: i32, height: i32) -> GridPos {
        match self {
            GhostPersonality::Blinky => GridPos::new(width - 2, 1),
            GhostPersonality::Pinky => GridPos::new(1, 1),
            GhostPersonality::Inky => GridPos::new(width - 2, height - 2),
            GhostPersonality::Clyde => GridPos::new(1, height - 2),
        }
    }

    /// Takip (chase) modunda hedeflenen hücre.
    ///
    /// * Blinky doğrudan Pacman'ın konumunu hedefler.
    /// * Pinky'nin hedefi Pacman'ın konumudur; "4 hücre ön" kayması, Pacman'ın
    ///   baktığı yönü bilmeyi gerektirdiği için `ai` modülünde uygulanır.
    /// * Inky, Blinky'den Pacman'a olan vektörün iki katını hedefler.
    /// * Clyde'nin "yaklaşınca kaç" davranışı kendi konumuna bağlı olduğu için
    ///   `ai` modülünde uygulanır.
    pub fn chase_target(self, pacman: GridPos, blinky_pos: GridPos) -> GridPos {
        match self {
            GhostPersonality::Inky => {
                // Blinky'den Pacman'a olan vektörün iki katı.
                let dx = (pacman.x - blinky_pos.x) * 2;
                let dy = (pacman.y - blinky_pos.y) * 2;
                GridPos::new(pacman.x + dx, pacman.y + dy)
            }
            _ => pacman,
        }
    }

    /// Birim tikte kat edilen hücre sayısı (yüksek = hızlı).
    pub const fn speed(self) -> f32 {
        match self {
            GhostPersonality::Blinky => 1.0,
            GhostPersonality::Pinky => 0.95,
            GhostPersonality::Inky => 0.85,
            GhostPersonality::Clyde => 0.75,
        }
    }
}

/// Pacman'ın durumu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pacman {
    /// Bulunduğu hücre.
    pub pos: GridPos,
    /// Şu anki hareket yönü.
    pub direction: Direction,
    /// Oyuncunun bastığı ama henüz kullanılamayan yön (bekleyen komut).
    pub desired: Direction,
    /// Bir sonraki hücreye geçmek için biriken hareket ilerlemesi.
    pub progress: f32,
}

impl Pacman {
    /// Verilen konumda yeni bir Pacman.
    ///
    /// Pacman klasik oyunda sola bakarak başlar.
    pub fn new(pos: GridPos) -> Self {
        Self {
            pos,
            direction: Direction::Left,
            desired: Direction::None,
            progress: 0.0,
        }
    }
}

/// Hayaletin durumu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    /// Karakteri.
    pub personality: GhostPersonality,
    /// Bulunduğu hücre.
    pub pos: GridPos,
    /// Doğduğu hücre (ölünce buraya döner).
    pub home: GridPos,
    /// Şu anki hareket yönü.
    pub direction: Direction,
    /// Davranış modu.
    pub mode: GhostMode,
    /// Bir sonraki hücreye geçmek için biriken hareket ilerlemesi.
    pub progress: f32,
}

impl Ghost {
    /// Yeni bir hayalet.
    pub fn new(personality: GhostPersonality, pos: GridPos) -> Self {
        Self {
            personality,
            pos,
            home: pos,
            direction: Direction::Left,
            mode: GhostMode::Scatter,
            progress: 0.0,
        }
    }

    /// Hayaletin birim tikte kat ettiği hücre sayısı.
    pub fn speed(&self) -> f32 {
        self.personality.speed()
    }

    /// Hayalet korku modunda mı?
    pub fn is_frightened(&self) -> bool {
        self.mode.is_frightened()
    }

    /// Hayalet yenildi mi (evine dönüyor mu)?
    pub fn is_eaten(&self) -> bool {
        matches!(self.mode, GhostMode::Eaten)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karakter_karsiliklari_tutarli() {
        for personality in GhostPersonality::ALL {
            let ch = personality.char();
            assert_eq!(GhostPersonality::from_char(ch), Some(personality));
        }
        assert_eq!(GhostPersonality::from_char('X'), None);
    }

    #[test]
    fn dagilma_hedefleri_koselerdir() {
        assert_eq!(
            GhostPersonality::Blinky.scatter_target(28, 31),
            GridPos::new(26, 1)
        );
        assert_eq!(GhostPersonality::Pinky.scatter_target(28, 31), GridPos::new(1, 1));
        assert_eq!(
            GhostPersonality::Inky.scatter_target(28, 31),
            GridPos::new(26, 29)
        );
        assert_eq!(
            GhostPersonality::Clyde.scatter_target(28, 31),
            GridPos::new(1, 29)
        );
    }

    #[test]
    fn inky_hedefi_iki_kat_vektordur() {
        let pacman = GridPos::new(10, 10);
        let blinky = GridPos::new(8, 10);
        let target = GhostPersonality::Inky.chase_target(pacman, blinky);
        assert_eq!(target, GridPos::new(14, 10));
    }

    #[test]
    fn hizlar_hayaletin_karakterine_gore_azalir() {
        assert!(GhostPersonality::Blinky.speed() > GhostPersonality::Pinky.speed());
        assert!(GhostPersonality::Pinky.speed() > GhostPersonality::Inky.speed());
        assert!(GhostPersonality::Inky.speed() > GhostPersonality::Clyde.speed());
    }

    #[test]
    fn yeni_varliklar_baslangic_durumunda() {
        let pacman = Pacman::new(GridPos::new(3, 4));
        assert_eq!(pacman.pos, GridPos::new(3, 4));
        assert_eq!(pacman.direction, Direction::Left);
        assert_eq!(pacman.desired, Direction::None);

        let ghost = Ghost::new(GhostPersonality::Inky, GridPos::new(5, 6));
        assert_eq!(ghost.home, GridPos::new(5, 6));
        assert_eq!(ghost.mode, GhostMode::Scatter);
    }
}
