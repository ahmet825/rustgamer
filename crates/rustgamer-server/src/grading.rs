//! Bölüm değerlendirmesi.
//!
//! Öğrencinin reposu klonlanır, bölümün gizli test dosyası içine yazılır ve
//! `cargo test` çalıştırılır. Testler gizli tutulur ama **içerikleri** web
//! sayfasında öğrenciye gösterilir; böylece öğrenci neyin beklendiğini bilir
//! ama testler reposunda bulunmaz.

use anyhow::{Context, Result};
use rustgamer_core::api::TestOutcome;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::process::Command;

use crate::repo::AdminBridge;

/// Değerlendirme sonucu.
#[derive(Debug, Clone)]
pub struct GradeResult {
    /// Tüm testler geçti mi?
    pub passed: bool,
    /// Geçen test sayısı.
    pub passed_count: u32,
    /// Toplam test sayısı.
    pub total_count: u32,
    /// Test sonuçları.
    pub tests: Vec<TestOutcome>,
    /// Derleme hatası (varsa).
    pub compile_error: Option<String>,
    /// Değerlendirme süresi.
    pub duration_ms: u64,
}

const TEST_TIMEOUT: Duration = Duration::from_secs(300);

/// Repoyu klonlar, gizli testi uygular ve testleri çalıştırır.
pub async fn grade(
    admin: &AdminBridge,
    repo_url: &str,
    test_file: &str,
    test_target: &str,
    test_source: &str,
    token: Option<&str>,
) -> Result<GradeResult> {
    let started = Instant::now();
    let workdir = temp_dir("rustgamer-grade")?;
    let result = grade_in(admin, repo_url, test_file, test_target, test_source, token, &workdir).await;
    let _ = std::fs::remove_dir_all(&workdir);
    let mut result = result?;
    result.duration_ms = started.elapsed().as_millis() as u64;
    Ok(result)
}

async fn grade_in(
    admin: &AdminBridge,
    repo_url: &str,
    test_file: &str,
    test_target: &str,
    test_source: &str,
    token: Option<&str>,
    workdir: &Path,
) -> Result<GradeResult> {
    let repo_dir = workdir.join("repo");
    admin
        .clone(repo_url, &repo_dir, token)
        .await
        .with_context(|| format!("repo klonlanamadı: {repo_url}"))?;

    let test_path = repo_dir.join(test_file);
    if let Some(parent) = test_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&test_path, test_source)
        .with_context(|| format!("{} yazılamadı", test_path.display()))?;

    // 1. Aşama: derleme. Hata varsa testleri çalıştırmaya gerek yok.
    let build = run_cargo(
        &repo_dir,
        &[
            "test",
            "--test",
            test_target,
            "--no-run",
            "--message-format=json",
        ],
    )
    .await?;

    if let Some(error) = compile_errors(&build.stdout, &build.stderr) {
        return Ok(GradeResult {
            passed: false,
            passed_count: 0,
            total_count: 0,
            tests: Vec::new(),
            compile_error: Some(error),
            duration_ms: 0,
        });
    }

    // 2. Aşama: testleri çalıştır.
    let run = run_cargo(
        &repo_dir,
        &["test", "--test", test_target, "--no-fail-fast"],
    )
    .await?;

    let (tests, passed_count, total_count) = parse_test_results(&run.stdout);
    let passed = total_count > 0 && passed_count == total_count;

    Ok(GradeResult {
        passed,
        passed_count,
        total_count,
        tests,
        compile_error: None,
        duration_ms: 0,
    })
}

/// `cargo` komutunu çalıştırır.
async fn run_cargo(dir: &Path, args: &[&str]) -> Result<CargoOutput> {
    let output = tokio::time::timeout(
        TEST_TIMEOUT,
        Command::new("cargo")
            .current_dir(dir)
            .args(args)
            .env("CARGO_TERM_COLOR", "never")
            .stdin(Stdio::null())
            .output(),
    )
    .await
    .context("cargo komutu zaman aşımına uğradı")?
    .context("cargo çalıştırılamadı")?;

    Ok(CargoOutput {
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

/// Cargo çıktısı.
struct CargoOutput {
    stdout: String,
    stderr: String,
}

/// Derleme hatalarını toplar.
fn compile_errors(stdout: &str, stderr: &str) -> Option<String> {
    let mut errors: Vec<String> = Vec::new();
    for line in stdout.lines() {
        let Ok(message) = serde_json::from_str::<CargoMessage>(line) else {
            continue;
        };
        if message.reason != "compiler-message" {
            continue;
        }
        let Some(compiler) = message.message else { continue };
        if compiler.level != "error" {
            continue;
        }
        let text = compiler
            .rendered
            .unwrap_or_else(|| compiler.message.unwrap_or_default());
        errors.push(text.trim().to_string());
    }

    if errors.is_empty() {
        // Cargo JSON üretmediyse standart çıktıya düş.
        if stderr.contains("error[") || stderr.contains("could not compile") {
            return Some(stderr.trim().to_string());
        }
        None
    } else {
        Some(errors.join("\n"))
    }
}

/// Cargo JSON mesajı.
#[derive(Deserialize)]
struct CargoMessage {
    reason: String,
    #[serde(default)]
    message: Option<CompilerMessage>,
}

/// Derleyici mesajı.
#[derive(Deserialize)]
struct CompilerMessage {
    level: String,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    rendered: Option<String>,
}

/// Test çıktısını ayrıştırır: (sonuçlar, geçen, toplam).
fn parse_test_results(stdout: &str) -> (Vec<TestOutcome>, u32, u32) {
    let mut outcomes: Vec<TestOutcome> = Vec::new();
    let mut passed = 0u32;

    for line in stdout.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some(index) = rest.rfind(" ... ") else {
            continue;
        };
        let name = rest[..index].trim().to_string();
        let status = rest[index + 5..].trim();
        match status {
            "ok" => {
                passed += 1;
                outcomes.push(TestOutcome {
                    name,
                    passed: true,
                    detail: None,
                });
            }
            "FAILED" => {
                outcomes.push(TestOutcome {
                    name,
                    passed: false,
                    detail: failure_detail(stdout, &rest[..index].trim()),
                });
            }
            _ => {}
        }
    }

    let total = outcomes.len() as u32;
    if total == 0 {
        // Özet satırından sayıları al.
        if let Some((p, t)) = summary_counts(stdout) {
            return (Vec::new(), p, t);
        }
    }
    (outcomes, passed, total)
}

/// Başarısız testin panik çıktısını bulur.
fn failure_detail(stdout: &str, name: &str) -> Option<String> {
    let marker = format!("---- {name} stdout ----");
    let start = stdout.find(&marker)? + marker.len();
    let rest = &stdout[start..];
    let end = rest.find("---- ").unwrap_or(rest.len());
    let body = rest[..end].trim();
    if body.is_empty() {
        None
    } else {
        Some(body.chars().take(600).collect())
    }
}

/// "test result: ok. 3 passed; 0 failed; ..." satırından sayıları çıkarır.
fn summary_counts(stdout: &str) -> Option<(u32, u32)> {
    for line in stdout.lines() {
        let line = line.trim();
        if !line.starts_with("test result:") {
            continue;
        }
        let mut passed = 0u32;
        let mut failed = 0u32;
        for part in line.split(';') {
            let part = part.trim();
            if let Some(value) = part.strip_suffix(" passed") {
                passed = value.trim().parse().unwrap_or(0);
            } else if let Some(value) = part.strip_suffix(" failed") {
                failed = value.trim().parse().unwrap_or(0);
            }
        }
        return Some((passed, passed + failed));
    }
    None
}

/// Geçici çalışma dizini oluşturur.
fn temp_dir(prefix: &str) -> Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("{prefix}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&path)?;
    Ok(path)
}
