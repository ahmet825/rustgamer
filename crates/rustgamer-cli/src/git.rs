//! Git yardımcıları.
//!
//! Hatalar kullanıcıya anlaşılır Türkçe mesajlarla döner; eksik araçlar
//! için winget kurulum komutu önerilir.

use crate::error::CliError;
use std::path::Path;
use std::process::{Command, Output as ProcessOutput};

/// Git'in kurulu olduğunu doğrular.
pub fn ensure_git() -> Result<(), CliError> {
    match Command::new("git").arg("--version").output() {
        Ok(out) if out.status.success() => Ok(()),
        _ => Err(CliError::Usage(
            "git bulunamadı. Kurulum: winget install --id Git.Git -e".to_string(),
        )),
    }
}

/// `cargo` kurulu mu?
pub fn cargo_version() -> Option<String> {
    let out = Command::new("cargo").arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

/// Dizin bir git deposu mu?
pub fn is_repo(dir: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--git-dir"])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

/// Depodaki `git` sürümü.
pub fn version() -> Option<String> {
    let out = Command::new("git").arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Kısa commit kimliği.
pub fn head(dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

/// Repoyu klonlar.
pub fn clone(url: &str, target: &Path) -> Result<(), CliError> {
    let out = Command::new("git")
        .arg("clone")
        .arg(url)
        .arg(target)
        .output()
        .map_err(|err| CliError::Other(format!("git çalıştırılamadı: {err}")))?;
    if !out.status.success() {
        return Err(CliError::Other(format!(
            "git clone başarısız: {}",
            stderr(&out)
        )));
    }
    Ok(())
}

/// Tüm değişiklikleri commit eder; değişiklik yoksa `false` döner.
pub fn commit_all(dir: &Path, message: &str) -> Result<bool, CliError> {
    let add = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["add", "-A"])
        .status()
        .map_err(|err| CliError::Other(format!("git add çalıştırılamadı: {err}")))?;
    if !add.success() {
        return Err(CliError::Other("git add başarısız".to_string()));
    }

    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=RustGamer CLI",
            "-c",
            "user.email=cli@rustgamer.local",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            message,
        ])
        .output()
        .map_err(|err| CliError::Other(format!("git commit çalıştırılamadı: {err}")))?;

    if !out.status.success() {
        let stderr = stderr(&out);
        if stderr.contains("nothing to commit") || stderr.contains("nothing added to commit") {
            return Ok(false);
        }
        return Err(CliError::Other(format!("git commit başarısız: {stderr}")));
    }
    Ok(true)
}

/// Uzak depodaki yeni bölüm kodunu çeker.
pub fn pull(dir: &Path) -> Result<(), CliError> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["pull", "--rebase", "--autostash"])
        .output()
        .map_err(|err| CliError::Other(format!("git pull çalıştırılamadı: {err}")))?;
    if !out.status.success() {
        return Err(CliError::Other(format!("git pull başarısız: {}", stderr(&out))));
    }
    Ok(())
}

/// Değişiklikleri uzak depoya gönderir.
pub fn push(dir: &Path) -> Result<(), CliError> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("push")
        .output()
        .map_err(|err| CliError::Other(format!("git push çalıştırılamadı: {err}")))?;
    if !out.status.success() {
        return Err(CliError::Other(format!("git push başarısız: {}", stderr(&out))));
    }
    Ok(())
}

/// Komut çıktısının standart hata metni.
fn stderr(out: &ProcessOutput) -> String {
    let text = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if text.is_empty() {
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    } else {
        text
    }
}
