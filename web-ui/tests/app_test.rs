use std::collections::HashMap;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use serde_json::{Value, json};
use tower::ServiceExt;
use web_ui::ai::{self, AiConfig, Provider};
use web_ui::catalog::{self, Catalog, Challenge};
use web_ui::runner::{self, RunReport, Runner, TestCase};
use web_ui::{AppState, MAX_CODE_BYTES, app};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Answers every run with one passing and one failing test.
struct FakeRunner;

impl Runner for FakeRunner {
    fn run<'a>(
        &'a self,
        challenge: &'a Challenge,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = RunReport> + Send + 'a>> {
        Box::pin(async move {
            RunReport {
                compiled: true,
                timed_out: false,
                passed: 1,
                failed: 1,
                tests: vec![
                    TestCase {
                        name: format!("{} ok", challenge.id),
                        passed: true,
                    },
                    TestCase {
                        name: format!("{} bytes", code.len()),
                        passed: false,
                    },
                ],
                output: String::from("test result: FAILED"),
            }
        })
    }
}

fn state(root: &Path) -> AppState {
    AppState {
        catalog: Arc::new(Catalog::load(root).expect("the challenges load")),
        runner: Arc::new(FakeRunner),
        ai: None,
        extra_hosts: vec![String::from("practice.internal")],
    }
}

fn real_app() -> Router {
    app(state(&repo_root()))
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    text: String,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or_else(|_| panic!("not JSON: {}", self.text))
    }
}

async fn send(app: &Router, request: Request<Body>) -> Reply {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("the app never fails");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("a body");
    Reply {
        status,
        headers,
        text: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

async fn get(app: &Router, uri: &str) -> Reply {
    let request = Request::get(uri)
        .header(header::HOST, "localhost:8080")
        .body(Body::empty())
        .unwrap();
    send(app, request).await
}

async fn post(app: &Router, uri: &str, body: Value, extra: &[(&str, &str)]) -> Reply {
    let mut request = Request::post(uri)
        .header(header::HOST, "localhost:8080")
        .header(header::CONTENT_TYPE, "application/json");
    for (name, value) in extra {
        request = request.header(*name, *value);
    }
    send(app, request.body(Body::from(body.to_string())).unwrap()).await
}

/// A copy of one challenge in a directory of its own, for tests that write.
struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "web-ui-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        let source = repo_root().join("challenge-1");
        let target = dir.join("challenge-1");
        fs::create_dir_all(target.join("src")).unwrap();
        fs::create_dir_all(target.join("tests")).unwrap();
        for file in [
            "Cargo.toml",
            "README.md",
            "hints.md",
            "learning.md",
            "SCOREBOARD.md",
            "src/lib.rs",
            "tests/solution_test.rs",
        ] {
            fs::copy(source.join(file), target.join(file)).unwrap();
        }
        Sandbox(dir)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// ---------------------------------------------------------------------------
// The catalog
// ---------------------------------------------------------------------------

#[test]
fn the_catalog_reads_every_challenge_and_track() {
    let catalog = Catalog::load(&repo_root()).expect("the challenges load");
    assert_eq!(catalog.classic().count(), 30);
    assert_eq!(catalog.challenges.len(), 46);
    assert_eq!(
        catalog.challenge("challenge-1").map(|c| c.title.as_str()),
        Some("Sum of Two Numbers")
    );
    assert_eq!(
        catalog.challenge("challenge-30").map(|c| c.number),
        Some(30)
    );
    let names: Vec<&str> = catalog
        .tracks
        .iter()
        .map(|track| track.name.as_str())
        .collect();
    assert_eq!(names, ["axum", "clap", "serde", "tokio"]);
    let tokio = catalog.track("tokio").expect("the tokio track");
    assert_eq!(
        tokio.challenges.first().map(String::as_str),
        Some("crates/tokio/challenge-1-spawning-tasks")
    );
    assert!(
        catalog
            .tracks
            .iter()
            .all(|track| track.challenges.len() == 4)
    );
    for challenge in &catalog.challenges {
        assert!(
            !challenge.starter_code.is_empty(),
            "{} has starter code",
            challenge.id
        );
        assert!(
            !challenge.readme_html.is_empty(),
            "{} has a README",
            challenge.id
        );
    }
}

#[test]
fn the_web_readme_leaves_out_the_scoreboard_link_and_the_instructions() {
    let readme = "[View the Scoreboard](SCOREBOARD.md)\n\n# Title\n\nText.\n\n## Instructions\n\n- Fork\n\n## Testing Your Solution Locally\n\ncargo test\n";
    assert_eq!(catalog::web_readme(readme), "# Title\n\nText.\n");
    let catalog = Catalog::load(&repo_root()).unwrap();
    let challenge = catalog.challenge("challenge-7").unwrap();
    assert!(!challenge.readme_markdown.contains("## Instructions"));
    assert!(!challenge.readme_markdown.contains("View the Scoreboard"));
}

#[test]
fn markdown_shows_raw_html_as_text() {
    let html = catalog::markdown_to_html(
        "Hello <script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n",
    );
    assert!(
        !html.contains("<script>") && !html.contains("<img"),
        "{html}"
    );
    assert!(html.contains("&lt;script&gt;"), "{html}");
}

#[test]
fn scoreboard_rows_are_parsed() {
    let rows = catalog::parse_scoreboard(
        "# Scoreboard for challenge-1\n| Username   | Passed Tests | Total Tests |\n|------------|--------------|-------------|\n| ada | 10 | 10 |\n| grace | 7 | 10 |\n",
    );
    assert_eq!(rows.len(), 2);
    assert!(rows[0].completed() && !rows[1].completed());
}

#[test]
fn test_output_is_read_into_a_report() {
    let output = "running 3 tests\ntest b_case ... ok\ntest a_case ... FAILED\ntest c_case ... ok\n\ntest result: FAILED. 2 passed; 1 failed\n";
    let report = runner::report_from(output);
    assert!(report.compiled);
    assert_eq!((report.passed, report.failed), (2, 1));
    let names: Vec<&str> = report.tests.iter().map(|test| test.name.as_str()).collect();
    assert_eq!(names, ["a_case", "b_case", "c_case"]);

    let report = runner::report_from("error[E0308]: mismatched types\n --> src/lib.rs:3:5\n");
    assert!(!report.compiled);
    assert!(report.output.contains("E0308"));
}

// ---------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------

#[tokio::test]
async fn the_pages_render() {
    let app = real_app();
    for (uri, expected) in [
        ("/", "Sum of Two Numbers"),
        ("/", "Tokio"),
        ("/challenge/challenge-1", "Sum of Two Numbers"),
        (
            "/challenge/crates/tokio/challenge-1-spawning-tasks",
            "Spawning Tasks",
        ),
        ("/tracks/serde", "Derive Basics"),
        ("/scoreboard", "Scoreboard"),
    ] {
        let reply = get(&app, uri).await;
        assert_eq!(reply.status, StatusCode::OK, "GET {uri}");
        assert!(
            reply.text.contains(expected),
            "GET {uri} should mention {expected}"
        );
    }
}

#[tokio::test]
async fn the_challenge_page_has_the_editor_and_the_starter_code() {
    let reply = get(&real_app(), "/challenge/challenge-1").await;
    assert!(reply.text.contains("id=\"code\""));
    assert!(
        reply.text.contains("todo!"),
        "the starter code is in the editor"
    );
    assert!(reply.text.contains("data-challenge=\"challenge-1\""));
    assert!(!reply.text.contains("## Instructions"));
    assert_eq!(
        reply.text.matches("<script").count(),
        1,
        "only app.js, no inline scripts"
    );
}

#[tokio::test]
async fn unknown_pages_are_404() {
    let app = real_app();
    for uri in [
        "/challenge/challenge-99",
        "/challenge/../Cargo.toml",
        "/tracks/rocket",
        "/nothing",
    ] {
        assert_eq!(
            get(&app, uri).await.status,
            StatusCode::NOT_FOUND,
            "GET {uri}"
        );
    }
}

#[tokio::test]
async fn static_files_have_content_types() {
    let app = real_app();
    let reply = get(&app, "/static/style.css").await;
    assert_eq!(
        reply.headers[header::CONTENT_TYPE],
        "text/css; charset=utf-8"
    );
    let reply = get(&app, "/static/app.js").await;
    assert_eq!(
        reply.headers[header::CONTENT_TYPE],
        "text/javascript; charset=utf-8"
    );
    assert_eq!(
        get(&app, "/static/secret.txt").await.status,
        StatusCode::NOT_FOUND
    );
}

// ---------------------------------------------------------------------------
// Protections
// ---------------------------------------------------------------------------

#[tokio::test]
async fn responses_carry_security_headers() {
    let reply = get(&real_app(), "/").await;
    let csp = reply.headers[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap();
    assert!(
        csp.contains("default-src 'self'") && csp.contains("frame-ancestors 'none'"),
        "{csp}"
    );
    assert_eq!(reply.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(reply.headers[header::X_FRAME_OPTIONS], "DENY");
}

#[tokio::test]
async fn requests_for_other_hosts_are_refused() {
    let app = real_app();
    for (host, allowed) in [
        ("localhost:8080", true),
        ("127.0.0.1:8080", true),
        ("[::1]:8080", true),
        ("practice.internal", true),
        ("attacker.example", false),
        ("localhost.attacker.example:8080", false),
    ] {
        let request = Request::get("/health")
            .header(header::HOST, host)
            .body(Body::empty())
            .unwrap();
        let status = send(&app, request).await.status;
        assert_eq!(
            status == StatusCode::OK,
            allowed,
            "Host: {host} gave {status}"
        );
    }
}

#[tokio::test]
async fn cross_site_requests_cannot_run_or_save_code() {
    let app = real_app();
    let body = json!({"challenge": "challenge-1", "code": "fn main() {}"});
    for headers in [
        vec![("origin", "https://attacker.example")],
        vec![("sec-fetch-site", "cross-site")],
        vec![("origin", "http://localhost:9999")],
    ] {
        let reply = post(&app, "/api/run", body.clone(), &headers).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{headers:?}");
    }
    let same = post(
        &app,
        "/api/run",
        body.clone(),
        &[
            ("origin", "http://localhost:8080"),
            ("sec-fetch-site", "same-origin"),
        ],
    )
    .await;
    assert_eq!(same.status, StatusCode::OK);
    let no_browser = post(&app, "/api/run", body, &[]).await;
    assert_eq!(
        no_browser.status,
        StatusCode::OK,
        "clients like curl send no Origin"
    );
}

// ---------------------------------------------------------------------------
// The API
// ---------------------------------------------------------------------------

#[tokio::test]
async fn run_sends_the_code_to_the_runner() {
    let app = real_app();
    let reply = post(
        &app,
        "/api/run",
        json!({"challenge": "challenge-2", "code": "1234"}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    let report = reply.json();
    assert_eq!(report["passed"], json!(1));
    assert_eq!(report["tests"][0]["name"], json!("challenge-2 ok"));
    assert_eq!(report["tests"][1]["name"], json!("4 bytes"));
}

#[tokio::test]
async fn run_checks_its_input() {
    let app = real_app();
    let reply = post(
        &app,
        "/api/run",
        json!({"challenge": "challenge-99", "code": ""}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = post(&app, "/api/run", json!({"challenge": "challenge-1"}), &[]).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    let big = "x".repeat(MAX_CODE_BYTES + 1);
    let reply = post(
        &app,
        "/api/run",
        json!({"challenge": "challenge-1", "code": big}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(reply.json()["error"].is_string());
}

#[tokio::test]
async fn saving_writes_the_solution_where_create_submission_would() {
    let sandbox = Sandbox::new();
    let app = app(state(&sandbox.0));
    let code = "pub fn sum(a: i32, b: i32) -> i32 { a + b }\n";
    let reply = post(
        &app,
        "/api/save",
        json!({"challenge": "challenge-1", "username": "ada-l", "code": code}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    assert_eq!(
        reply.json()["path"],
        json!("challenge-1/submissions/ada-l/solution.rs")
    );
    let folder = sandbox.0.join("challenge-1/submissions/ada-l");
    assert_eq!(
        fs::read_to_string(folder.join("solution.rs")).unwrap(),
        code
    );
    let manifest = fs::read_to_string(folder.join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("path = \"solution.rs\"")
            && manifest.contains("path = \"../../tests/solution_test.rs\""),
        "{manifest}"
    );
    assert!(manifest.trim_end().ends_with("[workspace]"));

    let reply = get(&app, "/api/submission?challenge=challenge-1&username=ada-l").await;
    assert_eq!(reply.json()["code"], json!(code));
    let reply = get(&app, "/api/submission?challenge=challenge-1&username=grace").await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn saving_refuses_paths_outside_the_submissions_folder() {
    let sandbox = Sandbox::new();
    let app = app(state(&sandbox.0));
    for username in [
        "../escape",
        "a/b",
        "-ada",
        "ada-",
        "a--b",
        "",
        &"x".repeat(40),
    ] {
        let body = json!({"challenge": "challenge-1", "username": username, "code": "x"});
        let reply = post(&app, "/api/save", body, &[]).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "username {username:?}"
        );
    }
    for challenge in ["../../etc", "challenge-1/../..", "/tmp"] {
        let body = json!({"challenge": challenge, "username": "ada", "code": "x"});
        assert_eq!(
            post(&app, "/api/save", body, &[]).await.status,
            StatusCode::NOT_FOUND,
            "challenge {challenge:?}"
        );
    }
    assert!(!sandbox.0.join("escape").exists());
}

// ---------------------------------------------------------------------------
// AI
// ---------------------------------------------------------------------------

#[tokio::test]
async fn ai_features_are_off_without_a_key() {
    let app = real_app();
    assert_eq!(
        get(&app, "/api/ai/status").await.json(),
        json!({"enabled": false})
    );
    let body = json!({"challenge": "challenge-1", "code": "fn x() {}"});
    for path in ["/api/ai/review", "/api/ai/hint", "/api/ai/questions"] {
        let reply = post(&app, path, body.clone(), &[]).await;
        assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE, "{path}");
        assert!(
            reply.json()["error"]
                .as_str()
                .unwrap()
                .contains("ANTHROPIC_API_KEY")
        );
    }
    let page = get(&app, "/challenge/challenge-1").await;
    assert!(page.text.contains("AI reviews and hints are off"));
}

fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[test]
fn the_ai_provider_comes_from_the_environment() {
    assert_eq!(AiConfig::from_env(&env(&[])), None);
    let claude =
        AiConfig::from_env(&env(&[("ANTHROPIC_API_KEY", "a"), ("GEMINI_API_KEY", "g")])).unwrap();
    assert_eq!(
        (claude.provider, claude.model.as_str()),
        (Provider::Claude, "claude-opus-5-5")
    );
    let go_style = AiConfig::from_env(&env(&[("CLAUDE_API_KEY", "c")])).unwrap();
    assert_eq!(
        (go_style.provider, go_style.api_key.as_str()),
        (Provider::Claude, "c")
    );
    let gemini = AiConfig::from_env(&env(&[
        ("AI_PROVIDER", "gemini"),
        ("ANTHROPIC_API_KEY", "a"),
        ("GEMINI_API_KEY", "g"),
    ]))
    .unwrap();
    assert_eq!(
        (
            gemini.provider,
            gemini.api_key.as_str(),
            gemini.model.as_str()
        ),
        (Provider::Gemini, "g", "gemini-2.5-flash")
    );
    let openai = AiConfig::from_env(&env(&[
        ("AI_PROVIDER", "openai"),
        ("AI_API_KEY", "k"),
        ("AI_MODEL", "custom"),
    ]))
    .unwrap();
    assert_eq!(
        (
            openai.provider,
            openai.api_key.as_str(),
            openai.model.as_str()
        ),
        (Provider::OpenAi, "k", "custom")
    );
    assert_eq!(
        AiConfig::from_env(&env(&[
            ("AI_PROVIDER", "openai"),
            ("ANTHROPIC_API_KEY", "a")
        ])),
        None
    );
}

#[test]
fn claude_requests_ask_for_json_matching_a_schema() {
    let schema = json!({"type": "object"});
    let request = ai::claude_request("claude-opus-5-5", "Review this", &schema);
    assert_eq!(request["model"], json!("claude-opus-5-5"));
    assert_eq!(
        request["output_config"]["format"],
        json!({"type": "json_schema", "schema": schema})
    );
    assert_eq!(request["messages"][0]["content"], json!("Review this"));
    assert!(request.get("temperature").is_none() && request.get("thinking").is_none());
}

#[test]
fn provider_answers_are_read() {
    let claude = json!({"stop_reason": "end_turn", "content": [{"type": "thinking", "thinking": "..."}, {"type": "text", "text": "{\"hint\": \"x\"}"}]});
    assert_eq!(
        ai::parse_claude_response(&claude).unwrap(),
        "{\"hint\": \"x\"}"
    );
    let refused = json!({"stop_reason": "refusal", "content": []});
    assert!(matches!(
        ai::parse_claude_response(&refused),
        Err(ai::AiError::Refused)
    ));

    let openai = json!({"choices": [{"message": {"content": "{\"a\": 1}"}}]});
    assert_eq!(ai::parse_openai_response(&openai).unwrap(), "{\"a\": 1}");
    let gemini =
        json!({"candidates": [{"content": {"parts": [{"text": "{\"a\": "}, {"text": "1}"}]}}]});
    assert_eq!(ai::parse_gemini_response(&gemini).unwrap(), "{\"a\": 1}");

    assert_eq!(
        ai::json_in("```json\n{\"a\": 1}\n```").unwrap(),
        json!({"a": 1})
    );
    assert_eq!(ai::json_in("  {\"a\": 2} ").unwrap(), json!({"a": 2}));
    assert!(ai::json_in("not json").is_err());
}

#[test]
fn hint_prompts_never_ask_for_the_whole_solution() {
    let catalog = Catalog::load(&repo_root()).unwrap();
    let challenge = catalog.challenge("challenge-1").unwrap();
    for level in 1..=3 {
        let prompt = ai::hint_prompt(challenge, "fn sum() {}", level);
        assert!(
            prompt.contains("Never write the full solution"),
            "level {level}"
        );
        assert!(prompt.contains("Sum of Two Numbers") && prompt.contains("fn sum() {}"));
    }
}

#[tokio::test]
async fn a_host_starting_with_a_dot_allows_its_subdomains() {
    let mut state = state(&repo_root());
    state.extra_hosts = vec![String::from(".app.github.dev")];
    let app = app(state);
    for (host, allowed) in [
        ("fuzzy-space-8080.app.github.dev", true),
        ("FUZZY-8080.APP.GITHUB.DEV", true),
        ("app.github.dev.attacker.example", false),
        ("evilapp.github.dev", false),
    ] {
        let request = Request::get("/health")
            .header(header::HOST, host)
            .body(Body::empty())
            .unwrap();
        let status = send(&app, request).await.status;
        assert_eq!(
            status == StatusCode::OK,
            allowed,
            "Host: {host} gave {status}"
        );
    }
}
