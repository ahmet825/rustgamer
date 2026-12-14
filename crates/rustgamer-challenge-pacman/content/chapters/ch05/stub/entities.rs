//! Oyun varlıkları: Pacman, hayaletler ve hayalet kişilikleri.
//!
//! GÖREV: `GhostMode::is_frightened` ve `GhostPersonality` üzerindeki
//! fonksiyonların gövdelerini uygula.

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
    pub fn is_frightened(self) -> bool {
        // TODO: Bölüm 5: is_frightened gövdesini uygula
        todo!()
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
    pub fn from_char(ch: char) -> Option<Self> {
        // TODO: Bölüm 5: from_char gövdesini uygula
        todo!()
    }

    /// Kişiliğin menzil metnindeki karakteri.
    pub fn char(self) -> char {
        // TODO: Bölüm 5: char gövdesini uygula
        todo!()
    }

    /// Hayaletin günlük adı.
    pub fn name(self) -> &'static str {
        // TODO: Bölüm 5: name gövdesini uygula
        todo!()
    }

    /// Dağılma (scatter) modunda hedeflenen köşe.
    ///
    /// Blinky sağ üst, Pinky sol üst, Inky sağ alt, Clyde sol alt köşeyi hedefler.
    pub fn scatter_target(self, width: i32, height: i32) -> GridPos {
        // TODO: Bölüm 5: scatter_target gövdesini uygula
        todo!()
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
        todo!("Bölüm 5: chase_target gövdesini uygula")
    }

    /// Birim tikte kat edilen hücre sayısı (yüksek = hızlı).
    pub fn speed(self) -> f32 {
        // TODO: Bölüm 5: speed gövdesini uygula
        todo!()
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
