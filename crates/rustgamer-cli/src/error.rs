//! CLI hata tipleri ve çıkış kodları.
//!
//! Her hata sınıfı farklı bir çıkış kodu döndürür; böylece betikler
//! (CI, e2e testleri) hatanın türünü ayırt edebilir.

use std::fmt;

/// Çıkış kodları.
pub mod exit {
    /// Başarılı.
    pub const OK: i32 = 0;
    /// Genel hata.
    pub const FAILURE: i32 = 1;
    /// Kullanım hatası (argüman, eksik bilgi).
    pub const USAGE: i32 = 2;
    /// Ağ / sunucu erişim hatası.
    pub const NETWORK: i32 = 3;
    /// Kayıt bulunamadı.
    pub const NOT_FOUND: i32 = 4;
}

/// CLI hatası.
#[derive(Debug, Clone)]
pub enum CliError {
    /// Kullanım hatası: eksik argüman, geçersiz değer.
    Usage(String),
    /// Oturum hatası: jeton eksik/geçersiz.
    Auth(String),
    /// Ağ hatası: sunucuya ulaşılamadı, zaman aşımı.
    Network(String),
    /// Kayıt bulunamadı (404).
    NotFound(String),
    /// Sunucu hatası (5xx).
    Server(String),
    /// Diğer hatalar.
    Other(String),
}

impl CliError {
    /// Çıkış kodu.
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Usage(_) => exit::USAGE,
            Self::Auth(_) => exit::USAGE,
            Self::Network(_) => exit::NETWORK,
            Self::NotFound(_) => exit::NOT_FOUND,
            Self::Server(_) => exit::FAILURE,
            Self::Other(_) => exit::FAILURE,
        }
    }

    /// Makine okunur hata türü.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Usage(_) => "usage",
            Self::Auth(_) => "auth",
            Self::Network(_) => "network",
            Self::NotFound(_) => "not_found",
            Self::Server(_) => "server",
            Self::Other(_) => "error",
        }
    }

    /// Kullanıcıya gösterilecek ipucu.
    pub fn hint(&self) -> Option<&'static str> {
        match self {
            Self::Usage(_) => Some("yardım için: rustgamer --help"),
            Self::Auth(_) => Some("oturum geçersiz: `rustgamer login` ile tekrar giriş yap"),
            Self::Network(_) => {
                Some("sunucuya ulaşılamadı: `--server` adresini ve sunucunun çalıştığını kontrol et")
            }
            Self::NotFound(_) => Some("kayıt yok: `rustgamer status` ile kayıtlarını listele"),
            Self::Server(_) => Some("sunucu hata döndürdü: biraz sonra tekrar dene"),
            Self::Other(_) => None,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message)
            | Self::Auth(message)
            | Self::Network(message)
            | Self::NotFound(message)
            | Self::Server(message)
            | Self::Other(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CliError {}
