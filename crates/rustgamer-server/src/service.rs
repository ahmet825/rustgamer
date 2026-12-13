//! İş mantığı: kayıt oluşturma, repo kurma, bölüm değerlendirme ve kilit açma.

use anyhow::{anyhow, bail, Context, Result};
use rustgamer_core::api::SubmitResponse;
use rustgamer_core::challenge::ChallengeId;
use rustgamer_core::enrollment::{ChapterProgress, ChapterStatus};
use rustgamer_core::{Enrollment, User};
use std::path::{Path, PathBuf};

use crate::grading;
use crate::state::AppState;

/// Challenge kaydı oluşturur ve GitHub reposunu kurar.
pub async fn create_enrollment(
    state: &AppState,
    user: &User,
    challenge: ChallengeId,
) -> Result<Enrollment> {
    let content = state
        .challenge(challenge)
        .ok_or_else(|| anyhow!("challenge içeriği yüklü değil"))?;
    let first = content
        .chapters
        .first()
        .ok_or_else(|| anyhow!("challenge bölüm içermiyor"))?;

    let repo_name = format!("{}-{}", content.repo_name, short_id(&user.id));
    let files_dir = temp_dir("rustgamer-enroll")?;
    let result = (|| -> Result<()> {
        let mut files = content.base_files.clone();
        files.extend(first.files.clone());
        materialize(&files_dir, &files)
    })();
    if let Err(err) = result {
        let _ = std::fs::remove_dir_all(&files_dir);
        return Err(err);
    }

    let slug = short_id(&user.id);
    let token = user.github_token.as_deref();

    let repo = state
        .admin
        .create(
            &slug,
            challenge.as_str(),
            &repo_name,
            &files_dir,
            &content.title,
            token,
        )
        .await
        .context("repo kurulamadı")?;
    let _ = std::fs::remove_dir_all(&files_dir);

    let mut chapters: Vec<ChapterProgress> = Vec::new();
    for (index, chapter) in content.chapters.iter().enumerate() {
        let mut progress = ChapterProgress::locked(&chapter.id, &chapter.title);
        if index == 0 {
            progress.status = ChapterStatus::Available;
        }
        chapters.push(progress);
    }

    let enrollment = Enrollment {
        id: crate::auth::random_id(),
        user_id: user.id.clone(),
        challenge,
        repo_name: repo.repo_name.clone(),
        repo_url: repo.repo_url.clone(),
        provider: repo.provider.clone(),
        work_dir: repo.work_dir.clone(),
        current_chapter: first.id.clone(),
        chapters,
        created_at: chrono::Utc::now().timestamp(),
    };

    state.store.insert_enrollment(enrollment.clone())?;
    Ok(enrollment)
}

/// Bir bölümü değerlendirir; geçildiyse sonraki bölümü açar ve kodunu repoya push eder.
pub async fn submit_chapter(
    state: &AppState,
    user: &User,
    enrollment: &Enrollment,
    chapter_id: &str,
) -> Result<SubmitResponse> {
    let content = state
        .challenge(enrollment.challenge)
        .ok_or_else(|| anyhow!("challenge içeriği yüklü değil"))?;
    let chapter = content
        .chapter(chapter_id)
        .ok_or_else(|| anyhow!("bölüm bulunamadı: {chapter_id}"))?;

    if enrollment.current_chapter != chapter_id {
        bail!(
            "{} bölümü henüz açılmadı; şu anki bölüm: {}",
            chapter_id,
            enrollment.current_chapter
        );
    }

    let result = grading::grade(
        &state.admin,
        &enrollment.repo_url,
        &chapter.test_file_name(),
        &chapter.test_target(),
        &chapter.tests_source,
        user.github_token.as_deref(),
    )
    .await?;

    let mut updated = enrollment.clone();
    if let Some(progress) = updated.chapter_mut(chapter_id) {
        progress.attempts += 1;
        progress.last_passed = Some(result.passed_count);
        progress.last_total = Some(result.total_count);
    }

    let mut next_chapter = None;
    let mut repository_updated = false;

    if result.passed {
        if let Some(progress) = updated.chapter_mut(chapter_id) {
            progress.status = ChapterStatus::Passed;
            progress.completed_at = Some(chrono::Utc::now().timestamp());
        }

        if let Some(next) = content.chapter_by_order(chapter.order + 1) {
            if let Some(progress) = updated.chapter_mut(&next.id) {
                progress.status = ChapterStatus::Available;
            }
            updated.current_chapter = next.id.clone();
            next_chapter = Some(next.id.clone());

            // Yeni bölümün kodunu doğrudan öğrencinin reposuna push et.
            let files_dir = temp_dir("rustgamer-push")?;
            let write_result = materialize(&files_dir, &next.files);
            if write_result.is_ok() {
                let slug = short_id(&user.id);
                let pushed = state
                    .admin
                    .push(
                        &slug,
                        &updated.repo_name,
                        &files_dir,
                        &format!("RustGamer: {} bölümü", next.title),
                        user.github_token.as_deref(),
                    )
                    .await;
                repository_updated = pushed.is_ok();
            }
            let _ = std::fs::remove_dir_all(&files_dir);
        }
    }

    state.store.update_enrollment(updated)?;

    Ok(SubmitResponse {
        chapter: chapter_id.to_string(),
        passed: result.passed,
        passed_count: result.passed_count,
        total_count: result.total_count,
        tests: result.tests,
        compile_error: result.compile_error,
        next_chapter,
        repository_updated,
        duration_ms: result.duration_ms,
    })
}

/// Dosya listesini geçici bir dizine yazar.
pub fn materialize(dir: &Path, files: &[(String, String)]) -> Result<()> {
    for (target, content) in files {
        let path = dir.join(target);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, content)
            .with_context(|| format!("{} yazılamadı", path.display()))?;
    }
    Ok(())
}

/// Kimliğin kısa hâli (dosya ve repo adlarında kullanılır).
pub fn short_id(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect::<String>()
        .to_lowercase()
}

/// Geçici dizin oluşturur.
pub fn temp_dir(prefix: &str) -> Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("{prefix}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&path)?;
    Ok(path)
}
