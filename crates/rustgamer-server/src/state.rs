//! Paylaşılan uygulama durumu ve yardımcılar.

use axum::http::HeaderMap;
use rustgamer_core::api::{ChapterInfo, ChallengeInfo, EnrollmentView, RepoInfo};
use rustgamer_core::challenge::ChallengeId;
use rustgamer_core::{ChapterStatus, Enrollment, User};
use rustgamer_challenge_pacman::{Catalog, ChallengeContent};
use std::sync::Arc;

use crate::auth;
use crate::config::Config;
use crate::repo::AdminBridge;
use crate::store::Store;

/// Sunucunun paylaşılan durumu.
#[derive(Clone)]
pub struct AppState {
    /// Veri deposu.
    pub store: Arc<Store>,
    /// Challenge kataloğu.
    pub catalog: Arc<Catalog>,
    /// Sistem CLI köprüsü.
    pub admin: Arc<AdminBridge>,
    /// Yapılandırma.
    pub config: Arc<Config>,
}

impl AppState {
    /// İstekten kullanıcıyı çözer (çerez ya da bearer jetonu).
    pub fn current_user(&self, headers: &HeaderMap) -> Option<User> {
        let token = auth::read_bearer(headers)
            .or_else(|| auth::read_cookie(headers, auth::SESSION_COOKIE))?;
        self.user_by_token(&token)
    }

    /// Jetona göre kullanıcı çözer.
    pub fn user_by_token(&self, token: &str) -> Option<User> {
        let session = self.store.session(token)?;
        self.store.user_by_id(&session.user_id)
    }

    /// Challenge içeriğini döndürür.
    pub fn challenge(&self, id: ChallengeId) -> Option<&ChallengeContent> {
        self.catalog.get(id)
    }

    /// Kaydın okunabilir görünümünü üretir.
    pub fn enrollment_view(&self, enrollment: &Enrollment) -> EnrollmentView {
        EnrollmentView {
            id: enrollment.id.clone(),
            challenge: enrollment.challenge,
            repo: RepoInfo {
                name: enrollment.repo_name.clone(),
                url: enrollment.repo_url.clone(),
                provider: enrollment.provider.clone(),
            },
            current_chapter: enrollment.current_chapter.clone(),
            chapters: enrollment.chapters.clone(),
            passed_count: enrollment.passed_count(),
            total_chapters: enrollment.chapters.len(),
        }
    }
}

/// Katalogdaki challenge'ların özet listesi.
pub fn challenge_infos(state: &AppState) -> Vec<ChallengeInfo> {
    rustgamer_core::challenge::CHALLENGES
        .iter()
        .map(|id| {
            let content = state.challenge(*id);
            ChallengeInfo {
                id: *id,
                title: id.title().to_string(),
                summary: id.summary().to_string(),
                language: id.language().to_string(),
                enrollable: id.is_enrollable() && content.is_some(),
                chapter_count: content.map(|c| c.chapters.len()).unwrap_or(0),
            }
        })
        .collect()
}

/// Bir challenge'ın bölüm listesi.
pub fn chapter_infos(content: &ChallengeContent) -> Vec<ChapterInfo> {
    content
        .chapters
        .iter()
        .map(|c| ChapterInfo {
            id: c.id.clone(),
            order: c.order,
            title: c.title.clone(),
            summary: c.summary.clone(),
            files: c.files.iter().map(|(target, _)| target.clone()).collect(),
        })
        .collect()
}

/// Kayıttaki bölüm durumunu döndürür.
pub fn chapter_status(enrollment: Option<&Enrollment>, chapter_id: &str) -> ChapterStatus {
    enrollment
        .and_then(|e| e.chapter(chapter_id))
        .map(|c| c.status)
        .unwrap_or(ChapterStatus::Available)
}
