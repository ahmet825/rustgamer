//! JSON API (CLI'nın kullandığı uçlar).

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rustgamer_core::api::{
    AuthResponse, ChapterView, EnrollRequest, EnrollResponse, EnrollmentView, ErrorResponse,
    LoginRequest, PingRequest, PingResponse, RegisterRequest, RepoInfo, SubmitRequest,
    SubmitResponse,
};
use rustgamer_core::challenge::ChallengeId;
use rustgamer_core::User;

use crate::auth;
use crate::service;
use crate::state::{challenge_infos, chapter_infos, AppState};

/// API yönlendirmeleri.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/me", get(me))
        .route("/challenges", get(challenges))
        .route("/challenges/{id}/chapters", get(chapters))
        .route("/challenges/{id}/chapters/{chapter}", get(chapter))
        .route("/enrollments", get(enrollments).post(enroll))
        .route("/enrollments/{id}", get(enrollment))
        .route("/enrollments/{id}/ping", post(ping))
        .route("/enrollments/{id}/submit", post(submit))
}

/// API hatası.
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    /// Yeni hata oluşturur.
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// 401 Unauthorized.
    fn unauthorized() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "Oturum gerekli")
    }

    /// 404 Not Found.
    fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(ErrorResponse {
                error: self.message,
            }),
        )
            .into_response()
    }
}

type ApiResult<T> = Result<T, ApiError>;

fn require_user(state: &AppState, headers: &HeaderMap) -> ApiResult<User> {
    state.current_user(headers).ok_or_else(ApiError::unauthorized)
}

async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> ApiResult<Json<AuthResponse>> {
    let email = request.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Geçerli bir e-posta adresi gir",
        ));
    }
    if request.password.len() < 8 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Parola en az 8 karakter olmalı",
        ));
    }
    if state.store.user_by_email(&email).is_some() {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "Bu e-posta ile zaten bir hesap var",
        ));
    }

    let hash = auth::hash_password(&request.password)
        .map_err(|err| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, err))?;
    let user = User {
        id: auth::random_id(),
        email,
        display_name: request.display_name.trim().to_string(),
        password_hash: hash,
        github_token: None,
        created_at: chrono::Utc::now().timestamp(),
    };
    state
        .store
        .insert_user(user.clone())
        .map_err(|err| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    Ok(Json(auth_response(&state, &user)?))
}

async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> ApiResult<Json<AuthResponse>> {
    let user = state
        .store
        .user_by_email(&request.email)
        .ok_or_else(|| ApiError::new(StatusCode::UNAUTHORIZED, "E-posta veya parola hatalı"))?;
    if !auth::verify_password(&request.password, &user.password_hash) {
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "E-posta veya parola hatalı",
        ));
    }
    Ok(Json(auth_response(&state, &user)?))
}

fn auth_response(state: &AppState, user: &User) -> ApiResult<AuthResponse> {
    let token = auth::random_token();
    let now = chrono::Utc::now().timestamp();
    let session = crate::store::Session {
        token: token.clone(),
        user_id: user.id.clone(),
        created_at: now,
        expires_at: now + state.config.session_ttl_days * 86_400,
    };
    state
        .store
        .insert_session(session)
        .map_err(|err| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    Ok(AuthResponse {
        token,
        user_id: user.id.clone(),
        email: user.email.clone(),
        display_name: user.display_name.clone(),
    })
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<AuthResponse>> {
    let user = require_user(&state, &headers)?;
    Ok(Json(AuthResponse {
        token: String::new(),
        user_id: user.id,
        email: user.email,
        display_name: user.display_name,
    }))
}

async fn challenges(State(state): State<AppState>) -> Json<Vec<rustgamer_core::api::ChallengeInfo>> {
    Json(challenge_infos(&state))
}

async fn chapters(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Vec<rustgamer_core::api::ChapterInfo>>> {
    let challenge_id = parse_challenge(&id)?;
    let content = state
        .challenge(challenge_id)
        .ok_or_else(|| ApiError::not_found("challenge bulunamadı"))?;
    Ok(Json(chapter_infos(content)))
}

async fn chapter(
    State(state): State<AppState>,
    Path((id, chapter_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> ApiResult<Json<ChapterView>> {
    let challenge_id = parse_challenge(&id)?;
    let content = state
        .challenge(challenge_id)
        .ok_or_else(|| ApiError::not_found("challenge bulunamadı"))?;
    let chapter = content
        .chapter(&chapter_id)
        .ok_or_else(|| ApiError::not_found("bölüm bulunamadı"))?;

    let user = state.current_user(&headers);
    let enrollment = user.as_ref().and_then(|u| {
        state
            .store
            .enrollments_of(&u.id)
            .into_iter()
            .find(|e| e.challenge == challenge_id)
    });
    let status = crate::state::chapter_status(enrollment.as_ref(), &chapter.id);

    Ok(Json(ChapterView {
        id: chapter.id.clone(),
        order: chapter.order,
        title: chapter.title.clone(),
        summary: chapter.summary.clone(),
        instructions: chapter.instructions.clone(),
        tests_source: chapter.tests_source.clone(),
        status: Some(status),
        locked: status == rustgamer_core::enrollment::ChapterStatus::Locked,
    }))
}

async fn enrollments(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<EnrollmentView>>> {
    let user = require_user(&state, &headers)?;
    let views = state
        .store
        .enrollments_of(&user.id)
        .iter()
        .map(|e| state.enrollment_view(e))
        .collect();
    Ok(Json(views))
}

async fn enroll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<EnrollRequest>,
) -> ApiResult<Json<EnrollResponse>> {
    let user = require_user(&state, &headers)?;
    if !request.challenge.is_enrollable() {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Bu challenge içeriği henüz hazır değil",
        ));
    }
    if let Some(existing) = state
        .store
        .enrollments_of(&user.id)
        .into_iter()
        .find(|e| e.challenge == request.challenge)
    {
        let chapter = existing.current_chapter.clone();
        return Ok(Json(EnrollResponse {
            enrollment_id: existing.id,
            challenge: existing.challenge,
            repo: RepoInfo {
                name: existing.repo_name,
                url: existing.repo_url,
                provider: existing.provider,
            },
            chapter,
            next_command: "rustgamer download".to_string(),
        }));
    }

    let enrollment = service::create_enrollment(&state, &user, request.challenge)
        .await
        .map_err(|err| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}")))?;

    Ok(Json(EnrollResponse {
        enrollment_id: enrollment.id.clone(),
        challenge: enrollment.challenge,
        repo: RepoInfo {
            name: enrollment.repo_name.clone(),
            url: enrollment.repo_url.clone(),
            provider: enrollment.provider.clone(),
        },
        chapter: enrollment.current_chapter.clone(),
        next_command: "rustgamer download".to_string(),
    }))
}

async fn enrollment(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Json<EnrollmentView>> {
    let user = require_user(&state, &headers)?;
    let enrollment = owned_enrollment(&state, &user, &id)?;
    Ok(Json(state.enrollment_view(&enrollment)))
}

async fn ping(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<PingRequest>,
) -> ApiResult<Json<PingResponse>> {
    let user = require_user(&state, &headers)?;
    let enrollment = owned_enrollment(&state, &user, &id)?;

    let behind = request.chapter != enrollment.current_chapter;
    let (message, command) = if behind {
        (
            format!(
                "Sunucuda yeni bölüm hazır: {}. Repoyu güncelemek için `git pull` çalıştır.",
                enrollment.current_chapter
            ),
            Some("git pull".to_string()),
        )
    } else {
        (
            format!(
                "Sunucu ile aynısın. Aktif bölüm: {}.",
                enrollment.current_chapter
            ),
            None,
        )
    };

    Ok(Json(PingResponse {
        ok: true,
        message,
        current_chapter: enrollment.current_chapter.clone(),
        next_chapter: None,
        repository_updated: behind,
        command,
    }))
}

async fn submit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<SubmitRequest>,
) -> ApiResult<Json<SubmitResponse>> {
    let user = require_user(&state, &headers)?;
    let enrollment = owned_enrollment(&state, &user, &id)?;

    let response = service::submit_chapter(&state, &user, &enrollment, &request.chapter)
        .await
        .map_err(|err| ApiError::new(StatusCode::BAD_REQUEST, format!("{err:#}")))?;
    Ok(Json(response))
}

fn owned_enrollment(
    state: &AppState,
    user: &User,
    id: &str,
) -> ApiResult<rustgamer_core::Enrollment> {
    let enrollment = state
        .store
        .enrollment(id)
        .ok_or_else(|| ApiError::not_found("kayıt bulunamadı"))?;
    if enrollment.user_id != user.id {
        return Err(ApiError::not_found("kayıt bulunamadı"));
    }
    Ok(enrollment)
}

fn parse_challenge(id: &str) -> ApiResult<ChallengeId> {
    ChallengeId::parse(id).ok_or_else(|| ApiError::not_found("challenge bulunamadı"))
}
