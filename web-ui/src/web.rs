//! The router, the protections around it, and what the pages and the API
//! share.

use std::sync::{Arc, OnceLock};

use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use minijinja::Environment;
use serde_json::json;

use crate::ai::AiClient;
use crate::catalog::Catalog;
use crate::progress::valid_username;
use crate::runner::Runner;
use crate::{api, pages};

/// The largest solution the API accepts.
pub const MAX_CODE_BYTES: usize = 256 * 1024;

#[derive(Clone)]
pub struct AppState {
    pub catalog: Arc<Catalog>,
    pub runner: Arc<dyn Runner>,
    pub ai: Option<Arc<AiClient>>,
    /// Host names the app answers to, besides localhost; one that starts
    /// with a dot also allows every name ending with it. Requests for any
    /// other host are refused, which stops DNS rebinding attacks.
    pub extra_hosts: Vec<String>,
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(pages::home))
        .route("/challenge/{number}", get(pages::challenge))
        .route("/scoreboard", get(pages::scoreboard))
        .route("/scoreboard/{number}", get(pages::challenge_scoreboard))
        .route("/interview", get(pages::interview))
        .route("/crates/{name}", get(pages::track))
        .route("/crates/{name}/{slug}", get(pages::track_challenge))
        .route("/static/{*path}", get(static_file))
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route("/api/challenges", get(api::challenges))
        .route("/api/challenges/{number}", get(api::challenge))
        .route("/api/scoreboard/{number}", get(api::challenge_scoreboard))
        .route("/api/run", post(api::run))
        .route("/api/submissions", post(api::submit))
        .route("/api/save-to-filesystem", post(api::save))
        .route(
            "/api/crates/{name}/{slug}/{action}",
            post(api::run_track_challenge),
        )
        .route(
            "/api/crates-save-to-filesystem",
            post(api::save_track_challenge),
        )
        .route("/api/refresh-attempts", post(api::refresh_attempts))
        .route("/api/git-username", get(api::git_username))
        .route("/api/main-scoreboard-rank", get(api::main_scoreboard_rank))
        .route("/api/main-leaderboard", get(api::main_leaderboard))
        .route("/api/crate-leaderboard", get(api::crate_leaderboard))
        .route("/api/ai/status", get(api::ai_status))
        .route("/api/ai/code-review", post(api::ai_review))
        .route("/api/ai/interviewer-questions", post(api::ai_questions))
        .route("/api/ai/code-hint", post(api::ai_hint))
        .fallback(|| async { pages::not_found("There's no page here.") })
        .layer(DefaultBodyLimit::max(MAX_CODE_BYTES + 16 * 1024))
        .layer(middleware::from_fn_with_state(state.clone(), protect))
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Protections
// ---------------------------------------------------------------------------

/// Scripts and styles come from this server and the two CDNs the pages use,
/// each file pinned with a Subresource Integrity hash. No inline scripts are
/// allowed, so markup that slips into a page can't run code; inline styles
/// are, because the editor sets its own.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; \
     script-src 'self' https://cdn.jsdelivr.net https://cdnjs.cloudflare.com; \
     style-src 'self' 'unsafe-inline' https://cdn.jsdelivr.net https://cdnjs.cloudflare.com; \
     font-src 'self' https://cdn.jsdelivr.net; \
     img-src 'self' data: https://github.com https://avatars.githubusercontent.com https://raw.githubusercontent.com; \
     connect-src 'self' https://api.github.com; \
     object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

/// The app runs code on the machine it's on, so it only answers requests
/// meant for it: the Host must be local (or listed), and requests that change
/// something must come from the app's own pages, not from another site the
/// browser has open.
async fn protect(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    if !host_allowed(&host, &state.extra_hosts) {
        return api_error(
            StatusCode::FORBIDDEN,
            "this server only answers requests for localhost",
        );
    }
    let changes_something = !matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    if changes_something && !same_origin(request.headers(), &host) {
        return api_error(StatusCode::FORBIDDEN, "cross-site requests aren't allowed");
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    // Avatars and badges load from GitHub; they don't need to know the page.
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}

fn host_allowed(host: &str, extra: &[String]) -> bool {
    let name = if let Some(rest) = host.strip_prefix('[') {
        // [::1]:8080
        rest.split(']').next().unwrap_or_default()
    } else {
        host.rsplit_once(':').map_or(host, |(name, _port)| name)
    };
    let name = name.to_ascii_lowercase();
    matches!(name.as_str(), "localhost" | "127.0.0.1" | "::1")
        || extra.iter().any(|allowed| {
            let allowed = allowed.to_ascii_lowercase();
            match allowed.strip_prefix('.') {
                Some(domain) => name.ends_with(&format!(".{domain}")),
                None => name == allowed,
            }
        })
}

/// Browsers send `Origin` with every cross-site POST, and `Sec-Fetch-Site`
/// too in current versions. Clients like curl send neither, and are allowed.
fn same_origin(headers: &HeaderMap, host: &str) -> bool {
    if let Some(site) = headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
    {
        if !matches!(site, "same-origin" | "none") {
            return false;
        }
    }
    match headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    {
        None => true,
        Some(origin) => origin == format!("http://{host}") || origin == format!("https://{host}"),
    }
}

/// The username the pages saved in the `username` cookie, if it's a valid
/// GitHub username.
pub fn cookie_username(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == "username")
        .map(|(_, value)| value.trim().to_string())
        .filter(|name| valid_username(name))
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// An API error: a status and a message, sent as `{"error": message}`.
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        ApiError {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({"error": self.message}))).into_response()
    }
}

pub fn api_error(status: StatusCode, message: impl Into<String>) -> Response {
    ApiError::new(status, message).into_response()
}

// ---------------------------------------------------------------------------
// Templates and static files
// ---------------------------------------------------------------------------

fn templates() -> &'static Environment<'static> {
    static TEMPLATES: OnceLock<Environment<'static>> = OnceLock::new();
    TEMPLATES.get_or_init(|| {
        let mut env = Environment::new();
        for (name, source) in [
            ("base.html", include_str!("../templates/base.html")),
            ("home.html", include_str!("../templates/home.html")),
            (
                "challenge.html",
                include_str!("../templates/challenge.html"),
            ),
            ("track.html", include_str!("../templates/track.html")),
            (
                "scoreboard.html",
                include_str!("../templates/scoreboard.html"),
            ),
            (
                "challenge_scoreboard.html",
                include_str!("../templates/challenge_scoreboard.html"),
            ),
            (
                "track_scoreboard.html",
                include_str!("../templates/track_scoreboard.html"),
            ),
            (
                "interview.html",
                include_str!("../templates/interview.html"),
            ),
            (
                "not_found.html",
                include_str!("../templates/not_found.html"),
            ),
        ] {
            env.add_template(name, source)
                .expect("the templates are valid");
        }
        env
    })
}

pub fn render(name: &str, values: minijinja::Value) -> Response {
    match templates()
        .get_template(name)
        .and_then(|template| template.render(values))
    {
        Ok(html) => Html(html).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("template error: {error:#}"),
        )
            .into_response(),
    }
}

/// The CSS and JavaScript, built into the binary.
const STATIC_FILES: &[(&str, &str)] = &[
    ("css/base.css", include_str!("../static/css/base.css")),
    ("css/style.css", include_str!("../static/css/style.css")),
    ("css/home.css", include_str!("../static/css/home.css")),
    (
        "css/challenge.css",
        include_str!("../static/css/challenge.css"),
    ),
    ("css/track.css", include_str!("../static/css/track.css")),
    (
        "css/scoreboard.css",
        include_str!("../static/css/scoreboard.css"),
    ),
    (
        "css/challenge-scoreboard.css",
        include_str!("../static/css/challenge-scoreboard.css"),
    ),
    (
        "css/track-scoreboard.css",
        include_str!("../static/css/track-scoreboard.css"),
    ),
    (
        "css/interview.css",
        include_str!("../static/css/interview.css"),
    ),
    ("js/main.js", include_str!("../static/js/main.js")),
    ("js/base.js", include_str!("../static/js/base.js")),
    ("js/home.js", include_str!("../static/js/home.js")),
    ("js/challenge.js", include_str!("../static/js/challenge.js")),
    (
        "js/scoreboard.js",
        include_str!("../static/js/scoreboard.js"),
    ),
    (
        "js/challenge-scoreboard.js",
        include_str!("../static/js/challenge-scoreboard.js"),
    ),
    (
        "js/track-scoreboard.js",
        include_str!("../static/js/track-scoreboard.js"),
    ),
    ("js/interview.js", include_str!("../static/js/interview.js")),
];

async fn static_file(Path(path): Path<String>) -> Response {
    let Some((_, body)) = STATIC_FILES.iter().find(|(name, _)| *name == path) else {
        return api_error(StatusCode::NOT_FOUND, "no such file");
    };
    let content_type = if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else {
        "text/javascript; charset=utf-8"
    };
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        *body,
    )
        .into_response()
}
