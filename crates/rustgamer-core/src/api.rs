//! Sunucu ile istemci arasındaki API sözleşmeleri.

use serde::{Deserialize, Serialize};

use crate::challenge::ChallengeId;
use crate::enrollment::{ChapterProgress, ChapterStatus};

/// Kayıt isteği.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    /// E-posta adresi.
    pub email: String,
    /// Parola (düz metin; sunucu Argon2 ile özetler).
    pub password: String,
    /// Ekranda gösterilecek ad.
    pub display_name: String,
}

/// Giriş isteği.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    /// E-posta adresi.
    pub email: String,
    /// Parola.
    pub password: String,
}

/// Giriş/kayıt yanıtı.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    /// Oturum jetonu (CLI `Authorization: Bearer` başlığıyla kullanır).
    pub token: String,
    /// Kullanıcı kimliği.
    pub user_id: String,
    /// E-posta adresi.
    pub email: String,
    /// Gösterilecek ad.
    pub display_name: String,
}

/// Hata yanıtı.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    /// Kullanıcıya gösterilebilir hata mesajı.
    pub error: String,
}

/// Katalogdaki bir challenge'ın özeti.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChallengeInfo {
    /// Kimlik.
    pub id: ChallengeId,
    /// Başlık.
    pub title: String,
    /// Özet.
    pub summary: String,
    /// Programlama dili.
    pub language: String,
    /// Kayıt alınabiliyor mu?
    pub enrollable: bool,
    /// Bölüm sayısı.
    pub chapter_count: usize,
}

/// Bir bölümün katalog bilgisi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterInfo {
    /// Bölüm kimliği.
    pub id: String,
    /// Sıra numarası (1'den başlar).
    pub order: u32,
    /// Başlık.
    pub title: String,
    /// Tek cümlelik özet.
    pub summary: String,
    /// Bu bölümde repoya yazılan dosyalar (CLI yerel bölümü bundan tespit eder).
    pub files: Vec<String>,
}

/// Bölümün içeriği (talimatlar + gizli testlerin kaynak kodu).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterView {
    /// Bölüm kimliği.
    pub id: String,
    /// Sıra numarası.
    pub order: u32,
    /// Başlık.
    pub title: String,
    /// Özet.
    pub summary: String,
    /// Markdown talimatlar.
    pub instructions: String,
    /// Test dosyasının kaynak kodu (öğrenciye gösterilir, reposa yazılmaz).
    pub tests_source: String,
    /// Bölümün durumu (yalnızca kayıtlı kullanıcılar için).
    pub status: Option<ChapterStatus>,
    /// Kilitli mi?
    pub locked: bool,
}

/// Repo bilgisi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoInfo {
    /// Repo adı.
    pub name: String,
    /// Klonlanabilir adres.
    pub url: String,
    /// Sağlayıcı (`github` / `local`).
    pub provider: String,
}

/// Challenge kaydı isteği.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrollRequest {
    /// Kayıt olunacak challenge.
    pub challenge: ChallengeId,
}

/// Challenge kaydı yanıtı.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrollResponse {
    /// Kayıt kimliği.
    pub enrollment_id: String,
    /// Kayıt olunan challenge.
    pub challenge: ChallengeId,
    /// Oluşturulan repo.
    pub repo: RepoInfo,
    /// İlk bölümün kimliği.
    pub chapter: String,
    /// Kullanıcının çalıştıracağı ilk komut.
    pub next_command: String,
}

/// Bir kaydın okunabilir görünümü.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrollmentView {
    /// Kayıt kimliği.
    pub id: String,
    /// Challenge.
    pub challenge: ChallengeId,
    /// Repo bilgisi.
    pub repo: RepoInfo,
    /// Şu an açık bölüm.
    pub current_chapter: String,
    /// Bölüm ilerlemeleri.
    pub chapters: Vec<ChapterProgress>,
    /// Geçilen bölüm sayısı.
    pub passed_count: usize,
    /// Toplam bölüm sayısı.
    pub total_chapters: usize,
}

/// Ping isteği: CLI'nın yerel durumunu sunucuya bildirmesi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingRequest {
    /// CLI'nın üzerinde çalıştığı bölüm.
    pub chapter: String,
    /// Yerelde geçen test sayısı (varsa).
    pub local_passed: Option<u32>,
    /// Yerelde toplam test sayısı (varsa).
    pub local_total: Option<u32>,
    /// Mevcut git commit (varsa).
    pub commit: Option<String>,
}

/// Ping yanıtı.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResponse {
    /// Sunucu erişilebilir miydi?
    pub ok: bool,
    /// Kullanıcıya gösterilecek mesaj.
    pub message: String,
    /// Sunucu tarafındaki aktif bölüm.
    pub current_chapter: String,
    /// Bir sonraki açılmış bölüm (varsa).
    pub next_chapter: Option<String>,
    /// Sunucu yeni bölüm kodunu repoya push etti mi?
    pub repository_updated: bool,
    /// Kullanıcının çalıştırması gereken komut (varsa).
    pub command: Option<String>,
}

/// Submit isteği.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitRequest {
    /// Gönderilen bölüm.
    pub chapter: String,
}

/// Tek bir testin sonucu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestOutcome {
    /// Test adı.
    pub name: String,
    /// Geçti mi?
    pub passed: bool,
    /// Hata çıktısından özet (başarısızsa).
    pub detail: Option<String>,
}

/// Submit yanıtı.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitResponse {
    /// Bölüm kimliği.
    pub chapter: String,
    /// Bölümün tüm testleri geçti mi?
    pub passed: bool,
    /// Geçen test sayısı.
    pub passed_count: u32,
    /// Toplam test sayısı.
    pub total_count: u32,
    /// Test sonuçları.
    pub tests: Vec<TestOutcome>,
    /// Derleme hatası (varsa).
    pub compile_error: Option<String>,
    /// Geçildiyse açılan sonraki bölüm.
    pub next_chapter: Option<String>,
    /// Sunucu yeni bölüm kodunu repoya push etti mi?
    pub repository_updated: bool,
    /// Değerlendirme süresi (ms).
    pub duration_ms: u64,
}
