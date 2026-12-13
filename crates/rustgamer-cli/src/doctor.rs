//! Ortam teşhisi (`rustgamer doctor`).
//!
//! Öğrencinin kurulumunu tek komutta doğrular: yapılandırma, oturum, git,
//! cargo, sunucu erişimi ve proje dizini.

use crate::commands::Ctx;
use crate::config::{find_project_dir, GlobalConfig, ProjectConfig};
use crate::error::CliError;
use crate::git;
use rustgamer_core::api::ChallengeInfo;
use serde_json::{json, Value};
use std::time::Instant;

/// Tek bir kontrolün sonucu.
struct Check {
    /// Kontrol adı.
    name: &'static str,
    /// Durum: `ok`, `warn` veya `fail`.
    status: &'static str,
    /// Kısa açıklama.
    detail: String,
}

impl Check {
    /// Başarılı kontrol.
    fn ok(name: &'static str, detail: impl Into<String>) -> Self {
        Self {
            name,
            status: "ok",
            detail: detail.into(),
        }
    }

    /// Uyarı seviyesinde kontrol.
    fn warn(name: &'static str, detail: impl Into<String>) -> Self {
        Self {
            name,
            status: "warn",
            detail: detail.into(),
        }
    }

    /// Hata seviyesinde kontrol.
    fn fail(name: &'static str, detail: impl Into<String>) -> Self {
        Self {
            name,
            status: "fail",
            detail: detail.into(),
        }
    }
}

/// Teşhis çalıştırır; sonuçları yazar.
pub fn run(ctx: &Ctx, project: Option<std::path::PathBuf>) -> Result<(), CliError> {
    let mut checks: Vec<Check> = Vec::new();

    // 1) Yapılandırma dosyası.
    let config_path = GlobalConfig::path();
    if config_path.exists() {
        checks.push(Check::ok(
            "yapılandırma",
            format!("{}", config_path.display()),
        ));
    } else {
        checks.push(Check::warn(
            "yapılandırma",
            format!("{} (henüz oluşmadı)", config_path.display()),
        ));
    }

    // 2) Oturum jetonu.
    if ctx.token.trim().is_empty() {
        checks.push(Check::warn("oturum", "giriş yapılmamış (rustgamer login)"));
    } else {
        checks.push(Check::ok("oturum", "jeton var"));
    }

    // 3) Git.
    match git::version() {
        Some(version) => checks.push(Check::ok("git", version)),
        None => checks.push(Check::fail(
            "git",
            "kurulu değil — winget install --id Git.Git -e",
        )),
    }

    // 4) Cargo (challenge testleri için).
    match git::cargo_version() {
        Some(version) => checks.push(Check::ok("cargo", version)),
        None => checks.push(Check::warn(
            "cargo",
            "kurulu değil — winget install --id Rustlang.Rustup -e",
        )),
    }

    // 5) Sunucu erişimi.
    let started = Instant::now();
    match ctx.client().and_then(|client| client.get::<Vec<ChallengeInfo>>("/api/v1/challenges")) {
        Ok(challenges) => {
            let elapsed = started.elapsed().as_millis();
            checks.push(Check::ok(
                "sunucu",
                format!("{} ({} ms, {} challenge)", ctx.server, elapsed, challenges.len()),
            ));
        }
        Err(err) => checks.push(Check::fail("sunucu", err.to_string())),
    }

    // 6) Proje dizini.
    let located = match project {
        Some(dir) => Some(dir),
        None => std::env::current_dir()
            .ok()
            .and_then(|cwd| find_project_dir(&cwd)),
    };
    match located {
        Some(dir) => {
            let chapter = ProjectConfig::load(&dir)
                .map(|config| config.current_chapter)
                .unwrap_or_else(|_| "bilinmiyor".to_string());
            checks.push(Check::ok(
                "proje",
                format!("{} (aktif bölüm: {chapter})", dir.display()),
            ));
        }
        None => checks.push(Check::warn(
            "proje",
            "bulunamadı — `rustgamer download` sonrası repo içinde çalıştır",
        )),
    }

    // Çıktı.
    let failures = checks.iter().filter(|c| c.status == "fail").count();
    let warnings = checks.iter().filter(|c| c.status == "warn").count();

    for check in &checks {
        let mark = match check.status {
            "ok" => "✓",
            "warn" => "!",
            _ => "✗",
        };
        ctx.out
            .line(&format!("{mark} {:<12} {}", check.name, check.detail));
    }

    let payload = json!({
        "ok": failures == 0,
        "server": ctx.server,
        "failures": failures,
        "warnings": warnings,
        "checks": checks.iter().map(|c| json!({
            "name": c.name,
            "status": c.status,
            "detail": c.detail,
        })).collect::<Vec<Value>>(),
    });
    ctx.out.json(&payload);

    if failures > 0 {
        return Err(CliError::Other(format!(
            "{failures} kontrol başarısız (yukarıya bak)"
        )));
    }
    Ok(())
}
