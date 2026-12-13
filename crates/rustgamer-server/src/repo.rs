//! Sistem CLI'sine (rustgamer-admin) köprü.
//!
//! Sunucu git/GitHub komutlarını kendisi çalıştırmaz; hepsi sistem CLI'sinin
//! içinde toplanmıştır. Bu modül o CLI'yi çağırır ve JSON çıktısını çözümler.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

/// Sistem CLI'sinin döndürdüğü repo durumu.
#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct RepoState {
    /// Repo adı.
    pub repo_name: String,
    /// Klonlanabilir adres.
    pub repo_url: String,
    /// Sağlayıcı.
    pub provider: String,
    /// Çalışma kopyasının yolu.
    pub work_dir: String,
    /// Oluşturulan commit.
    #[serde(default)]
    pub commit: Option<String>,
    /// Push yapıldı mı?
    #[serde(default)]
    pub pushed: bool,
}

/// Sistem CLI'sine çağrı yapan köprü.
#[derive(Debug, Clone)]
pub struct AdminBridge {
    /// CLI ikilisinin yolu.
    pub bin: PathBuf,
    /// Repo çalışma alanı.
    pub workspace: PathBuf,
    /// Repo sağlayıcısı.
    pub provider: String,
}

impl AdminBridge {
    /// Yeni köprü oluşturur.
    pub fn new(bin: PathBuf, workspace: PathBuf, provider: String) -> Self {
        Self {
            bin,
            workspace,
            provider,
        }
    }

    /// Yeni repo kurar ve verilen dosyaları içine koyar.
    pub async fn create(
        &self,
        user: &str,
        challenge: &str,
        repo_name: &str,
        files: &PathBuf,
        title: &str,
        token: Option<&str>,
    ) -> Result<RepoState> {
        let mut args = vec![
            "repo".to_string(),
            "create".to_string(),
            "--user".to_string(),
            user.to_string(),
            "--challenge".to_string(),
            challenge.to_string(),
            "--repo-name".to_string(),
            repo_name.to_string(),
            "--provider".to_string(),
            self.provider.clone(),
            "--workspace".to_string(),
            self.workspace.to_string_lossy().to_string(),
            "--files".to_string(),
            files.to_string_lossy().to_string(),
            "--title".to_string(),
            title.to_string(),
        ];
        if let Some(token) = token {
            args.push("--token".to_string());
            args.push(token.to_string());
        }
        self.run(&args).await
    }

    /// Var olan repoya dosya push eder.
    pub async fn push(
        &self,
        user: &str,
        repo_name: &str,
        files: &PathBuf,
        message: &str,
        token: Option<&str>,
    ) -> Result<RepoState> {
        let mut args = vec![
            "repo".to_string(),
            "push".to_string(),
            "--user".to_string(),
            user.to_string(),
            "--repo-name".to_string(),
            repo_name.to_string(),
            "--provider".to_string(),
            self.provider.clone(),
            "--workspace".to_string(),
            self.workspace.to_string_lossy().to_string(),
            "--files".to_string(),
            files.to_string_lossy().to_string(),
            "--message".to_string(),
            message.to_string(),
        ];
        if let Some(token) = token {
            args.push("--token".to_string());
            args.push(token.to_string());
        }
        self.run(&args).await
    }

    /// Repoyu klonlar.
    pub async fn clone(&self, url: &str, dest: &PathBuf, token: Option<&str>) -> Result<RepoState> {
        let mut args = vec![
            "repo".to_string(),
            "clone".to_string(),
            "--url".to_string(),
            url.to_string(),
            "--dest".to_string(),
            dest.to_string_lossy().to_string(),
        ];
        if let Some(token) = token {
            args.push("--token".to_string());
            args.push(token.to_string());
        }
        self.run(&args).await
    }

    async fn run(&self, args: &[String]) -> Result<RepoState> {
        let output = tokio::time::timeout(
            Duration::from_secs(180),
            Command::new(&self.bin)
                .args(args)
                .stdin(Stdio::null())
                .output(),
        )
        .await
        .context("sistem CLI'si zaman aşımına uğradı")?
        .with_context(|| format!("{} çalıştırılamadı", self.bin.display()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            bail!(
                "sistem CLI'si başarısız ({}): {}",
                output.status,
                if stderr.is_empty() {
                    String::from_utf8_lossy(&output.stdout).trim().to_string()
                } else {
                    stderr
                }
            );
        }

        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        serde_json::from_str(&stdout).with_context(|| {
            format!("sistem CLI'si çıktısı çözümlenemedi: {stdout}")
        })
    }
}
