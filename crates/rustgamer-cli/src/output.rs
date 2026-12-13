//! Çıktı biçimlendirme: insan okunur metin veya makine okunur JSON.

use serde_json::Value;

/// Çıktı biçimi.
#[derive(Debug, Clone, Copy)]
pub struct Output {
    /// JSON modu açık mı?
    pub json: bool,
}

impl Output {
    /// Yeni çıktı biçimi.
    pub fn new(json: bool) -> Self {
        Self { json }
    }

    /// İnsan okunur satır yazar (JSON modunda bastırılır).
    pub fn line(&self, text: &str) {
        if !self.json {
            println!("{text}");
        }
    }

    /// Boş satır yazar.
    pub fn blank(&self) {
        if !self.json {
            println!();
        }
    }

    /// Makine okunur çıktı yazar (sadece JSON modunda).
    pub fn json(&self, value: &Value) {
        if self.json {
            let raw = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
            println!("{raw}");
        }
    }
}
