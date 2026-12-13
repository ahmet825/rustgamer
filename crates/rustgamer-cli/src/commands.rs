//! Komut uygulamaları.

use crate::client::ApiClient;
use crate::config::{find_project_dir, GlobalConfig, ProjectConfig};
use crate::error::CliError;
use crate::git;
use crate::output::Output;
use rustgamer_core::api::{
    AuthResponse, ChapterInfo, EnrollmentView, LoginRequest, PingRequest, PingResponse,
    SubmitRequest, SubmitResponse,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Komutların ortak bağlamı.
pub struct Ctx {
    /// Platform adresi.
    pub server: String,
    /// Oturum jetonu.
    pub token: String,
    /// Global yapılandırma.
    pub global: GlobalConfig,
    /// Çıktı biçimi.
    pub out: Output,
    /// İstek zaman aşımı.
    pub timeout: Duration,
    /// Yeniden deneme sayısı.
    pub retries: u32,
    /// Sunucu adresi komut satırından açıkça verildi mi?
    pub server_explicit: bool,
}

impl Ctx {
    /// API istemcisi üretir.
    pub fn client(&self) -> Result<ApiClient, CliError> {
        ApiClient::new(&self.server, &self.token, self.timeout, self.retries)
    }

    /// Oturum jetonu zorunlu mu?
    fn require_token(&self) -> Result<(), CliError> {
        if self.token.trim().is_empty() {
            return Err(CliError::Auth(
                "giriş yapılmamış. Önce `rustgamer login` çalıştır.".to_string(),
            ));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// login
// ---------------------------------------------------------------------------

/// Platforma giriş yapar ve jetonu kaydeder.
pub fn login(
    ctx: &mut Ctx,
    email: Option<String>,
    password: Option<String>,
    password_stdin: bool,
) -> Result<(), CliError> {
    let email = email
        .or_else(|| env_non_empty("RUSTGAMER_EMAIL"))
        .ok_or_else(|| {
            CliError::Usage(
                "e-posta verilmedi: --email ya da RUSTGAMER_EMAIL".to_string(),
            )
        })?;

    let password = if password_stdin {
        read_password_from_stdin()?
    } else {
        password
            .or_else(|| env_non_empty("RUSTGAMER_PASSWORD"))
            .ok_or_else(|| {
                CliError::Usage(
                    "parola verilmedi: --password, --password-stdin ya da RUSTGAMER_PASSWORD"
                        .to_string(),
                )
            })?
    };

    let client = ctx.client()?;
    let response: AuthResponse = client.post(
        "/api/v1/auth/login",
        &LoginRequest {
            email: email.clone(),
            password,
        },
    )?;

    let mut updated = ctx.global.clone();
    updated.server = ctx.server.clone();
    updated.token = response.token.clone();
    updated.email = response.email.clone();
    updated.display_name = response.display_name.clone();
    updated.save()?;

    ctx.token = response.token.clone();
    ctx.global = updated;

    ctx.out.line(&format!("giriş yapıldı: {}", response.display_name));
    ctx.out.line(&format!(
        "jeton kaydedildi: {}",
        GlobalConfig::path().display()
    ));
    ctx.out.line("sonraki adım: rustgamer download");
    ctx.out.json(&json!({
        "ok": true,
        "email": response.email,
        "display_name": response.display_name,
        "server": ctx.server,
        "config": GlobalConfig::path().display().to_string(),
    }));
    Ok(())
}

// ---------------------------------------------------------------------------
// logout
// ---------------------------------------------------------------------------

/// Oturum jetonunu siler.
pub fn logout(ctx: &mut Ctx) -> Result<(), CliError> {
    let mut updated = ctx.global.clone();
    let removed = updated.clear_token();
    updated.save()?;
    ctx.token.clear();

    if removed {
        ctx.out.line("çıkış yapıldı: oturum jetonu silindi");
    } else {
        ctx.out.line("zaten giriş yapılmamış");
    }
    ctx.out.json(&json!({ "ok": true, "token_removed": removed }));
    Ok(())
}

// ---------------------------------------------------------------------------
// whoami
// ---------------------------------------------------------------------------

/// Giriş yapılan hesabı gösterir.
pub fn whoami(ctx: &Ctx) -> Result<(), CliError> {
    ctx.require_token()?;
    let client = ctx.client()?;
    let response: AuthResponse = client.get("/api/v1/me")?;

    ctx.out
        .line(&format!("e-posta     : {}", response.email));
    ctx.out
        .line(&format!("ad          : {}", response.display_name));
    ctx.out.line(&format!("sunucu      : {}", ctx.server));
    ctx.out.json(&json!({
        "email": response.email,
        "display_name": response.display_name,
        "server": ctx.server,
    }));
    Ok(())
}

// ---------------------------------------------------------------------------
// download
// ---------------------------------------------------------------------------

/// Starter kodu indirir (tek seferlik).
pub fn download(
    ctx: &Ctx,
    dir: Option<PathBuf>,
    challenge: Option<String>,
    force: bool,
) -> Result<(), CliError> {
    ctx.require_token()?;
    git::ensure_git()?;

    let client = ctx.client()?;
    let enrollments: Vec<EnrollmentView> = client.get("/api/v1/enrollments")?;
    if enrollments.is_empty() {
        return Err(CliError::Usage(
            "bu hesapta hiç challenge kaydı yok; önce web sayfasından kayıt ol".to_string(),
        ));
    }

    let enrollment = match &challenge {
        Some(wanted) => enrollments
            .iter()
            .find(|e| e.challenge.as_str() == wanted)
            .ok_or_else(|| CliError::NotFound(format!("'{wanted}' challenge kaydı bulunamadı")))?,
        None => &enrollments[0],
    };

    let target = dir.unwrap_or_else(|| PathBuf::from(&enrollment.repo.name));
    if target.exists() {
        if ProjectConfig::path(&target).exists() {
            if !force {
                return Err(CliError::Usage(format!(
                    "{} zaten indirilmiş. İndirme tek seferliktir; yeni bölüm için `git pull` yap.",
                    target.display()
                )));
            }
            ctx.out
                .line(&format!("{} zaten indirilmiş; yapılandırma tazeleniyor", target.display()));
        } else {
            let count = std::fs::read_dir(&target)
                .map(|entries| entries.count())
                .unwrap_or_default();
            if count > 0 {
                return Err(CliError::Usage(format!(
                    "{} dizini boş değil",
                    target.display()
                )));
            }
        }
    }

    if !target.exists() {
        ctx.out.line(&format!("klonlanıyor: {}", enrollment.repo.url));
        git::clone(&enrollment.repo.url, &target)?;
        if !git::is_repo(&target) {
            return Err(CliError::Other(format!(
                "{} bir git deposu değil; klon başarısız olmuş olabilir",
                target.display()
            )));
        }
    }

    let project = ProjectConfig {
        server: ctx.server.clone(),
        enrollment_id: enrollment.id.clone(),
        challenge: enrollment.challenge.as_str().to_string(),
        repo_url: enrollment.repo.url.clone(),
        repo_name: enrollment.repo.name.clone(),
        current_chapter: enrollment.current_chapter.clone(),
    };
    project.save(&target)?;

    ctx.out.line(&format!("tamam: {}", target.display()));
    ctx.out
        .line(&format!("aktif bölüm: {}", enrollment.current_chapter));
    ctx.out.blank();
    ctx.out.line("sonraki adımlar:");
    ctx.out.line(&format!("  cd {}", target.display()));
    ctx.out.line("  cargo test");
    ctx.out.line("  rustgamer ping");
    ctx.out.line("  rustgamer submit");
    ctx.out.json(&json!({
        "ok": true,
        "dir": target.display().to_string(),
        "enrollment_id": enrollment.id,
        "challenge": enrollment.challenge.as_str(),
        "repo": enrollment.repo.url,
        "current_chapter": enrollment.current_chapter,
    }));
    Ok(())
}

// ---------------------------------------------------------------------------
// ping
// ---------------------------------------------------------------------------

/// Yerel ilerlemeyi sunucuya bildirir.
pub fn ping(ctx: &Ctx, project: Option<PathBuf>) -> Result<(), CliError> {
    ctx.require_token()?;
    let dir = locate_project(project)?;
    let project_config = ProjectConfig::load(&dir)?;
    let server = project_server(ctx, &project_config);
    let client = ApiClient::new(&server, &ctx.token, ctx.timeout, ctx.retries)?;

    let chapter = detect_chapter(&client, &project_config, &dir)?;
    let response: PingResponse = client.post(
        &format!("/api/v1/enrollments/{}/ping", project_config.enrollment_id),
        &PingRequest {
            chapter: chapter.clone(),
            local_passed: None,
            local_total: None,
            commit: git::head(&dir),
        },
    )?;

    ctx.out.line(&response.message);
    if let Some(command) = &response.command {
        ctx.out.blank();
        ctx.out.line(&format!("  {command}"));
    }
    ctx.out.json(&json!({
        "ok": response.ok,
        "message": response.message,
        "chapter": response.current_chapter,
        "repository_updated": response.repository_updated,
        "command": response.command,
    }));
    Ok(())
}

// ---------------------------------------------------------------------------
// submit
// ---------------------------------------------------------------------------

/// Çözümü gönderir ve bölüm testlerini çalıştırır.
pub fn submit(
    ctx: &Ctx,
    chapter: Option<String>,
    project: Option<PathBuf>,
    pull: bool,
) -> Result<(), CliError> {
    ctx.require_token()?;
    let dir = locate_project(project)?;
    let mut project_config = ProjectConfig::load(&dir)?;
    let server = project_server(ctx, &project_config);
    let client = ApiClient::new(&server, &ctx.token, ctx.timeout, ctx.retries)?;

    let chapter = match chapter {
        Some(chapter) => chapter,
        None => detect_chapter(&client, &project_config, &dir)?,
    };

    if let Err(err) = push_changes(&dir, &chapter) {
        ctx.out
            .line(&format!("uyarı: git push başarısız ({err}). Sunucu eski hâli görecek."));
    }

    ctx.out.line(&format!("{chapter} bölümü gönderiliyor..."));
    let response: SubmitResponse = client.post(
        &format!(
            "/api/v1/enrollments/{}/submit",
            project_config.enrollment_id
        ),
        &SubmitRequest {
            chapter: chapter.clone(),
        },
    )?;

    if let Some(error) = &response.compile_error {
        ctx.out.blank();
        ctx.out.line("derleme hatası:");
        ctx.out.line(error);
        ctx.out.json(&json!({
            "ok": false,
            "chapter": response.chapter,
            "compile_error": error,
        }));
        return Ok(());
    }

    ctx.out.blank();
    for test in &response.tests {
        let mark = if test.passed { "✓" } else { "✗" };
        ctx.out.line(&format!("  {mark} {}", test.name));
        if !test.passed {
            if let Some(detail) = &test.detail {
                for line in detail.lines().take(6) {
                    ctx.out.line(&format!("      {line}"));
                }
            }
        }
    }
    ctx.out.blank();
    ctx.out.line(&format!(
        "{} / {} test geçti ({} ms)",
        response.passed_count, response.total_count, response.duration_ms
    ));

    let mut pulled = false;
    if response.passed {
        if let Some(next) = &response.next_chapter {
            project_config.current_chapter = next.clone();
            project_config.save(&dir)?;
            ctx.out.blank();
            ctx.out.line(&format!("bölüm geçildi! yeni bölüm: {next}"));
            if response.repository_updated {
                if pull {
                    match git::pull(&dir) {
                        Ok(()) => {
                            pulled = true;
                            ctx.out.line("yeni bölümün kodu indirildi (git pull).");
                        }
                        Err(err) => {
                            ctx.out.line(&format!("uyarı: git pull başarısız ({err})"));
                            ctx.out.line("  elle: git pull");
                        }
                    }
                } else {
                    ctx.out.line("sunucu yeni bölümün kodunu repoya gönderdi:");
                    ctx.out.line("  git pull");
                }
            }
        } else {
            ctx.out.blank();
            ctx.out.line("tüm bölümler tamamlandı! tebrikler.");
        }
    } else {
        ctx.out.blank();
        ctx.out.line("bölüm henüz geçmedi; düzeltip tekrar gönder.");
    }

    ctx.out.json(&json!({
        "ok": response.passed,
        "chapter": response.chapter,
        "passed_count": response.passed_count,
        "total_count": response.total_count,
        "duration_ms": response.duration_ms,
        "next_chapter": response.next_chapter,
        "repository_updated": response.repository_updated,
        "pulled": pulled,
        "tests": response.tests.iter().map(|t| json!({
            "name": t.name,
            "passed": t.passed,
            "detail": t.detail,
        })).collect::<Vec<Value>>(),
    }));
    Ok(())
}

// ---------------------------------------------------------------------------
// status
// ---------------------------------------------------------------------------

/// İlerlemeyi gösterir.
pub fn status(ctx: &Ctx) -> Result<(), CliError> {
    ctx.require_token()?;
    let client = ctx.client()?;
    let enrollments: Vec<EnrollmentView> = client.get("/api/v1/enrollments")?;

    if enrollments.is_empty() {
        ctx.out.line("henüz challenge kaydı yok");
        ctx.out.json(&json!({ "ok": true, "enrollments": [] }));
        return Ok(());
    }

    for enrollment in &enrollments {
        ctx.out.line(enrollment.challenge.as_str());
        ctx.out.line(&format!("  repo      : {}", enrollment.repo.url));
        ctx.out.line(&format!(
            "  ilerleme  : {}/{} bölüm",
            enrollment.passed_count, enrollment.total_chapters
        ));
        ctx.out.line(&format!(
            "  aktif bölüm: {}",
            enrollment.current_chapter
        ));
        for chapter in &enrollment.chapters {
            let label = match chapter.status {
                rustgamer_core::enrollment::ChapterStatus::Passed => "geçildi",
                rustgamer_core::enrollment::ChapterStatus::Available => "açık",
                rustgamer_core::enrollment::ChapterStatus::Locked => "kilitli",
            };
            ctx.out.line(&format!("    {:<8} {}", label, chapter.title));
        }
    }

    ctx.out.json(&json!({
        "ok": true,
        "enrollments": enrollments,
    }));
    Ok(())
}

// ---------------------------------------------------------------------------
// Yardımcılar
// ---------------------------------------------------------------------------

/// Proje dizinini bulur.
fn locate_project(explicit: Option<PathBuf>) -> Result<PathBuf, CliError> {
    if let Some(dir) = explicit {
        return Ok(dir);
    }
    let cwd = std::env::current_dir()
        .map_err(|err| CliError::Other(format!("çalışma dizini okunamadı: {err}")))?;
    find_project_dir(&cwd).ok_or_else(|| {
        CliError::Usage(
            "proje bulunamadı; challenge reposunun içinde olmalısın (`.rustgamer.json` yok)".to_string(),
        )
    })
}

/// Proje kaydındaki sunucu, komut satırında verilmediyse tercih edilir.
fn project_server(ctx: &Ctx, project: &ProjectConfig) -> String {
    if ctx.server_explicit {
        return ctx.server.clone();
    }
    let candidate = project.server.trim();
    if candidate.is_empty() {
        ctx.server.clone()
    } else {
        candidate.trim_end_matches('/').to_string()
    }
}

/// Repodaki dosyalara bakarak yerelde hangi bölümün olduğunu tespit eder.
fn detect_chapter(
    client: &ApiClient,
    project: &ProjectConfig,
    dir: &Path,
) -> Result<String, CliError> {
    let chapters: Vec<ChapterInfo> =
        client.get(&format!("/api/v1/challenges/{}/chapters", project.challenge))?;
    let mut found = project.current_chapter.clone();
    for chapter in &chapters {
        if chapter.files.is_empty() {
            continue;
        }
        let complete = chapter.files.iter().all(|file| dir.join(file).exists());
        if complete {
            found = chapter.id.clone();
        }
    }
    Ok(found)
}

/// Değişiklikleri commit eder ve sunucuya gönderir.
fn push_changes(dir: &Path, chapter: &str) -> Result<(), CliError> {
    git::commit_all(dir, &format!("RustGamer: {chapter} cozumu"))?;
    if let Err(err) = git::pull(dir) {
        eprintln!("uyarı: git pull başarısız ({err})");
    }
    git::push(dir)
}

/// Boş olmayan ortam değişkeni.
pub fn env_non_empty(key: &str) -> Option<String> {
    match std::env::var(key) {
        Ok(value) if !value.trim().is_empty() => Some(value),
        _ => None,
    }
}

/// Parolayı standart girdiden okur (CI için).
///
/// Farklı kabuklar stdin'i farklı kodlamalarla yollar (PowerShell UTF-16 ya da
/// BOM'lu UTF-8 gönderebilir); bu yüzden baytlar normalleştirilir.
fn read_password_from_stdin() -> Result<String, CliError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|err| CliError::Usage(format!("parola okunamadı: {err}")))?;
    let password = decode_stdin(&bytes);
    if password.is_empty() {
        return Err(CliError::Usage(
            "standart girdiden parola okunamadı (boş geldi)".to_string(),
        ));
    }
    Ok(password)
}

/// Standart girdi baytlarını metne çevirir (BOM / UTF-16 toleranslı).
fn decode_stdin(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if bytes.contains(&0) {
        let units: Vec<u16> = bytes
            .chunks(2)
            .filter(|chunk| chunk.len() == 2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect();
        return String::from_utf16_lossy(&units).trim().to_string();
    }
    String::from_utf8_lossy(bytes).trim().to_string()
}
