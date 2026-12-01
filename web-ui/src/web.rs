//! Pages, the JSON API, and the protections around them.

use std::fs;
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use minijinja::value::Serde;
use minijinja::{Environment, Value, context};
use serde::Deserialize;
use serde_json::json;

use crate::ai::AiClient;
use crate::catalog::{Catalog, Challenge};
use crate::runner::Runner;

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
        .route("/", get(home))
        .route("/challenge/{*id}", get(challenge_page))
        .route("/tracks/{name}", get(track_page))
        .route("/scoreboard", get(scoreboard_page))
        .route("/static/{file}", get(static_file))
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route("/api/run", post(run_tests))
        .route("/api/save", post(save_solution))
        .route("/api/submission", get(load_submission))
        .route("/api/ai/status", get(ai_status))
        .route("/api/ai/review", post(ai_review))
        .route("/api/ai/hint", post(ai_hint))
        .route("/api/ai/questions", post(ai_questions))
        .fallback(|| async { page_not_found("There's no page here.") })
        .layer(DefaultBodyLimit::max(MAX_CODE_BYTES + 16 * 1024))
        .layer(middleware::from_fn_with_state(state.clone(), protect))
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Protections
// ---------------------------------------------------------------------------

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
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' https://github.com https://avatars.githubusercontent.com; \
             object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
        ),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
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

/// An API error: a status and a message, sent as `{"error": message}`.
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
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

fn api_error(status: StatusCode, message: impl Into<String>) -> Response {
    ApiError::new(status, message).into_response()
}

fn valid_username(name: &str) -> bool {
    (1..=39).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

// ---------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------

fn templates() -> &'static Environment<'static> {
    static TEMPLATES: std::sync::OnceLock<Environment<'static>> = std::sync::OnceLock::new();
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

fn render(name: &str, values: minijinja::Value) -> Response {
    match templates()
        .get_template(name)
        .and_then(|template| template.render(values))
    {
        Ok(html) => Html(html).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("template error: {error}"),
        )
            .into_response(),
    }
}

fn page_not_found(message: &str) -> Response {
    let mut response = render("not_found.html", context! { message });
    *response.status_mut() = StatusCode::NOT_FOUND;
    response
}

async fn home(State(state): State<AppState>) -> Response {
    let catalog = &state.catalog;
    let tracks: Vec<_> = catalog
        .tracks
        .iter()
        .map(|track| context! { track => Value::from(Serde(track)), count => track.challenges.len() })
        .collect();
    let classic: Vec<_> = catalog
        .classic()
        .map(|challenge| {
            let solved = challenge
                .scoreboard
                .iter()
                .filter(|row| row.completed())
                .count();
            context! { challenge => Value::from(Serde(challenge)), solved }
        })
        .collect();
    render("home.html", context! { classic, tracks })
}

async fn challenge_page(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let Some(challenge) = state.catalog.challenge(&id) else {
        return page_not_found("There's no challenge with that name.");
    };
    let track = challenge
        .track
        .as_deref()
        .and_then(|name| state.catalog.track(name));
    render(
        "challenge.html",
        context! {
            challenge => Value::from(Serde(challenge)),
            track => Value::from(Serde(track)),
            ai_enabled => state.ai.is_some(),
        },
    )
}

async fn track_page(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    let Some(track) = state.catalog.track(&name) else {
        return page_not_found("There's no track with that name.");
    };
    let challenges = state.catalog.track_challenges(track);
    let readme = fs::read_to_string(
        state
            .catalog
            .root
            .join("crates")
            .join(&track.name)
            .join("README.md"),
    )
    .map(|text| crate::catalog::markdown_to_html(&text))
    .unwrap_or_default();
    render(
        "track.html",
        context! {
            track => Value::from(Serde(track)),
            challenges => Value::from(Serde(&challenges)),
            readme,
        },
    )
}

async fn scoreboard_page(State(state): State<AppState>) -> Response {
    let catalog = &state.catalog;
    let classic = catalog.leaderboard(catalog.classic());
    let classic_total = catalog.classic().count();
    let tracks: Vec<_> = catalog
        .tracks
        .iter()
        .map(|track| {
            let board = catalog.leaderboard(catalog.track_challenges(track).into_iter());
            context! {
                track => Value::from(Serde(track)),
                board => Value::from(Serde(&board)),
                total => track.challenges.len(),
            }
        })
        .collect();
    render(
        "scoreboard.html",
        context! { classic => Value::from(Serde(&classic)), classic_total, tracks },
    )
}

async fn static_file(Path(file): Path<String>) -> Response {
    let (body, content_type) = match file.as_str() {
        "style.css" => (
            include_str!("../static/style.css"),
            "text/css; charset=utf-8",
        ),
        "app.js" => (
            include_str!("../static/app.js"),
            "text/javascript; charset=utf-8",
        ),
        _ => return api_error(StatusCode::NOT_FOUND, "no such file"),
    };
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// The API
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct CodeRequest {
    challenge: String,
    code: String,
}

/// Reads a body with a challenge and code, checking both.
fn code_request(
    state: &AppState,
    body: Result<Json<CodeRequest>, JsonRejection>,
) -> Result<(Challenge, String), ApiError> {
    let Json(request) =
        body.map_err(|rejection| ApiError::new(StatusCode::BAD_REQUEST, rejection.body_text()))?;
    let challenge = state
        .catalog
        .challenge(&request.challenge)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "no such challenge"))?
        .clone();
    if request.code.len() > MAX_CODE_BYTES {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "the code is too long",
        ));
    }
    Ok((challenge, request.code))
}

async fn run_tests(
    State(state): State<AppState>,
    body: Result<Json<CodeRequest>, JsonRejection>,
) -> Response {
    match code_request(&state, body) {
        Ok((challenge, code)) => Json(state.runner.run(&challenge, &code).await).into_response(),
        Err(error) => error.into_response(),
    }
}

#[derive(Deserialize)]
struct SaveRequest {
    challenge: String,
    username: String,
    code: String,
}

/// Saves the code where `create_submission.sh` would put it, ready to commit.
async fn save_solution(
    State(state): State<AppState>,
    body: Result<Json<SaveRequest>, JsonRejection>,
) -> Response {
    let Ok(Json(request)) = body else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "expected challenge, username and code",
        );
    };
    if !valid_username(&request.username) {
        return api_error(
            StatusCode::BAD_REQUEST,
            "that isn't a valid GitHub username",
        );
    }
    let Some(challenge) = state.catalog.challenge(&request.challenge) else {
        return api_error(StatusCode::NOT_FOUND, "no such challenge");
    };
    if request.code.len() > MAX_CODE_BYTES {
        return api_error(StatusCode::PAYLOAD_TOO_LARGE, "the code is too long");
    }
    let challenge_dir = state.catalog.root.join(&challenge.id);
    let dir = challenge_dir.join("submissions").join(&request.username);
    let saved = fs::create_dir_all(&dir)
        .and_then(|()| fs::write(dir.join("solution.rs"), &request.code))
        .and_then(|()| write_submission_manifest(&challenge_dir, &dir));
    match saved {
        Ok(()) => {
            let path = format!(
                "{}/submissions/{}/solution.rs",
                challenge.id, request.username
            );
            Json(json!({"path": path})).into_response()
        }
        Err(error) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("couldn't save: {error}"),
        ),
    }
}

/// The same local Cargo.toml `create_submission.sh` writes, so `cargo test`
/// works in the submission folder too.
fn write_submission_manifest(
    challenge_dir: &std::path::Path,
    dir: &std::path::Path,
) -> std::io::Result<()> {
    let manifest = dir.join("Cargo.toml");
    if manifest.exists() {
        return Ok(());
    }
    let original = fs::read_to_string(challenge_dir.join("Cargo.toml"))?;
    let adapted: String = original
        .lines()
        .map(|line| match line {
            "path = \"src/lib.rs\"" => String::from("path = \"solution.rs\""),
            _ if line.starts_with("path = \"tests/") => {
                line.replacen("path = \"tests/", "path = \"../../tests/", 1)
            }
            _ => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(manifest, format!("{adapted}\n\n[workspace]\n"))
}

#[derive(Deserialize)]
struct SubmissionQuery {
    challenge: String,
    username: String,
}

async fn load_submission(
    State(state): State<AppState>,
    Query(query): Query<SubmissionQuery>,
) -> Response {
    if !valid_username(&query.username) {
        return api_error(
            StatusCode::BAD_REQUEST,
            "that isn't a valid GitHub username",
        );
    }
    let Some(challenge) = state.catalog.challenge(&query.challenge) else {
        return api_error(StatusCode::NOT_FOUND, "no such challenge");
    };
    let path = state
        .catalog
        .root
        .join(&challenge.id)
        .join("submissions")
        .join(&query.username)
        .join("solution.rs");
    match fs::read_to_string(path) {
        Ok(code) => Json(json!({"code": code})).into_response(),
        Err(_) => api_error(StatusCode::NOT_FOUND, "no saved solution"),
    }
}

async fn ai_status(State(state): State<AppState>) -> Response {
    match &state.ai {
        Some(ai) => {
            Json(json!({"enabled": true, "provider": ai.config.provider, "model": ai.config.model}))
        }
        None => Json(json!({"enabled": false})),
    }
    .into_response()
}

fn ai_client(state: &AppState) -> Result<Arc<AiClient>, ApiError> {
    state.ai.clone().ok_or_else(|| {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "AI features are off: set ANTHROPIC_API_KEY, GEMINI_API_KEY or OPENAI_API_KEY and restart",
        )
    })
}

fn ai_failed(error: crate::ai::AiError) -> Response {
    api_error(StatusCode::BAD_GATEWAY, error.to_string())
}

async fn ai_review(
    State(state): State<AppState>,
    body: Result<Json<CodeRequest>, JsonRejection>,
) -> Response {
    let (ai, (challenge, code)) = match (ai_client(&state), code_request(&state, body)) {
        (Ok(ai), Ok(request)) => (ai, request),
        (Err(error), _) | (_, Err(error)) => return error.into_response(),
    };
    match ai.review(&challenge, &code).await {
        Ok(review) => Json(review).into_response(),
        Err(error) => ai_failed(error),
    }
}

#[derive(Deserialize)]
struct HintRequest {
    challenge: String,
    code: String,
    #[serde(default = "first_level")]
    level: u8,
}

fn first_level() -> u8 {
    1
}

async fn ai_hint(
    State(state): State<AppState>,
    body: Result<Json<HintRequest>, JsonRejection>,
) -> Response {
    let ai = match ai_client(&state) {
        Ok(ai) => ai,
        Err(error) => return error.into_response(),
    };
    let Ok(Json(request)) = body else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "expected challenge, code and level",
        );
    };
    let level = request.level.clamp(1, 3);
    let pair = code_request(
        &state,
        Ok(Json(CodeRequest {
            challenge: request.challenge,
            code: request.code,
        })),
    );
    let (challenge, code) = match pair {
        Ok(pair) => pair,
        Err(error) => return error.into_response(),
    };
    match ai.hint(&challenge, &code, level).await {
        Ok(hint) => Json(json!({"hint": hint, "level": level})).into_response(),
        Err(error) => ai_failed(error),
    }
}

async fn ai_questions(
    State(state): State<AppState>,
    body: Result<Json<CodeRequest>, JsonRejection>,
) -> Response {
    let (ai, (challenge, code)) = match (ai_client(&state), code_request(&state, body)) {
        (Ok(ai), Ok(request)) => (ai, request),
        (Err(error), _) | (_, Err(error)) => return error.into_response(),
    };
    match ai.questions(&challenge, &code).await {
        Ok(questions) => Json(json!({"questions": questions})).into_response(),
        Err(error) => ai_failed(error),
    }
}
