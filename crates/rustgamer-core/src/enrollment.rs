//! Kayıt (enrollment) ve bölüm ilerlemesi modelleri.

use serde::{Deserialize, Serialize};

use crate::challenge::ChallengeId;

/// Bir bölümün o anki durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChapterStatus {
    /// Kilitli: önceki bölüm geçilmeden açılmaz.
    Locked,
    /// Açık: çözülebilir.
    Available,
    /// Geçildi: testler başarılı.
    Passed,
}

/// Bir bölümün öğrenci tarafındaki ilerlemesi.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChapterProgress {
    /// Bölüm kimliği (ör. `ch01`).
    pub chapter_id: String,
    /// Bölüm başlığı.
    pub title: String,
    /// Bölümün durumu.
    pub status: ChapterStatus,
    /// Kaç deneme yapıldı.
    pub attempts: u32,
    /// Son denemede geçen test sayısı.
    pub last_passed: Option<u32>,
    /// Son denemede toplam test sayısı.
    pub last_total: Option<u32>,
    /// Bölüm geçildiğinde Unix saniye cinsinden zaman.
    pub completed_at: Option<i64>,
}

impl ChapterProgress {
    /// Yeni, kilitli bir bölüm ilerlemesi.
    pub fn locked(chapter_id: &str, title: &str) -> Self {
        Self {
            chapter_id: chapter_id.to_string(),
            title: title.to_string(),
            status: ChapterStatus::Locked,
            attempts: 0,
            last_passed: None,
            last_total: None,
            completed_at: None,
        }
    }
}

/// Kullanıcının bir challenge'a kaydı.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Enrollment {
    /// Kayıt kimliği.
    pub id: String,
    /// Sahibi olan kullanıcının kimliği.
    pub user_id: String,
    /// Kayıt olunan challenge.
    pub challenge: ChallengeId,
    /// GitHub (veya yerel) depoda oluşturulan repo adı.
    pub repo_name: String,
    /// Klonlanabilir repo adresi.
    pub repo_url: String,
    /// Kullanılan repo sağlayıcısı (`github` veya `local`).
    pub provider: String,
    /// Platformun bu kaydı tuttuğu çalışma dizini.
    pub work_dir: String,
    /// Şu an açık olan bölüm.
    pub current_chapter: String,
    /// Bölüm ilerlemeleri (sıralı).
    pub chapters: Vec<ChapterProgress>,
    /// Kayıt zamanı (Unix saniye).
    pub created_at: i64,
}

impl Enrollment {
    /// Bölüm kimliğine göre ilerleme kaydı.
    pub fn chapter(&self, chapter_id: &str) -> Option<&ChapterProgress> {
        self.chapters.iter().find(|c| c.chapter_id == chapter_id)
    }

    /// Bölüm kimliğine göre ilerleme kaydı (değiştirilebilir).
    pub fn chapter_mut(&mut self, chapter_id: &str) -> Option<&mut ChapterProgress> {
        self.chapters.iter_mut().find(|c| c.chapter_id == chapter_id)
    }

    /// Geçilmiş bölüm sayısı.
    pub fn passed_count(&self) -> usize {
        self.chapters
            .iter()
            .filter(|c| c.status == ChapterStatus::Passed)
            .count()
    }
}
