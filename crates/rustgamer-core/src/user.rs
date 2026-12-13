//! Platform kullanıcıları.

use serde::{Deserialize, Serialize};

/// Bir platform kullanıcısı.
///
/// `password_hash` Argon2 PHC formatında saklanır; düz parola hiçbir yerde
/// tutulmaz.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct User {
    /// Kullanıcı kimliği (UUID benzeri rastgele dizgi).
    pub id: String,
    /// E-posta adresi (tekil).
    pub email: String,
    /// Ekranda gösterilen ad.
    pub display_name: String,
    /// Argon2 PHC parola özeti.
    pub password_hash: String,
    /// Kullanıcının GitHub jetonu (repo oluştururken `gh`/`git` bu jetonu kullanır).
    ///
    /// API yanıtlarında asla dışarı verilmez.
    #[serde(default, skip_serializing)]
    pub github_token: Option<String>,
    /// Unix saniye cinsinden kayıt zamanı.
    pub created_at: i64,
}

impl User {
    /// Kullanıcının baş harflerinden oluşan avatar metni.
    pub fn initials(&self) -> String {
        let mut chars = self
            .display_name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(2);
        match (chars.next(), chars.next()) {
            (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
            (Some(a), None) => a.to_uppercase().to_string(),
            _ => self
                .email
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "?".to_string()),
        }
    }
}
