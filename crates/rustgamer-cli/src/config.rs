//! CLI yapılandırma dosyaları.
//!
//! Global yapılandırma `~/.rustgamer/config.json`, proje yapılandırması ise
//! klonlanan repodaki `.rustgamer.json` dosyasında tutulur. Yazma işlemi
//! yarım kalmış dosya bırakmamak için önce geçici dosyaya yazılır.

use crate::error::CliError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Global yapılandırma (`~/.rustgamer/config.json`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalConfig {
    /// Platform adresi.
    #[serde(default)]
    pub server: String,
    /// Oturum jetonu.
    #[serde(default)]
    pub token: String,
    /// Giriş yapılan e-posta.
    #[serde(default)]
    pub email: String,
    /// Kullanıcı adı.
    #[serde(default)]
    pub display_name: String,
}

impl GlobalConfig {
    /// Yapılandırma dosyasının yolu.
    ///
    /// `RUSTGAMER_HOME` verilirse o dizin kullanılır (CI ve birden çok hesap
    /// için; `USERPROFILE` değiştirmek Windows'ta rustup kurulumlarını bozar).
    pub fn path() -> PathBuf {
        if let Ok(home) = std::env::var("RUSTGAMER_HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home.trim()).join("config.json");
            }
        }
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        home.join(".rustgamer").join("config.json")
    }

    /// Yapılandırmayı okur; yoksa boş döner.
    pub fn load() -> Result<Self, CliError> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(&path)
            .map_err(|err| CliError::Other(format!("{} okunamadı: {err}", path.display())))?;
        serde_json::from_str(&raw)
            .map_err(|err| CliError::Other(format!("{} çözümlenemedi: {err}", path.display())))
    }

    /// Yapılandırmayı yazar.
    pub fn save(&self) -> Result<(), CliError> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                CliError::Other(format!("{} oluşturulamadı: {err}", parent.display()))
            })?;
        }
        let raw = serde_json::to_string_pretty(self)
            .map_err(|err| CliError::Other(format!("yapılandırma yazılamadı: {err}")))?;
        write_atomic(&path, &raw)
    }

    /// Oturum jetonunu siler (`logout`).
    pub fn clear_token(&mut self) -> bool {
        if self.token.trim().is_empty() {
            return false;
        }
        self.token.clear();
        true
    }
}

/// Proje içi yapılandırma (klonlanan repodaki `.rustgamer.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    /// Platform adresi.
    #[serde(default)]
    pub server: String,
    /// Kayıt kimliği.
    pub enrollment_id: String,
    /// Challenge kimliği.
    pub challenge: String,
    /// Repo adresi.
    pub repo_url: String,
    /// Repo adı.
    pub repo_name: String,
    /// Yerelde bulunulan bölüm.
    pub current_chapter: String,
}

impl ProjectConfig {
    /// Proje yapılandırma dosyasının yolu.
    pub fn path(dir: &Path) -> PathBuf {
        dir.join(".rustgamer.json")
    }

    /// Proje yapılandırmasını okur.
    pub fn load(dir: &Path) -> Result<Self, CliError> {
        let path = Self::path(dir);
        let raw = std::fs::read_to_string(&path).map_err(|err| {
            CliError::Usage(format!(
                "{} bulunamadı (proje dizininde misin?): {err}",
                path.display()
            ))
        })?;
        serde_json::from_str(&raw)
            .map_err(|err| CliError::Other(format!("{} çözümlenemedi: {err}", path.display())))
    }

    /// Proje yapılandırmasını yazar.
    pub fn save(&self, dir: &Path) -> Result<(), CliError> {
        let path = Self::path(dir);
        let raw = serde_json::to_string_pretty(self)
            .map_err(|err| CliError::Other(format!("yapılandırma yazılamadı: {err}")))?;
        write_atomic(&path, &raw)
    }
}

/// Verilen dizinden yukarı doğru `.rustgamer.json` arar.
pub fn find_project_dir(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start.to_path_buf());
    while let Some(dir) = current {
        if ProjectConfig::path(&dir).exists() {
            return Some(dir);
        }
        current = dir.parent().map(|p| p.to_path_buf());
    }
    None
}

/// Dosyayı önce geçici dosyaya yazar, sonra yerine taşır.
///
/// Yarım yazılmış bir yapılandırma dosyası CLI'nın kullanılmaz hâle gelmesine
/// yol açabileceği için yazma sırasında eski dosya korunur.
fn write_atomic(path: &Path, contents: &str) -> Result<(), CliError> {
    let parent = path
        .parent()
        .ok_or_else(|| CliError::Other(format!("{} için üst dizin yok", path.display())))?;
    std::fs::create_dir_all(parent)
        .map_err(|err| CliError::Other(format!("{} oluşturulamadı: {err}", parent.display())))?;

    let temp = path.with_extension("tmp");
    std::fs::write(&temp, contents)
        .map_err(|err| CliError::Other(format!("{} yazılamadı: {err}", temp.display())))?;

    match std::fs::rename(&temp, path) {
        Ok(()) => Ok(()),
        Err(_err) => {
            // Windows'ta hedef dosya varsa yeniden adlandırma başarısız olur.
            let backup = path.with_extension("bak");
            let had_old = path.exists();
            if had_old {
                let _ = std::fs::remove_file(&backup);
                std::fs::rename(path, &backup).map_err(|err| {
                    let _ = std::fs::remove_file(&temp);
                    CliError::Other(format!("{} yazılamadı: {err}", path.display()))
                })?;
            }
            match std::fs::rename(&temp, path) {
                Ok(()) => {
                    let _ = std::fs::remove_file(&backup);
                    Ok(())
                }
                Err(err) => {
                    if had_old {
                        let _ = std::fs::rename(&backup, path);
                    }
                    let _ = std::fs::remove_file(&temp);
                    Err(CliError::Other(format!("{} yazılamadı: {err}", path.display())))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proje_dizini_ust_duzerlerde_bulunur() {
        let dir = std::env::temp_dir().join("rustgamer-test-proje");
        let _ = std::fs::remove_dir_all(&dir);
        let nested = dir.join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(
            ProjectConfig::path(&dir),
            r#"{"server":"http://x","enrollment_id":"e","challenge":"pacman","repo_url":"u","repo_name":"n","current_chapter":"ch01"}"#,
        )
        .unwrap();

        let found = find_project_dir(&nested).expect("proje bulunmalı");
        assert_eq!(found, dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn proje_yapilandirmasi_kaydedilir_ve_okunur() {
        let dir = std::env::temp_dir().join("rustgamer-test-proje-config");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let config = ProjectConfig {
            server: "http://127.0.0.1:8787".into(),
            enrollment_id: "abc".into(),
            challenge: "pacman".into(),
            repo_url: "http://repo".into(),
            repo_name: "repo".into(),
            current_chapter: "ch01".into(),
        };
        config.save(&dir).unwrap();
        let loaded = ProjectConfig::load(&dir).unwrap();
        assert_eq!(loaded.enrollment_id, "abc");
        assert_eq!(loaded.current_chapter, "ch01");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn global_yapilandirmada_jeton_temizleme() {
        let mut config = GlobalConfig {
            token: "abc".into(),
            ..Default::default()
        };
        assert!(config.clear_token());
        assert!(config.token.is_empty());
        assert!(!config.clear_token());
    }
}
