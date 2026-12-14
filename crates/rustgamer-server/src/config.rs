//! Sunucu yapılandırması (ortam değişkenlerinden).

use std::path::{Path, PathBuf};

/// Sunucunun çalışma ayarları.
#[derive(Debug, Clone)]
pub struct Config {
    /// Dinlenecek adres (`host:port`).
    pub bind: String,
    /// Veri dizini (veritabanı burada).
    pub data_dir: PathBuf,
    /// Repo çalışma alanı.
    pub workspace: PathBuf,
    /// Veritabanı dosyası.
    pub db_path: PathBuf,
    /// Repo sağlayıcısı (`local` veya `github`).
    pub provider: String,
    /// Sistem CLI'sinin yolu.
    pub admin_bin: PathBuf,
    /// Challenge içerik dizini.
    pub content_dir: PathBuf,
    /// Oturum geçerlilik süresi (gün).
    pub session_ttl_days: i64,
    /// RustGamer CLI'nın winget paket kimliği.
    pub winget_package_id: String,
    /// GitHub CLI'nın winget paket kimliği.
    pub gh_package_id: String,
    /// Git'in winget paket kimliği.
    pub git_package_id: String,
    /// Rust (rustup) winget paket kimliği.
    pub rust_package_id: String,
    /// Yayımlanmış paketlerin (CLI zip) sunulduğu dizin.
    pub dist_dir: PathBuf,
    /// Platformun herkese açık adresi (indirme bağlantıları için).
    pub public_url: String,
}

impl Config {
    /// Ortam değişkenlerinden yapılandırmayı üretir.
    pub fn from_env() -> Self {
        let data_dir = env_path("RUSTGAMER_DATA_DIR", Path::new("data"));
        let workspace = env_path("RUSTGAMER_WORKSPACE", &data_dir.join("repos"));
        let db_path = env_path("RUSTGAMER_DB", &data_dir.join("db.json"));
        let content_dir = env_path("RUSTGAMER_CONTENT_DIR", &default_content_dir());

        Self {
            bind: std::env::var("RUSTGAMER_BIND").unwrap_or_else(|_| "127.0.0.1:8787".to_string()),
            data_dir,
            workspace,
            db_path,
            provider: std::env::var("RUSTGAMER_REPO_PROVIDER")
                .unwrap_or_else(|_| "local".to_string()),
            admin_bin: admin_bin(),
            content_dir,
            session_ttl_days: 30,
            winget_package_id: env_string("RUSTGAMER_WINGET_ID", "RustGamer.RustGamer"),
            gh_package_id: env_string("RUSTGAMER_GH_WINGET_ID", "GitHub.cli"),
            git_package_id: env_string("RUSTGAMER_GIT_WINGET_ID", "Git.Git"),
            rust_package_id: env_string("RUSTGAMER_RUST_WINGET_ID", "Rustlang.Rustup"),
            dist_dir: env_path("RUSTGAMER_DIST_DIR", Path::new("dist")),
            public_url: env_string("RUSTGAMER_PUBLIC_URL", "http://127.0.0.1:8787"),
        }
    }
}

/// Ortam değişkeninden metin okur; boşsa varsayılanı kullanır.
fn env_string(key: &str, default: &str) -> String {
    match std::env::var(key) {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => default.to_string(),
    }
}

fn env_path(key: &str, default: impl AsRef<Path>) -> PathBuf {
    match std::env::var(key) {
        Ok(value) if !value.trim().is_empty() => PathBuf::from(value),
        _ => default.as_ref().to_path_buf(),
    }
}

/// Sistem CLI'si: önce ortam değişkeni, sonra çalışan ikiliyle aynı dizin.
fn admin_bin() -> PathBuf {
    if let Ok(path) = std::env::var("RUSTGAMER_ADMIN_BIN") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let name = if cfg!(windows) {
                "rustgamer-admin.exe"
            } else {
                "rustgamer-admin"
            };
            let candidate = dir.join(name);
            if candidate.exists() {
                return candidate;
            }
        }
    }
    PathBuf::from("rustgamer-admin")
}

/// Challenge paketinin varsayılan içerik dizini.
fn default_content_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("rustgamer-challenge-pacman")
        .join("content")
}
