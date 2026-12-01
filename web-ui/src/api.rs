//! The JSON API the pages use. The routes and fields follow the Go
//! version's, so the two web UIs work the same way.

use std::fs;
use std::path::Path as FsPath;
use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ai::{AiClient, HINT_LEVELS};
use crate::catalog::Challenge;
use crate::progress::{self, valid_username};
use crate::runner::TestCase;
use crate::web::{ApiError, AppState, MAX_CODE_BYTES};

type ApiResult<T> = Result<Json<T>, ApiError>;

/// The body of a JSON request, or a 400 that says what was wrong with it.
fn body<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    body.map(|Json(value)| value)
        .map_err(|rejection| ApiError::new(StatusCode::BAD_REQUEST, rejection.body_text()))
}

fn classic(state: &AppState, number: u32) -> Result<&Challenge, ApiError> {
    state
        .catalog
        .classic_challenge(number)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "no such challenge"))
}

fn check_code(code: &str) -> Result<(), ApiError> {
    if code.len() > MAX_CODE_BYTES {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "the code is too long",
        ));
    }
    Ok(())
}

fn check_username(name: &str) -> Result<(), ApiError> {
    if !valid_username(name) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "that isn't a valid GitHub username",
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Challenges
// ---------------------------------------------------------------------------

/// The classic challenges, for the interview simulator.
pub async fn challenges(State(state): State<AppState>) -> Json<serde_json::Value> {
    let list: Vec<_> = state
        .catalog
        .classic()
        .map(|challenge| {
            json!({
                "id": challenge.number,
                "title": challenge.title,
                "difficulty": challenge.difficulty,
            })
        })
        .collect();
    Json(json!(list))
}

pub async fn challenge(
    State(state): State<AppState>,
    Path(number): Path<u32>,
) -> ApiResult<serde_json::Value> {
    let challenge = classic(&state, number)?;
    Ok(Json(json!({
        "id": challenge.number,
        "title": challenge.title,
        "difficulty": challenge.difficulty,
        "description": challenge.readme_markdown,
        "descriptionHtml": challenge.readme_html,
        "template": challenge.starter_code,
    })))
}

/// A classic challenge's scoreboard, completed rows first.
pub async fn challenge_scoreboard(
    State(state): State<AppState>,
    Path(number): Path<u32>,
) -> ApiResult<Vec<progress::Entry>> {
    let challenge = classic(&state, number)?;
    Ok(Json(progress::entries(&state.catalog, challenge).await))
}

// ---------------------------------------------------------------------------
// Running and saving solutions
// ---------------------------------------------------------------------------

/// What a test run gives back.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    /// The code compiled and every test passed.
    pub passed: bool,
    pub compiled: bool,
    pub timed_out: bool,
    pub tests_passed: usize,
    pub tests_total: usize,
    pub tests: Vec<TestCase>,
    /// cargo's output, for compiler errors and failure messages.
    pub output: String,
    pub execution_ms: u64,
}

async fn run_code(state: &AppState, challenge: &Challenge, code: &str) -> RunResult {
    let started = Instant::now();
    let report = state.runner.run(challenge, code).await;
    let total = report.passed + report.failed;
    RunResult {
        passed: report.compiled && total > 0 && report.failed == 0,
        compiled: report.compiled,
        timed_out: report.timed_out,
        tests_passed: report.passed,
        tests_total: total,
        tests: report.tests,
        output: report.output,
        execution_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRequest {
    challenge_id: u32,
    code: String,
}

pub async fn run(
    State(state): State<AppState>,
    request: Result<Json<RunRequest>, JsonRejection>,
) -> ApiResult<RunResult> {
    let request = body(request)?;
    let challenge = classic(&state, request.challenge_id)?;
    check_code(&request.code)?;
    Ok(Json(run_code(&state, challenge, &request.code).await))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitRequest {
    username: String,
    challenge_id: u32,
    code: String,
}

/// Runs the tests before a solution is saved and submitted; the page shows
/// how to save it and open a pull request when they all pass.
pub async fn submit(
    State(state): State<AppState>,
    request: Result<Json<SubmitRequest>, JsonRejection>,
) -> ApiResult<RunResult> {
    let request = body(request)?;
    check_username(&request.username)?;
    let challenge = classic(&state, request.challenge_id)?;
    check_code(&request.code)?;
    Ok(Json(run_code(&state, challenge, &request.code).await))
}

/// Where a solution was saved, and the commands that put it in a pull
/// request.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    pub success: bool,
    pub message: String,
    /// The solution's path from the repository root.
    pub file_path: String,
    pub git_commands: Vec<String>,
}

/// Saves the code where `create_submission.sh` would put it, with the same
/// local Cargo.toml, ready to commit.
fn save_solution(
    state: &AppState,
    challenge: &Challenge,
    username: &str,
    code: &str,
    commit_message: String,
) -> Result<SaveResult, ApiError> {
    check_username(username)?;
    check_code(code)?;
    let root = &state.catalog.root;
    let challenge_dir = root.join(&challenge.id);
    let dir = challenge_dir.join("submissions").join(username);
    fs::create_dir_all(&dir)
        .and_then(|()| fs::write(dir.join("solution.rs"), code))
        .and_then(|()| write_submission_manifest(&challenge_dir, &dir))
        .map_err(|error| {
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("couldn't save the solution: {error}"),
            )
        })?;
    let file_path = format!("{}/submissions/{username}/solution.rs", challenge.id);
    Ok(SaveResult {
        success: true,
        message: format!("Saved to {file_path}"),
        git_commands: vec![
            format!("cd {}", root.display()),
            format!("git add {file_path}"),
            format!("git commit -m \"{commit_message}\""),
            String::from("git push origin main"),
        ],
        file_path,
    })
}

/// The same local Cargo.toml `create_submission.sh` writes, so `cargo test`
/// works in the submission folder too. It's gitignored.
fn write_submission_manifest(challenge_dir: &FsPath, dir: &FsPath) -> std::io::Result<()> {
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

pub async fn save(
    State(state): State<AppState>,
    request: Result<Json<SubmitRequest>, JsonRejection>,
) -> ApiResult<SaveResult> {
    let request = body(request)?;
    let challenge = classic(&state, request.challenge_id)?;
    let message = format!(
        "Add solution for Challenge {} by {}",
        challenge.number, request.username
    );
    save_solution(&state, challenge, &request.username, &request.code, message).map(Json)
}

#[derive(Deserialize)]
pub struct TrackRunRequest {
    code: String,
    #[serde(default)]
    username: String,
}

/// Runs a crate-track challenge's tests: `test` from the Run Tests button,
/// `submit` from Submit Solution, which also needs a username.
pub async fn run_track_challenge(
    State(state): State<AppState>,
    Path((name, slug, action)): Path<(String, String, String)>,
    request: Result<Json<TrackRunRequest>, JsonRejection>,
) -> ApiResult<RunResult> {
    let request = body(request)?;
    let challenge = state
        .catalog
        .track_challenge(&name, &slug)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "no such challenge"))?;
    match action.as_str() {
        "test" => {}
        "submit" => check_username(&request.username)?,
        _ => {
            return Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "the action must be test or submit",
            ));
        }
    }
    check_code(&request.code)?;
    Ok(Json(run_code(&state, challenge, &request.code).await))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackSaveRequest {
    username: String,
    crate_name: String,
    challenge_id: String,
    code: String,
}

pub async fn save_track_challenge(
    State(state): State<AppState>,
    request: Result<Json<TrackSaveRequest>, JsonRejection>,
) -> ApiResult<SaveResult> {
    let request = body(request)?;
    let challenge = state
        .catalog
        .track_challenge(&request.crate_name, &request.challenge_id)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "no such challenge"))?;
    let message = format!(
        "Add solution for {} {} by {}",
        request.crate_name, request.challenge_id, request.username
    );
    save_solution(&state, challenge, &request.username, &request.code, message).map(Json)
}

// ---------------------------------------------------------------------------
// Progress and leaderboards
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct UsernameRequest {
    username: String,
}

pub async fn refresh_attempts(
    State(state): State<AppState>,
    request: Result<Json<UsernameRequest>, JsonRejection>,
) -> ApiResult<serde_json::Value> {
    let request = body(request)?;
    check_username(&request.username)?;
    let attempts = progress::attempts(&state.catalog, &request.username);
    Ok(Json(json!({
        "success": true,
        "username": request.username,
        "attemptedIds": attempts.attempted_ids,
        "scores": attempts.scores,
    })))
}

pub async fn git_username(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(match progress::git_username(&state.catalog.root).await {
        Some((username, source)) => {
            json!({"success": true, "username": username, "source": source})
        }
        None => json!({"success": false, "username": "", "source": "not-found"}),
    })
}

pub async fn main_scoreboard_rank(
    State(state): State<AppState>,
    Query(request): Query<UsernameRequest>,
) -> ApiResult<serde_json::Value> {
    check_username(&request.username)?;
    let board = progress::main_leaderboard(&state.catalog);
    Ok(Json(json!({
        "success": true,
        "username": request.username,
        "rank": progress::rank_of(&board, &request.username),
    })))
}

pub async fn main_leaderboard(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(json!({
        "success": true,
        "leaderboard": progress::main_leaderboard(&state.catalog),
        "totalChallenges": state.catalog.classic().count(),
    }))
}

#[derive(Deserialize)]
pub struct CrateQuery {
    #[serde(rename = "crate")]
    name: String,
}

pub async fn crate_leaderboard(
    State(state): State<AppState>,
    Query(query): Query<CrateQuery>,
) -> ApiResult<serde_json::Value> {
    let track = state
        .catalog
        .track(&query.name)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "no such crate track"))?;
    Ok(Json(json!({
        "success": true,
        "crate": track.name,
        "displayName": track.display_name,
        "leaderboard": progress::track_leaderboard(&state.catalog, track),
        "totalChallenges": track.challenges.len(),
    })))
}

// ---------------------------------------------------------------------------
// AI
// ---------------------------------------------------------------------------

pub async fn ai_status(State(state): State<AppState>) -> Response {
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
            "AI features are off: set ANTHROPIC_API_KEY, GEMINI_API_KEY or OPENAI_API_KEY and restart the server",
        )
    })
}

fn ai_failed(error: crate::ai::AiError) -> ApiError {
    ApiError::new(StatusCode::BAD_GATEWAY, error.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiRequest {
    challenge_id: u32,
    code: String,
    /// The interview so far, for a review.
    #[serde(default)]
    context: String,
    /// Where the learner is, for interview questions.
    #[serde(default)]
    user_progress: String,
    #[serde(default = "first_level")]
    hint_level: u8,
}

fn first_level() -> u8 {
    1
}

/// Checks an AI request and finds its challenge.
fn ai_request(
    state: &AppState,
    request: Result<Json<AiRequest>, JsonRejection>,
) -> Result<(Arc<AiClient>, Challenge, AiRequest), ApiError> {
    let ai = ai_client(state)?;
    let request = body(request)?;
    let challenge = classic(state, request.challenge_id)?.clone();
    check_code(&request.code)?;
    Ok((ai, challenge, request))
}

pub async fn ai_review(
    State(state): State<AppState>,
    request: Result<Json<AiRequest>, JsonRejection>,
) -> ApiResult<crate::ai::Review> {
    let (ai, challenge, request) = ai_request(&state, request)?;
    ai.review(&challenge, &request.code, &request.context)
        .await
        .map(Json)
        .map_err(ai_failed)
}

pub async fn ai_questions(
    State(state): State<AppState>,
    request: Result<Json<AiRequest>, JsonRejection>,
) -> ApiResult<serde_json::Value> {
    let (ai, challenge, request) = ai_request(&state, request)?;
    let questions = ai
        .questions(&challenge, &request.code, &request.user_progress)
        .await
        .map_err(ai_failed)?;
    Ok(Json(json!({"success": true, "questions": questions})))
}

pub async fn ai_hint(
    State(state): State<AppState>,
    request: Result<Json<AiRequest>, JsonRejection>,
) -> ApiResult<serde_json::Value> {
    let (ai, challenge, request) = ai_request(&state, request)?;
    let level = request.hint_level.clamp(1, HINT_LEVELS);
    let hint = ai
        .hint(&challenge, &request.code, level)
        .await
        .map_err(ai_failed)?;
    Ok(Json(
        json!({"success": true, "hint": hint, "hintLevel": level}),
    ))
}
