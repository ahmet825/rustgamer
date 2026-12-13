//! Web sayfaları (sunucu tarafı render).

use axum::extract::{Form, Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::Router;
use rustgamer_core::api::{LoginRequest, RegisterRequest};
use rustgamer_core::challenge::ChallengeId;
use rustgamer_core::enrollment::{ChapterStatus, Enrollment};
use rustgamer_core::User;
use rustgamer_challenge_pacman::Chapter;

use crate::auth;
use crate::install;
use crate::render::{esc, markdown_to_html, render, strip_leading_heading};
use crate::state::{chapter_infos, chapter_status, challenge_infos, AppState};

const LAYOUT: &str = include_str!("../templates/layout.html");
const LANDING: &str = include_str!("../templates/landing.html");
const LOGIN: &str = include_str!("../templates/login.html");
const REGISTER: &str = include_str!("../templates/register.html");
const CHALLENGES: &str = include_str!("../templates/challenges.html");
const CHALLENGE: &str = include_str!("../templates/challenge.html");
const CHAPTER: &str = include_str!("../templates/chapter.html");
const DASHBOARD: &str = include_str!("../templates/dashboard.html");
const STYLE: &str = include_str!("../static/style.css");

/// Web sayfası yönlendirmeleri.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(landing))
        .route("/login", get(login_page).post(login_submit))
        .route("/register", get(register_page).post(register_submit))
        .route("/logout", post(logout))
        .route("/challenges", get(challenges_page))
        .route("/challenges/{id}", get(challenge_page))
        .route("/challenges/{id}/enroll", post(enroll))
        .route("/challenges/{id}/chapters/{chapter}", get(chapter_page))
        .route("/dashboard", get(dashboard))
        .route("/install", get(install_page))
        .route("/account/github-token", post(save_github_token))
        .route("/static/style.css", get(style_css))
}

// ---------------------------------------------------------------------------
// Yardımcılar
// ---------------------------------------------------------------------------

fn nav_html(user: Option<&User>) -> String {
    match user {
        Some(user) => format!(
            "<a href=\"/dashboard\">Panel</a>\
             <a href=\"/challenges\">Challenge&#305;lar</a>\
             <a href=\"/install\">Kurulum</a>\
             <span class=\"who\"><span class=\"avatar\">{}</span>{}</span>\
             <form method=\"post\" action=\"/logout\" style=\"display:inline\">\
             <button class=\"btn small ghost\" type=\"submit\">&#199;&#305;k&#305;&#351;</button></form>",
            esc(&user.initials()),
            esc(&user.display_name)
        ),
        None => "<a href=\"/challenges\">Challenge&#305;lar</a>\
                 <a href=\"/install\">Kurulum</a>\
                 <a href=\"/login\">Giri&#351;</a>\
                 <a href=\"/register\">Kay&#305;t ol</a>"
            .to_string(),
    }
}

fn page(_state: &AppState, user: Option<&User>, title: &str, content: &str) -> String {
    render(
        LAYOUT,
        &[
            ("title", esc(title)),
            ("nav", nav_html(user)),
            ("content", content.to_string()),
        ],
    )
}

async fn style_css() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLE,
    )
}

fn set_cookie(response: &mut Response, cookie: String) {
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        response
            .headers_mut()
            .insert(axum::http::header::SET_COOKIE, value);
    }
}

// ---------------------------------------------------------------------------
// Sayfalar
// ---------------------------------------------------------------------------

async fn landing(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let user = state.current_user(&headers);
    let auth_cta = if user.is_some() {
        "<a class=\"btn\" href=\"/dashboard\">Panelime git</a>".to_string()
    } else {
        "<a class=\"btn\" href=\"/register\">Kay&#305;t ol</a>".to_string()
    };
    let content = render(
        LANDING,
        &[
            ("auth_cta", auth_cta),
            ("install_panel", install::summary_panel(&state.config)),
        ],
    );
    Html(page(&state, user.as_ref(), "Ana sayfa", &content))
}

async fn login_page(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let user = state.current_user(&headers);
    if user.is_some() {
        return Html(page(&state, None, "Giriş", ""));
    }
    let content = render(
        LOGIN,
        &[("email", String::new()), ("error", String::new())],
    );
    Html(page(&state, None, "Giriş yap", &content))
}

async fn register_page(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let user = state.current_user(&headers);
    if user.is_some() {
        return Html(page(&state, None, "Kayıt", ""));
    }
    let content = render(
        REGISTER,
        &[
            ("email", String::new()),
            ("display_name", String::new()),
            ("error", String::new()),
        ],
    );
    Html(page(&state, None, "Kayıt ol", &content))
}

async fn login_submit(
    State(state): State<AppState>,
    Form(request): Form<LoginRequest>,
) -> Response {
    let Some(user) = state.store.user_by_email(&request.email) else {
        return login_error(&state, "Bu e-posta ile kayıt bulunamadı.".into(), &request.email);
    };
    if !auth::verify_password(&request.password, &user.password_hash) {
        return login_error(&state, "Parola hatalı.".into(), &request.email);
    }

    let token = auth::random_token();
    let now = chrono::Utc::now().timestamp();
    let session = crate::store::Session {
        token: token.clone(),
        user_id: user.id.clone(),
        created_at: now,
        expires_at: now + state.config.session_ttl_days * 86_400,
    };
    if let Err(err) = state.store.insert_session(session) {
        return login_error(&state, format!("Oturum açılamadı: {err}"), &request.email);
    }

    let mut response = Redirect::to("/dashboard").into_response();
    set_cookie(
        &mut response,
        auth::session_cookie_value(&token, state.config.session_ttl_days * 86_400),
    );
    response
}

fn login_error(state: &AppState, message: String, email: &str) -> Response {
    let content = render(
        LOGIN,
        &[
            ("email", esc(email)),
            (
                "error",
                format!("<div class=\"alert error\">{}</div>", esc(&message)),
            ),
        ],
    );
    (StatusCode::UNAUTHORIZED, Html(page(state, None, "Giriş yap", &content))).into_response()
}

async fn register_submit(
    State(state): State<AppState>,
    Form(request): Form<RegisterRequest>,
) -> Response {
    let email = request.email.trim().to_lowercase();
    if email.is_empty() || request.password.len() < 8 {
        return register_error(
            &state,
            "E-posta geçerli olmalı ve parola en az 8 karakter olmalı.".into(),
            &email,
            &request.display_name,
        );
    }
    if state.store.user_by_email(&email).is_some() {
        return register_error(
            &state,
            "Bu e-posta ile zaten bir hesap var.".into(),
            &email,
            &request.display_name,
        );
    }

    let hash = match auth::hash_password(&request.password) {
        Ok(hash) => hash,
        Err(err) => {
            return register_error(
                &state,
                format!("Parola özetlenemedi: {err}"),
                &email,
                &request.display_name,
            )
        }
    };

    let user = User {
        id: auth::random_id(),
        email: email.clone(),
        display_name: request.display_name.trim().to_string(),
        password_hash: hash,
        github_token: None,
        created_at: chrono::Utc::now().timestamp(),
    };
    if let Err(err) = state.store.insert_user(user.clone()) {
        return register_error(
            &state,
            format!("Hesap oluşturulamadı: {err}"),
            &email,
            &request.display_name,
        );
    }

    let token = auth::random_token();
    let now = chrono::Utc::now().timestamp();
    let session = crate::store::Session {
        token: token.clone(),
        user_id: user.id.clone(),
        created_at: now,
        expires_at: now + state.config.session_ttl_days * 86_400,
    };
    let _ = state.store.insert_session(session);

    let mut response = Redirect::to("/dashboard").into_response();
    set_cookie(
        &mut response,
        auth::session_cookie_value(&token, state.config.session_ttl_days * 86_400),
    );
    response
}

fn register_error(
    state: &AppState,
    message: String,
    email: &str,
    display_name: &str,
) -> Response {
    let content = render(
        REGISTER,
        &[
            ("email", esc(email)),
            ("display_name", esc(display_name)),
            (
                "error",
                format!("<div class=\"alert error\">{}</div>", esc(&message)),
            ),
        ],
    );
    (
        StatusCode::BAD_REQUEST,
        Html(page(state, None, "Kayıt ol", &content)),
    )
        .into_response()
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(token) = auth::read_cookie(&headers, auth::SESSION_COOKIE) {
        let _ = state.store.delete_session(&token);
    }
    let mut response = Redirect::to("/").into_response();
    set_cookie(&mut response, auth::session_cookie_cleared());
    response
}

async fn challenges_page(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let user = state.current_user(&headers);
    let mut cards = String::new();
    for info in challenge_infos(&state) {
        let state_label = if info.enrollable {
            "<span class=\"tag ok\">A&#287;&#305;k</span>"
        } else {
            "<span class=\"tag warn\">Yak&#305;nda</span>"
        };
        let chapters = if info.chapter_count > 0 {
            format!(
                "<span class=\"tag\">{} b&ouml;&uuml;m</span>",
                info.chapter_count
            )
        } else {
            String::new()
        };
        cards.push_str(&format!(
            "<article class=\"challenge-card\">\
             <h3>{}</h3><p>{}</p>\
             <div class=\"tags\"><span class=\"tag lang\">{}</span>{} {}</div>\
             <a class=\"btn {} primary\" href=\"/challenges/{}\">{}</a></article>",
            esc(&info.title),
            esc(&info.summary),
            esc(&info.language),
            state_label,
            chapters,
            if info.enrollable { "" } else { "ghost" },
            info.id.as_str(),
            if info.enrollable {
                "Ba&scaron;la"
            } else {
                "Detay"
            }
        ));
    }
    let content = render(CHALLENGES, &[("cards", cards)]);
    Html(page(&state, user.as_ref(), "Challenge'lar", &content))
}

async fn challenge_page(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let user = state.current_user(&headers);
    let Some(challenge_id) = ChallengeId::parse(&id) else {
        return not_found(&state, user.as_ref(), "Challenge bulunamadı");
    };
    let Some(content) = state.challenge(challenge_id) else {
        return challenge_soon(&state, user.as_ref(), challenge_id);
    };

    let enrollment = user
        .as_ref()
        .and_then(|u| find_enrollment(&state, &u.id, challenge_id));

    let mut items = String::new();
    for chapter in chapter_infos(content) {
        let status = chapter_status(enrollment.as_ref(), &chapter.id);
        let (row_class, tag_class, label) = match status {
            ChapterStatus::Passed => ("passed", "ok", "Geçildi"),
            ChapterStatus::Available => ("available", "warn", "Açık"),
            ChapterStatus::Locked => ("locked", "", "Kilitli"),
        };
        // Kilitli bölümler bağlantı değildir; açık ve geçilmiş bölümler detay
        // sayfasına gider.
        let title_html = if status == ChapterStatus::Locked {
            format!("<span class=\"chapter-title\">{}</span>", esc(&chapter.title))
        } else {
            format!(
                "<a class=\"chapter-title\" href=\"/challenges/{}/chapters/{}\">{}</a>",
                challenge_id.as_str(),
                esc(&chapter.id),
                esc(&chapter.title)
            )
        };
        items.push_str(&format!(
            "<li class=\"chapter-row {row_class}\">\
             <span class=\"idx\">{}</span>\
             <div class=\"chapter-body\">{title_html}\
             <p class=\"chapter-summary\">{}</p></div>\
             <span class=\"tag {tag_class}\">{label}</span></li>",
            chapter.order,
            esc(&chapter.summary)
        ));
    }

    let enroll_box = match enrollment {
        Some(enrollment) => {
            let passed = enrollment.passed_count();
            let total = enrollment.chapters.len();
            format!(
                "<div class=\"panel\">\
                 <h2>Kayıtlısın</h2>\
                 <p class=\"muted small\"><strong>{}</strong> / {} bölüm geçildi.</p>\
                 <div class=\"progress\"><span style=\"width:{}%\"></span></div>\
                 <p class=\"repo\">{}</p>\
                 <a class=\"btn primary\" href=\"/dashboard\">Panelde devam et</a>\
                 </div>",
                passed,
                total,
                if total == 0 { 0 } else { passed * 100 / total },
                esc(&enrollment.repo_url)
            )
        }
        None => {
            if challenge_id.is_enrollable() {
                "<div class=\"panel\">\
                 <h2>Ba&scaron;la</h2>\
                 <p class=\"muted small\">Kayıt olunca sistem GitHub reposunu kurar, \
                 starter kodu ve b&ouml;&uuml;m testlerini i&ccedil;ine yazar.</p>\
                 <form method=\"post\" action=\"/challenges/{}/enroll\">\
                 <button class=\"btn primary\" type=\"submit\">Repo kur ve ba&scaron;la</button></form>\
                 </div>"
                    .replace("{}", challenge_id.as_str())
            } else {
                "<div class=\"panel\"><h2>Ba&scaron;la</h2>\
                 <p class=\"muted small\">Bu challenge i&ccedil;eriği yakında hazırlanıyor.</p></div>"
                    .to_string()
            }
        }
    };

    let meta = format!(
        "<div class=\"meta\">\
         <span class=\"meta-chip\">{}</span>\
         <span class=\"meta-chip\">{} b&ouml;&uuml;m</span>\
         <span class=\"meta-chip {}\">{}</span>\
         </div>",
        esc(&content.language),
        content.chapters.len(),
        if challenge_id.is_enrollable() { "ok" } else { "warn" },
        if challenge_id.is_enrollable() {
            "A&ccedil;&#305;k"
        } else {
            "Yak&#305;nda"
        }
    );

    let body = render(
        CHALLENGE,
        &[
            ("title", esc(&content.title)),
            ("summary", esc(&content.summary)),
            ("meta", meta),
            ("chapter_count", content.chapters.len().to_string()),
            ("chapters", items),
            ("enroll_box", enroll_box),
        ],
    );
    Html(page(&state, user.as_ref(), &content.title, &body)).into_response()
}

/// İçeriği henüz hazırlanmamış challenge için bilgilendirme sayfası.
///
/// Katalogda görünen ama içeriği olmayan challenge'lar (Snake, Pong) listede
/// "Detay" düğmesiyle listelenir; bu sayfa 404 yerine bilgi verir.
fn challenge_soon(state: &AppState, user: Option<&User>, challenge_id: ChallengeId) -> Response {
    let body = format!(
        "<section class=\"detail\">\
         <p class=\"crumb\"><a href=\"/challenges\">Challenge'lar</a> \
         <span class=\"sep\">&rsaquo;</span> <span>{}</span></p>\
         <header class=\"detail-head\"><div class=\"detail-main\">\
         <p class=\"eyebrow\">Coding challenge</p>\
         <h1>{}</h1><p class=\"lede\">{}</p></div></header>\
         <div class=\"panel\"><div class=\"alert info\">Bu challenge içeriği \
         yakında hazırlanıyor. Bölümler ve testler eklendiğinde burada \
         görünecek.</div>\
         <a class=\"btn\" href=\"/challenges\">Challenge'lar</a></div></section>",
        esc(challenge_id.title()),
        esc(challenge_id.title()),
        esc(challenge_id.summary())
    );
    Html(page(state, user, challenge_id.title(), &body)).into_response()
}

async fn chapter_page(
    State(state): State<AppState>,
    Path((id, chapter_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let user = state.current_user(&headers);
    let Some(challenge_id) = ChallengeId::parse(&id) else {
        return not_found(&state, user.as_ref(), "Challenge bulunamadı");
    };
    let Some(content) = state.challenge(challenge_id) else {
        return not_found(&state, user.as_ref(), "Bu challenge içeriği hazır değil");
    };
    let Some(chapter) = content.chapter(&chapter_id) else {
        return not_found(&state, user.as_ref(), "Bölüm bulunamadı");
    };

    let enrollment = user
        .as_ref()
        .and_then(|u| find_enrollment(&state, &u.id, challenge_id));
    let status = chapter_status(enrollment.as_ref(), &chapter.id);
    let locked = status == ChapterStatus::Locked;

    let badge = match status {
        ChapterStatus::Passed => "<span class=\"status-pill ok\">Ge&ccedil;ildi</span>",
        ChapterStatus::Available => "<span class=\"status-pill warn\">A&ccedil;&#305;k</span>",
        ChapterStatus::Locked => "<span class=\"status-pill locked\">Kilitli</span>",
    };

    let locked_notice = if locked {
        "<div class=\"alert info\">Bu b&ouml;&uuml;m kilitli. &Ouml;nceki b&ouml;&uuml;m\
         ge&ccedil;ilmeden a&ccedil;&#305;lamaz.</div>"
            .to_string()
    } else {
        String::new()
    };

    // Bölümün komşuları: altta önceki/sonraki gezinme çubuğu.
    let total = content.chapters.len();
    let position = content
        .chapters
        .iter()
        .position(|c| c.id == chapter.id)
        .unwrap_or(0);
    let previous = position.checked_sub(1).and_then(|i| content.chapters.get(i));
    let next = content.chapters.get(position + 1);
    let pager = build_pager(challenge_id, previous, next);

    let task_files = chapter_task_files(chapter);
    let files = if task_files.is_empty() {
        String::new()
    } else {
        let chips = task_files
            .iter()
            .map(|file| format!("<span class=\"file-chip\">{}</span>", esc(file)))
            .collect::<String>();
        format!(
            "<div class=\"files\"><span class=\"files-label\">D&uuml;zenleyeceğin dosyalar:</span>{chips}</div>"
        )
    };

    let body = render(
        CHAPTER,
        &[
            ("challenge_id", challenge_id.as_str().to_string()),
            ("challenge_title", esc(&content.title)),
            ("order", chapter.order.to_string()),
            ("total", total.to_string()),
            ("title", esc(&chapter.title)),
            ("summary", esc(&chapter.summary)),
            ("status_badge", badge.to_string()),
            ("locked_notice", locked_notice),
            ("files", files),
            (
                "instructions",
                markdown_to_html(strip_leading_heading(&chapter.instructions)),
            ),
            ("tests_source", esc(&chapter.tests_source)),
            ("pager", pager),
        ],
    );
    Html(page(&state, user.as_ref(), &chapter.title, &body)).into_response()
}

/// Bölümün öğrencinin düzenleyeceği dosyaları.
///
/// `lib.rs` ve `main.rs` modül bağlantısı olduğu için atlanır; geriye
/// başka dosya kalmazsa tüm dosyalar listelenir.
fn chapter_task_files(chapter: &Chapter) -> Vec<String> {
    let all: Vec<String> = chapter
        .files
        .iter()
        .map(|(target, _)| target.clone())
        .collect();
    let task: Vec<String> = all
        .iter()
        .filter(|target| target.as_str() != "src/lib.rs" && target.as_str() != "src/main.rs")
        .cloned()
        .collect();
    if task.is_empty() {
        all
    } else {
        task
    }
}

/// Bölüm sayfasının altındaki önceki/sonraki gezinme çubuğu.
fn build_pager(
    challenge_id: ChallengeId,
    previous: Option<&Chapter>,
    next: Option<&Chapter>,
) -> String {
    let mut parts = String::new();
    if let Some(previous) = previous {
        parts.push_str(&format!(
            "<a class=\"prev\" href=\"/challenges/{}/chapters/{}\">\
             <span class=\"dir\">&larr; &Ouml;nceki</span>\
             <span class=\"name\">{}</span></a>",
            challenge_id.as_str(),
            esc(&previous.id),
            esc(&previous.title)
        ));
    }
    if let Some(next) = next {
        parts.push_str(&format!(
            "<a class=\"next\" href=\"/challenges/{}/chapters/{}\">\
             <span class=\"dir\">Sonraki &rarr;</span>\
             <span class=\"name\">{}</span></a>",
            challenge_id.as_str(),
            esc(&next.id),
            esc(&next.title)
        ));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("<nav class=\"pager\">{parts}</nav>")
    }
}

async fn dashboard(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let Some(user) = state.current_user(&headers) else {
        return Redirect::to("/login").into_response();
    };

    let mut body = String::new();
    let enrollments = state.store.enrollments_of(&user.id);
    if enrollments.is_empty() {
        body.push_str(
            "<div class=\"panel\"><h2>Henüz kayıt olmadın</h2>\
             <p class=\"muted\">Bir challenge seçip repo kurulumunu başla.</p>\
             <a class=\"btn primary\" href=\"/challenges\">Challenge'lar</a></div>",
        );
    } else {
        for enrollment in &enrollments {
            body.push_str(&enrollment_card(enrollment));
        }
    }

    let token_state = if user.github_token.is_some() {
        "Kaydedilmiş (gizli)"
    } else {
        ""
    };

    let content = render(
        DASHBOARD,
        &[
            (
                "greeting",
                format!("Hoş geldin, {}.", esc(&user.display_name)),
            ),
            ("enrollments", body),
            ("github_token_set", token_state.to_string()),
            ("install_panel", install::summary_panel(&state.config)),
        ],
    );
    Html(page(&state, Some(&user), "Panel", &content)).into_response()
}

/// Kurulum sayfası: winget komutları ve bağlantıları.
async fn install_page(State(state): State<AppState>, headers: HeaderMap) -> Html<String> {
    let user = state.current_user(&headers);
    let content = install::page_body(&state.config);
    Html(page(&state, user.as_ref(), "Kurulum", &content))
}

fn enrollment_card(enrollment: &Enrollment) -> String {
    let passed = enrollment.passed_count();
    let total = enrollment.chapters.len();
    let percent = if total == 0 { 0 } else { passed * 100 / total };
    let mut chapters = String::new();
    for chapter in &enrollment.chapters {
        let (class, label) = match chapter.status {
            ChapterStatus::Passed => ("passed", "geçildi"),
            ChapterStatus::Available => ("available", "açık"),
            ChapterStatus::Locked => ("", "kilitli"),
        };
        // Kilitli bölümler bağlantı değildir; açık ve geçilmiş bölümler detay
        // sayfasına gider.
        let name = if chapter.status == ChapterStatus::Locked {
            format!("<span class=\"name\">{}</span>", esc(&chapter.title))
        } else {
            format!(
                "<a class=\"name\" href=\"/challenges/{}/chapters/{}\">{}</a>",
                enrollment.challenge.as_str(),
                esc(&chapter.chapter_id),
                esc(&chapter.title)
            )
        };
        chapters.push_str(&format!(
            "<li><span class=\"idx\">{}</span>{}\
             <span class=\"state {class}\">{label}</span></li>",
            chapters_count(&enrollment.chapters, &chapter.chapter_id),
            name
        ));
    }
    let current_chapter = format!(
        "<a href=\"/challenges/{}/chapters/{}\">{}</a>",
        enrollment.challenge.as_str(),
        esc(&enrollment.current_chapter),
        esc(&enrollment.current_chapter)
    );
    format!(
        "<div class=\"enrollment\">\
         <div class=\"enrollment-head\"><h3>{}</h3><span class=\"tag\">{} / {} bölüm</span></div>\
         <div class=\"progress\"><span style=\"width:{percent}%\"></span></div>\
         <p class=\"repo\">{}</p>\
         <ol class=\"chapters\">{chapters}</ol>\
         <p class=\"muted\">Açık bölüm: <strong>{}</strong></p>\
         <span class=\"cmd\">rustgamer download</span>\
         <span class=\"cmd\">rustgamer ping</span>\
         <span class=\"cmd\">rustgamer submit</span>\
         </div>",
        esc(challenge_title(enrollment)),
        passed,
        total,
        esc(&enrollment.repo_url),
        current_chapter
    )
}

fn chapters_count(chapters: &[rustgamer_core::ChapterProgress], chapter_id: &str) -> usize {
    chapters
        .iter()
        .position(|c| c.chapter_id == chapter_id)
        .map(|index| index + 1)
        .unwrap_or(1)
}

fn challenge_title(enrollment: &Enrollment) -> &'static str {
    enrollment.challenge.title()
}

async fn enroll(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(user) = state.current_user(&headers) else {
        return Redirect::to("/login").into_response();
    };
    let Some(challenge_id) = ChallengeId::parse(&id) else {
        return not_found(&state, Some(&user), "Challenge bulunamadı");
    };
    if !challenge_id.is_enrollable() {
        return not_found(&state, Some(&user), "Bu challenge içeriği hazır değil");
    }
    if find_enrollment(&state, &user.id, challenge_id).is_some() {
        return Redirect::to("/dashboard").into_response();
    }
    let Some(_content) = state.challenge(challenge_id) else {
        return not_found(&state, Some(&user), "Bu challenge içeriği hazır değil");
    };

    match crate::service::create_enrollment(&state, &user, challenge_id).await {
        Ok(_) => Redirect::to("/dashboard").into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html(page(
                &state,
                Some(&user),
                "Hata",
                &format!(
                    "<div class=\"narrow\"><h1>Repo kurulamadı</h1>\
                     <div class=\"alert error\">{}</div>\
                     <a class=\"btn\" href=\"/challenges/{}\">Geri dön</a></div>",
                    esc(&format!("{err:#}")),
                    challenge_id.as_str()
                ),
            )),
        )
            .into_response(),
    }
}

async fn save_github_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<std::collections::HashMap<String, String>>,
) -> Response {
    let Some(user) = state.current_user(&headers) else {
        return Redirect::to("/login").into_response();
    };
    let mut updated = user.clone();
    let token = form
        .get("github_token")
        .map(|t| t.trim().to_string())
        .unwrap_or_default();
    updated.github_token = if token.is_empty() { None } else { Some(token) };
    let _ = state.store.update_user(updated);
    Redirect::to("/dashboard").into_response()
}

fn find_enrollment(
    state: &AppState,
    user_id: &str,
    challenge: ChallengeId,
) -> Option<Enrollment> {
    state
        .store
        .enrollments_of(user_id)
        .into_iter()
        .find(|e| e.challenge == challenge)
}

fn not_found(state: &AppState, user: Option<&User>, message: &str) -> Response {
    (
        StatusCode::NOT_FOUND,
        Html(page(
            state,
            user,
            "Bulunamadı",
            &format!(
                "<div class=\"narrow\"><h1>404</h1><div class=\"alert info\">{}</div>\
                 <a class=\"btn\" href=\"/\">Ana sayfa</a></div>",
                esc(message)
            ),
        )),
    )
        .into_response()
}
