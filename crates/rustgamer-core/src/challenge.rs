//! Coding challenge kimlikleri ve statik kataloğu.

use serde::{Deserialize, Serialize};

/// Platformda sunulan coding challenge'lar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChallengeId {
    /// Klasik Pacman.
    Pacman,
    /// Snake (yayında).
    Snake,
    /// Pong (yayında).
    Pong,
}

impl ChallengeId {
    /// Kimliğin makine tarafında kullanılan kısa yazımı.
    pub const fn as_str(self) -> &'static str {
        match self {
            ChallengeId::Pacman => "pacman",
            ChallengeId::Snake => "snake",
            ChallengeId::Pong => "pong",
        }
    }

    /// Metinden kimlik çözer.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "pacman" => Some(ChallengeId::Pacman),
            "snake" => Some(ChallengeId::Snake),
            "pong" => Some(ChallengeId::Pong),
            _ => None,
        }
    }

    /// Challenge'ın görünen başlığı.
    pub const fn title(self) -> &'static str {
        match self {
            ChallengeId::Pacman => "Klasik Pacman",
            ChallengeId::Snake => "Snake",
            ChallengeId::Pong => "Pong",
        }
    }

    /// Challenge'ın tek cümlelik özeti.
    pub const fn summary(self) -> &'static str {
        match self {
            ChallengeId::Pacman => {
                "Arcade Pacman'ın ızgara mantığını, hayalet yapay zekâsını ve oyun döngüsünü \
                 sıfırdan Rust ile yaz."
            }
            ChallengeId::Snake => "Yılan oyununu hareket ve çarpışma mantığıyla uygula.",
            ChallengeId::Pong => "Raket ve top fiziğini gerçek zamanlı bir döngüde uygula.",
        }
    }

    /// Challenge'ın programlama dili.
    pub const fn language(self) -> &'static str {
        "rust"
    }

    /// Challenge şu anda kayıt alabiliyor mu?
    ///
    /// Snake ve Pong kataloğu tamamlanmış durumda ama içerikleri henüz
    /// hazırlanmadığı için kayıt kapalıdır.
    pub const fn is_enrollable(self) -> bool {
        matches!(self, ChallengeId::Pacman)
    }

    /// Katalogdaki sıra numarası.
    pub const fn order(self) -> u8 {
        match self {
            ChallengeId::Pacman => 0,
            ChallengeId::Snake => 1,
            ChallengeId::Pong => 2,
        }
    }
}

/// Katalogdaki tüm challenge'lar (sıralı).
pub const CHALLENGES: [ChallengeId; 3] =
    [ChallengeId::Pacman, ChallengeId::Snake, ChallengeId::Pong];
