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
use web_ui::progress;
use web_ui::runner::{self, RunReport, Runner, TestCase};
use web_ui::{AppState, CONTENT_SECURITY_POLICY, MAX_CODE_BYTES, app};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Answers every run with one passing and one failing test, or with two
/// passing tests when the code says `// all pass`.
struct FakeRunner;

impl Runner for FakeRunner {
    fn run<'a>(
        &'a self,
        challenge: &'a Challenge,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = RunReport> + Send + 'a>> {
        Box::pin(async move {
            let all_pass = code.contains("// all pass");
            RunReport {
                compiled: true,
                timed_out: false,
                passed: if all_pass { 2 } else { 1 },
                failed: if all_pass { 0 } else { 1 },
                tests: vec![
                    TestCase {
                        name: format!("{} ok", challenge.id),
                        passed: true,
                    },
                    TestCase {
                        name: format!("{} bytes", code.len()),
                        passed: all_pass,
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

    /// The JSON the page left for its script in `<script id="page-data">`.
    fn page_data(&self) -> Value {
        let start = self
            .text
            .find("<script type=\"application/json\" id=\"page-data\">")
            .expect("the page has page data");
        let rest = &self.text[start..];
        let json = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
        serde_json::from_str(json).expect("the page data is JSON")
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
    get_with(app, uri, &[]).await
}

async fn get_with(app: &Router, uri: &str, extra: &[(&str, &str)]) -> Reply {
    let mut request = Request::get(uri).header(header::HOST, "localhost:8080");
    for (name, value) in extra {
        request = request.header(*name, *value);
    }
    send(app, request.body(Body::empty()).unwrap()).await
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

/// A small copy of the repository, for tests that write files or need their
/// own scoreboards: challenges 1 and 2 and the first serde challenge.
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
        let sandbox = Sandbox(dir);
        for challenge in [
            "challenge-1",
            "challenge-2",
            "crates/serde/challenge-1-derive-basics",
        ] {
            sandbox.copy_challenge(challenge);
        }
        sandbox.write(
            "crates/serde/track.toml",
            &fs::read_to_string(repo_root().join("crates/serde/track.toml")).unwrap(),
        );
        sandbox
    }

    fn copy_challenge(&self, id: &str) {
        let source = repo_root().join(id);
        let target = self.0.join(id);
        fs::create_dir_all(target.join("src")).unwrap();
        fs::create_dir_all(target.join("tests")).unwrap();
        for file in [
            "Cargo.toml",
            "README.md",
            "hints.md",
            "learning.md",
            "src/lib.rs",
            "tests/solution_test.rs",
        ] {
            fs::copy(source.join(file), target.join(file)).unwrap();
        }
        fs::write(
            target.join("SCOREBOARD.md"),
            "| Username | Passed Tests | Total Tests |\n|---|---|---|\n",
        )
        .unwrap();
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn scoreboard(&self, challenge: &str, rows: &[(&str, u32, u32)]) {
        let mut text = String::from("| Username | Passed Tests | Total Tests |\n|---|---|---|\n");
        for (user, passed, total) in rows {
            text.push_str(&format!("| {user} | {passed} | {total} |\n"));
        }
        self.write(&format!("{challenge}/SCOREBOARD.md"), &text);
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
    let first = catalog.classic_challenge(1).expect("challenge 1");
    assert_eq!(first.title, "Sum of Two Numbers");
    assert_eq!(
        (first.id.as_str(), first.slug.as_str()),
        ("challenge-1", "challenge-1")
    );
    assert!(catalog.classic_challenge(31).is_none());

    // Most popular first, like the Go version's package list.
    let names: Vec<&str> = catalog
        .tracks
        .iter()
        .map(|track| track.name.as_str())
        .collect();
    assert_eq!(names, ["tokio", "axum", "clap", "serde"]);
    let tokio = catalog.track("tokio").expect("the tokio track");
    assert_eq!(tokio.category, "async");
    assert!(tokio.stars > 1000 && !tokio.real_world_usage.is_empty());
    assert_eq!(
        tokio.challenges.first().map(String::as_str),
        Some("crates/tokio/challenge-1-spawning-tasks")
    );
    let spawning = catalog
        .track_challenge("tokio", "challenge-1-spawning-tasks")
        .expect("the first tokio challenge");
    assert_eq!(spawning.track.as_deref(), Some("tokio"));
    assert!(
        catalog
            .track_challenge("serde", "challenge-1-spawning-tasks")
            .is_none()
    );

    for track in &catalog.tracks {
        assert_eq!(track.challenges.len(), 4, "{}", track.name);
    }
    for challenge in &catalog.challenges {
        let id = &challenge.id;
        assert!(!challenge.starter_code.is_empty(), "{id} has starter code");
        assert!(!challenge.test_code.is_empty(), "{id} has tests");
        assert!(!challenge.readme_html.is_empty(), "{id} has a README");
        assert!(!challenge.hints.is_empty(), "{id} has hints");
        assert!(!challenge.excerpt.is_empty(), "{id} has an excerpt");
        if challenge.track.is_some() {
            assert!(
                challenge
                    .icon
                    .as_deref()
                    .is_some_and(|icon| icon.starts_with("bi-")),
                "{id} has an icon"
            );
        }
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
    assert_eq!(
        catalog::inline_markdown("`sum` Is *One*"),
        "<code>sum</code> Is <em>One</em>"
    );
}

#[test]
fn hints_are_split_at_their_headings_but_not_inside_code() {
    let hints = catalog::split_hints(
        "# Hints for X\n\nIntro.\n\n## Hint 1: First `Idea`\n\nUse a map.\n\n```rust\n#[derive(Debug)]\n## Hint 9: not a heading\nstruct S;\n```\n\n## Hint 2: Second\n\nMore.\n\n## Further Reading\n\nNot a hint.\n",
    );
    let titles: Vec<&str> = hints.iter().map(|hint| hint.title.as_str()).collect();
    assert_eq!(titles, ["First `Idea`", "Second"]);
    assert_eq!(hints[0].title_html, "First <code>Idea</code>");
    assert!(hints[0].html.contains("#[derive(Debug)]") && hints[0].html.contains("## Hint 9"));
    assert!(hints[1].html.contains("More.") && !hints[1].html.contains("Not a hint"));
    assert!(catalog::split_hints("no hints here").is_empty());
}

#[test]
fn excerpts_are_the_first_paragraph_as_plain_text() {
    let readme = "# Challenge 6: Word Counter\n\n## Problem Statement\n\nWrite a function `count` that\ncounts [words](https://example.com).\n\nSecond paragraph.\n";
    assert_eq!(
        catalog::excerpt(readme, 120),
        "Write a function count that counts words."
    );
    let long = format!("# T\n\n{}\n", "word ".repeat(60));
    let cut = catalog::excerpt(&long, 40);
    assert!(cut.ends_with("...") && cut.len() <= 43, "{cut}");
    assert!(!cut.contains("wo..."), "cut at a word boundary: {cut}");
}

#[test]
fn scoreboard_rows_are_parsed() {
    let rows = catalog::parse_scoreboard(
        "# Scoreboard for challenge-1\n| Username   | Passed Tests | Total Tests |\n|------------|--------------|-------------|\n| ada | 10 | 10 |\n| grace | 7 | 10 |\n",
    );
    assert_eq!(rows.len(), 2);
    assert!(rows[0].completed() && !rows[1].completed());
    assert_eq!((rows[0].percent(), rows[1].percent()), (100, 70));
}

#[test]
fn test_output_is_read_into_a_report() {
    let output = "running 3 tests\ntest b_case ... ok\ntest a_case ... FAILED\ntest c_case ... ok\n\ntest result: FAILED. 2 passed; 1 failed\n";
    let report = runner::report_from(output);
    assert!(report.compiled);
    assert_eq!((report.passed, report.failed), (2, 1));
    let names: Vec<&str> = report.tests.iter().map(|test| test.name.as_str()).collect();
    assert_eq!(names, ["a_case", "b_case", "c_case"]);

    assert_eq!(
        runner::relative_paths(
            "Compiling challenge-1 (/home/ada/practice/target/practice/challenge-1)\n",
            Path::new("/home/ada/practice")
        ),
        "Compiling challenge-1 (target/practice/challenge-1)\n"
    );

    let report = runner::report_from("error[E0308]: mismatched types\n --> src/lib.rs:3:5\n");
    assert!(!report.compiled);
    assert!(report.output.contains("E0308"));
}

// ---------------------------------------------------------------------------
// Progress
// ---------------------------------------------------------------------------

#[test]
fn usernames_follow_githubs_rules() {
    for name in ["ada", "Ada-L", "a1", &"x".repeat(39)] {
        assert!(progress::valid_username(name), "{name}");
    }
    for name in [
        "",
        "-ada",
        "ada-",
        "a--b",
        "a/b",
        "../x",
        "a b",
        "ada.l",
        &"x".repeat(40),
    ] {
        assert!(!progress::valid_username(name), "{name:?}");
    }
}

#[test]
fn github_owners_come_from_remote_urls() {
    for (url, owner) in [
        (
            "git@github.com:ada/rust-interview-practice.git",
            Some("ada"),
        ),
        (
            "https://github.com/Grace-H/rust-interview-practice",
            Some("Grace-H"),
        ),
        ("ssh://git@github.com/ada/repo.git", Some("ada")),
        ("https://gitlab.com/ada/repo.git", None),
        ("https://github.com/../repo", None),
        ("https://token@github.com/ada/repo", None),
    ] {
        assert_eq!(progress::github_owner(url).as_deref(), owner, "{url}");
    }
}

#[test]
fn achievements_follow_the_go_versions_levels() {
    assert_eq!(progress::achievement(0), "🌱 Beginner");
    assert_eq!(progress::achievement(5), "🚀 Intermediate");
    assert_eq!(progress::achievement(10), "💪 Advanced");
    assert_eq!(progress::achievement(15), "⭐ Expert");
    assert_eq!(progress::achievement(30), "🔥 Master");
}

#[test]
fn attempts_and_leaderboards_come_from_submissions_and_scoreboards() {
    let sandbox = Sandbox::new();
    sandbox.write("challenge-1/submissions/ada/solution.rs", "// ada's\n");
    sandbox.write("challenge-2/submissions/ada/solution.rs", "// ada's\n");
    sandbox.scoreboard(
        "challenge-1",
        &[("ada", 9, 9), ("grace", 9, 9), ("linus", 4, 9)],
    );
    sandbox.scoreboard("challenge-2", &[("grace", 14, 14), ("ada", 7, 14)]);
    sandbox.scoreboard("crates/serde/challenge-1-derive-basics", &[("ada", 14, 14)]);
    let catalog = Catalog::load(&sandbox.0).unwrap();

    let attempts = progress::attempts(&catalog, "ada");
    assert_eq!(attempts.attempted_ids.len(), 2);
    assert_eq!(attempts.scores.get(&1), Some(&100));
    assert_eq!(attempts.scores.get(&2), Some(&50));
    assert!(
        progress::attempts(&catalog, "grace")
            .attempted_ids
            .is_empty(),
        "no local files"
    );
    assert!(
        progress::attempts(&catalog, "../ada")
            .attempted_ids
            .is_empty()
    );

    let board = progress::main_leaderboard(&catalog);
    let names: Vec<(&str, usize, usize)> = board
        .iter()
        .map(|leader| {
            (
                leader.username.as_str(),
                leader.completed_count,
                leader.rank,
            )
        })
        .collect();
    assert_eq!(names, [("grace", 2, 1), ("ada", 1, 2)]);
    assert_eq!(board[0].completed_challenges.len(), 2);
    assert!((board[0].completion_rate - 100.0).abs() < 1e-9);
    assert_eq!(progress::rank_of(&board, "ada"), 2);
    assert_eq!(
        progress::rank_of(&board, "linus"),
        0,
        "unranked without a completion"
    );

    let serde = catalog.track("serde").unwrap();
    let leaders = progress::track_leaderboard(&catalog, serde);
    assert_eq!(leaders.len(), 1);
    assert_eq!((leaders[0].completed, leaders[0].total), (1, 1));
    assert_eq!(progress::track_progress(&catalog, serde, "ada").len(), 1);
    assert!(progress::track_progress(&catalog, serde, "grace").is_empty());

    let challenge = catalog.classic_challenge(1).unwrap();
    assert_eq!(progress::submission_count(&catalog, challenge), 1);
    assert_eq!(
        progress::saved_solution(&catalog, challenge, "ada").as_deref(),
        Some("// ada's\n")
    );
    assert_eq!(
        progress::saved_solution(&catalog, challenge, "../ada"),
        None
    );
}

#[test]
fn ranks_are_shared_by_ties() {
    let sandbox = Sandbox::new();
    sandbox.scoreboard(
        "challenge-1",
        &[("ada", 9, 9), ("grace", 9, 9), ("linus", 9, 9)],
    );
    sandbox.scoreboard("challenge-2", &[("ada", 14, 14)]);
    let board = progress::main_leaderboard(&Catalog::load(&sandbox.0).unwrap());
    assert_eq!(progress::rank_of(&board, "ada"), 1);
    assert_eq!(progress::rank_of(&board, "grace"), 2);
    assert_eq!(
        progress::rank_of(&board, "LINUS"),
        2,
        "names match case-insensitively"
    );
}

// ---------------------------------------------------------------------------
// Pages
// ---------------------------------------------------------------------------

#[tokio::test]
async fn the_pages_render() {
    let app = real_app();
    for (uri, expected) in [
        ("/", "Improve Your Rust Skills"),
        ("/", "Crate Mastery"),
        ("/challenge/1", "Sum of Two Numbers"),
        ("/crates/tokio", "Learning Path"),
        ("/crates/tokio/challenge-1-spawning-tasks", "Spawning Tasks"),
        ("/crates/serde/scoreboard", "Serde Leaderboard"),
        ("/scoreboard", "Main Leaderboard"),
        ("/scoreboard/1", "Challenge 1 Scoreboard"),
        ("/interview", "Interview Simulator"),
    ] {
        let reply = get(&app, uri).await;
        assert_eq!(reply.status, StatusCode::OK, "GET {uri}");
        assert!(
            reply.text.contains(expected),
            "GET {uri} should mention {expected}"
        );
        assert!(!reply.text.contains("template error"), "GET {uri}");
    }
}

#[tokio::test]
async fn pages_run_no_inline_scripts() {
    let app = real_app();
    for uri in [
        "/",
        "/challenge/1",
        "/crates/serde",
        "/crates/serde/challenge-1-derive-basics",
        "/crates/serde/scoreboard",
        "/scoreboard",
        "/scoreboard/1",
        "/interview",
        "/nothing",
    ] {
        let text = get(&app, uri).await.text;
        for tag in text.split("<script").skip(1) {
            let tag = &tag[..tag.find('>').unwrap()];
            assert!(
                tag.contains(" src=") || tag.contains("type=\"application/json\""),
                "GET {uri} has an inline script: <script{tag}>"
            );
            if tag.contains("https://") {
                assert!(
                    tag.contains("integrity=\"sha"),
                    "GET {uri}: <script{tag}> has no SRI hash"
                );
            }
        }
    }
}

#[tokio::test]
async fn the_home_page_lists_challenges_and_tracks_in_order() {
    let text = get(&real_app(), "/").await.text;
    assert_eq!(text.matches("class=\"col challenge-item\"").count(), 30);
    assert_eq!(text.matches("package-card border-0").count(), 4);
    let positions: Vec<usize> = [
        "/crates/tokio\"",
        "/crates/axum\"",
        "/crates/clap\"",
        "/crates/serde\"",
    ]
    .iter()
    .map(|link| text.find(link).expect(link))
    .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "tracks by popularity"
    );
    assert!(text.contains("href=\"/challenge/30\"") && text.contains("href=\"/scoreboard/30\""));
}

#[tokio::test]
async fn the_challenge_page_has_the_editor_hints_and_its_data() {
    // Without the cookie the page would ask git who's running it.
    let cookie = [("cookie", "username=nobody-saved-this")];
    let reply = get_with(&real_app(), "/challenge/1", &cookie).await;
    assert!(reply.text.contains("id=\"editor\"") && reply.text.contains("id=\"test-editor\""));
    assert!(!reply.text.contains("## Instructions"));
    assert_eq!(
        reply
            .text
            .matches("class=\"alert alert-info hint-item mb-3 d-none\"")
            .count(),
        4
    );
    assert!(
        reply.text.contains("id=\"scoreboard-tab\""),
        "classic challenges have a scoreboard tab"
    );
    let data = reply.page_data();
    assert_eq!(data["kind"], json!("classic"));
    assert_eq!(data["number"], json!(1));
    assert!(data["starterCode"].as_str().unwrap().contains("todo!"));
    assert!(data["testCode"].as_str().unwrap().contains("#[test]"));
    assert_eq!(data["existingSolution"], Value::Null);

    let reply = get(&real_app(), "/crates/serde/challenge-1-derive-basics").await;
    assert!(!reply.text.contains("id=\"scoreboard-tab\""));
    let data = reply.page_data();
    assert_eq!(
        (
            data["kind"].as_str(),
            data["crate"].as_str(),
            data["slug"].as_str()
        ),
        (
            Some("crate"),
            Some("serde"),
            Some("challenge-1-derive-basics")
        )
    );
}

#[tokio::test]
async fn a_saved_solution_is_loaded_for_the_user_in_the_cookie() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "challenge-1/submissions/ada/solution.rs",
        "pub fn sum() {} </script>\n",
    );
    let app = app(state(&sandbox.0));
    let reply = get_with(
        &app,
        "/challenge/1",
        &[("cookie", "theme=dark; username=ada")],
    )
    .await;
    assert!(reply.text.contains("previously attempted"));
    assert_eq!(
        reply.page_data()["existingSolution"],
        json!("pub fn sum() {} </script>\n"),
        "the code survives being embedded in the page"
    );
    for cookie in ["username=../ada", "username=grace", "user=ada"] {
        let reply = get_with(&app, "/challenge/1", &[("cookie", cookie)]).await;
        assert!(!reply.text.contains("previously attempted"), "{cookie}");
        assert_eq!(
            reply.page_data()["existingSolution"],
            Value::Null,
            "{cookie}"
        );
    }
}

#[tokio::test]
async fn progress_shows_on_the_pages_for_the_user_in_the_cookie() {
    let sandbox = Sandbox::new();
    sandbox.write("challenge-1/submissions/ada/solution.rs", "// ada's\n");
    sandbox.scoreboard("challenge-1", &[("ada", 9, 9)]);
    sandbox.scoreboard("crates/serde/challenge-1-derive-basics", &[("ada", 14, 14)]);
    let app = app(state(&sandbox.0));
    let home = get_with(&app, "/", &[("cookie", "username=ada")])
        .await
        .text;
    assert!(home.contains("attempted-challenge-full"));
    assert!(
        home.contains("1/1 challenges"),
        "the serde track shows ada's progress"
    );
    let track = get_with(&app, "/crates/serde", &[("cookie", "username=ada")])
        .await
        .text;
    assert!(track.contains("Completed") && track.contains("Retry"));
    assert!(
        track.contains("<strong>ada</strong>"),
        "ada is a top contributor"
    );
}

#[tokio::test]
async fn unknown_pages_are_404() {
    let app = real_app();
    for uri in [
        "/challenge/99",
        "/challenge/abc",
        "/challenge/challenge-1",
        "/challenge/../Cargo.toml",
        "/crates/rocket",
        "/crates/tokio/challenge-9-nothing",
        "/crates/tokio/../serde",
        "/scoreboard/99",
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
    for (path, content_type) in [
        ("/static/css/style.css", "text/css; charset=utf-8"),
        ("/static/css/home.css", "text/css; charset=utf-8"),
        ("/static/js/main.js", "text/javascript; charset=utf-8"),
        ("/static/js/interview.js", "text/javascript; charset=utf-8"),
    ] {
        let reply = get(&app, path).await;
        assert_eq!(reply.status, StatusCode::OK, "{path}");
        assert_eq!(reply.headers[header::CONTENT_TYPE], content_type, "{path}");
    }
    for path in [
        "/static/secret.txt",
        "/static/../Cargo.toml",
        "/static/js/../../Cargo.toml",
    ] {
        assert_eq!(
            get(&app, path).await.status,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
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
    assert_eq!(csp, CONTENT_SECURITY_POLICY);
    let script_src = csp
        .split(';')
        .find(|directive| directive.trim().starts_with("script-src"))
        .unwrap();
    assert!(!script_src.contains("unsafe"), "{script_src}");
    assert!(csp.contains("frame-ancestors 'none'") && csp.contains("object-src 'none'"));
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

#[tokio::test]
async fn cross_site_requests_cannot_run_or_save_code() {
    let app = real_app();
    let body = json!({"challengeId": 1, "code": "fn main() {}"});
    for headers in [
        vec![("origin", "https://attacker.example")],
        vec![("sec-fetch-site", "cross-site")],
        vec![("origin", "http://localhost:9999")],
    ] {
        let reply = post(&app, "/api/run", body.clone(), &headers).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{headers:?}");
        let save = json!({"username": "ada", "challengeId": 1, "code": "x"});
        let reply = post(&app, "/api/save-to-filesystem", save, &headers).await;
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
        json!({"challengeId": 2, "code": "1234"}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    let result = reply.json();
    assert_eq!(result["passed"], json!(false));
    assert_eq!(
        (result["testsPassed"].clone(), result["testsTotal"].clone()),
        (json!(1), json!(2))
    );
    assert_eq!(result["tests"][0]["name"], json!("challenge-2 ok"));
    assert_eq!(result["tests"][1]["name"], json!("4 bytes"));
    assert!(result["executionMs"].is_u64() && result["compiled"] == json!(true));

    let reply = post(
        &app,
        "/api/run",
        json!({"challengeId": 2, "code": "// all pass"}),
        &[],
    )
    .await;
    assert_eq!(reply.json()["passed"], json!(true));
}

#[tokio::test]
async fn run_checks_its_input() {
    let app = real_app();
    let reply = post(
        &app,
        "/api/run",
        json!({"challengeId": 99, "code": ""}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    for body in [
        json!({"challengeId": 1}),
        json!({"challengeId": "1", "code": "x"}),
        json!({"challenge": "challenge-1", "code": "x"}),
    ] {
        let reply = post(&app, "/api/run", body.clone(), &[]).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert!(reply.json()["error"].is_string());
    }
    let big = "x".repeat(MAX_CODE_BYTES + 1);
    let reply = post(
        &app,
        "/api/run",
        json!({"challengeId": 1, "code": big}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn submitting_needs_a_valid_username() {
    let app = real_app();
    for username in ["", "../ada", "a b"] {
        let body = json!({"username": username, "challengeId": 1, "code": "x"});
        let reply = post(&app, "/api/submissions", body, &[]).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{username:?}");
    }
    let body = json!({"username": "ada", "challengeId": 1, "code": "// all pass"});
    let reply = post(&app, "/api/submissions", body, &[]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json()["passed"], json!(true));
}

#[tokio::test]
async fn saving_writes_the_solution_where_create_submission_would() {
    let sandbox = Sandbox::new();
    let app = app(state(&sandbox.0));
    let code = "pub fn sum(a: i32, b: i32) -> i32 { a + b }\n";
    let body = json!({"username": "ada-l", "challengeId": 1, "code": code});
    let reply = post(&app, "/api/save-to-filesystem", body, &[]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    let saved = reply.json();
    assert_eq!(saved["success"], json!(true));
    assert_eq!(
        saved["filePath"],
        json!("challenge-1/submissions/ada-l/solution.rs")
    );
    let commands: Vec<&str> = saved["gitCommands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|command| command.as_str().unwrap())
        .collect();
    assert_eq!(
        &commands[1..],
        [
            "git add challenge-1/submissions/ada-l/solution.rs",
            "git commit -m \"Add solution for Challenge 1 by ada-l\"",
            "git push origin main",
        ]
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

    // The page now finds the saved solution.
    let reply = post(
        &app,
        "/api/refresh-attempts",
        json!({"username": "ada-l"}),
        &[],
    )
    .await;
    assert_eq!(reply.json()["attemptedIds"], json!({"1": true}));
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
        let body = json!({"username": username, "challengeId": 1, "code": "x"});
        let reply = post(&app, "/api/save-to-filesystem", body, &[]).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "username {username:?}"
        );
    }
    let body = json!({"username": "ada", "challengeId": 99, "code": "x"});
    let reply = post(&app, "/api/save-to-filesystem", body, &[]).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    for (crate_name, slug) in [
        ("../..", "challenge-1"),
        ("serde", "../../challenge-1"),
        ("tokio", "challenge-1-derive-basics"),
    ] {
        let body =
            json!({"username": "ada", "crateName": crate_name, "challengeId": slug, "code": "x"});
        let reply = post(&app, "/api/crates-save-to-filesystem", body, &[]).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{crate_name} {slug}");
    }
    assert!(!sandbox.0.join("escape").exists());
}

#[tokio::test]
async fn crate_challenges_run_and_save() {
    let sandbox = Sandbox::new();
    let app = app(state(&sandbox.0));
    let base = "/api/crates/serde/challenge-1-derive-basics";
    let reply = post(
        &app,
        &format!("{base}/test"),
        json!({"code": "// all pass"}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json()["testsPassed"], json!(2));

    let reply = post(&app, &format!("{base}/submit"), json!({"code": "x"}), &[]).await;
    assert_eq!(
        reply.status,
        StatusCode::BAD_REQUEST,
        "submitting needs a username"
    );
    let reply = post(
        &app,
        &format!("{base}/submit"),
        json!({"code": "x", "username": "ada"}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);

    let reply = post(&app, &format!("{base}/deploy"), json!({"code": "x"}), &[]).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = post(
        &app,
        "/api/crates/serde/challenge-9-nothing/test",
        json!({"code": "x"}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);

    let body = json!({"username": "ada", "crateName": "serde", "challengeId": "challenge-1-derive-basics", "code": "// mine\n"});
    let reply = post(&app, "/api/crates-save-to-filesystem", body, &[]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    assert_eq!(
        reply.json()["filePath"],
        json!("crates/serde/challenge-1-derive-basics/submissions/ada/solution.rs")
    );
    let saved = sandbox
        .0
        .join("crates/serde/challenge-1-derive-basics/submissions/ada/solution.rs");
    assert_eq!(fs::read_to_string(saved).unwrap(), "// mine\n");
}

#[tokio::test]
async fn progress_and_leaderboards_are_served_as_json() {
    let sandbox = Sandbox::new();
    sandbox.write("challenge-2/submissions/ada/solution.rs", "// ada's\n");
    sandbox.scoreboard("challenge-1", &[("grace", 9, 9)]);
    sandbox.scoreboard("challenge-2", &[("ada", 7, 14), ("grace", 14, 14)]);
    sandbox.scoreboard("crates/serde/challenge-1-derive-basics", &[("ada", 14, 14)]);
    let app = app(state(&sandbox.0));

    let reply = post(
        &app,
        "/api/refresh-attempts",
        json!({"username": "ada"}),
        &[],
    )
    .await;
    assert_eq!(
        reply.json(),
        json!({"success": true, "username": "ada", "attemptedIds": {"2": true}, "scores": {"2": 50}})
    );
    let reply = post(
        &app,
        "/api/refresh-attempts",
        json!({"username": "../ada"}),
        &[],
    )
    .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);

    let board = get(&app, "/api/main-leaderboard").await.json();
    assert_eq!(board["totalChallenges"], json!(2));
    assert_eq!(board["leaderboard"][0]["username"], json!("grace"));
    assert_eq!(
        board["leaderboard"][0]["completedChallenges"],
        json!({"1": true, "2": true})
    );
    assert_eq!(board["leaderboard"][0]["achievement"], json!("🌱 Beginner"));
    assert_eq!(
        board["leaderboard"].as_array().unwrap().len(),
        1,
        "ada completed none"
    );

    assert_eq!(
        get(&app, "/api/main-scoreboard-rank?username=grace")
            .await
            .json()["rank"],
        json!(1)
    );
    assert_eq!(
        get(&app, "/api/main-scoreboard-rank?username=ada")
            .await
            .json()["rank"],
        json!(0)
    );
    assert_eq!(
        get(&app, "/api/main-scoreboard-rank?username=a%20b")
            .await
            .status,
        StatusCode::BAD_REQUEST
    );

    let crates = get(&app, "/api/crate-leaderboard?crate=serde").await.json();
    assert_eq!(crates["totalChallenges"], json!(1));
    assert_eq!(
        crates["leaderboard"],
        json!([{"username": "ada", "completed": 1, "total": 1, "challenges": [true]}])
    );
    assert_eq!(
        get(&app, "/api/crate-leaderboard?crate=rocket")
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    let entries = get(&app, "/api/scoreboard/2").await.json();
    let names: Vec<&str> = entries
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["username"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["grace", "ada"], "completed first");
    assert_eq!(entries[1]["completed"], json!(false));
    assert_eq!(
        entries[1]["submittedAt"],
        Value::Null,
        "the sandbox isn't a git checkout"
    );
}

#[tokio::test]
async fn challenges_are_served_for_the_interview_simulator() {
    let app = real_app();
    let list = get(&app, "/api/challenges").await.json();
    assert_eq!(list.as_array().unwrap().len(), 30);
    assert_eq!(
        list[0],
        json!({"id": 1, "title": "Sum of Two Numbers", "difficulty": "Beginner"})
    );
    let challenge = get(&app, "/api/challenges/6").await.json();
    assert_eq!(challenge["title"], json!("Word Frequency Counter"));
    assert!(
        challenge["descriptionHtml"]
            .as_str()
            .unwrap()
            .contains("<h2>")
    );
    assert!(challenge["template"].as_str().unwrap().contains("todo!"));
    assert_eq!(
        get(&app, "/api/challenges/99").await.status,
        StatusCode::NOT_FOUND
    );

    let page = get(&app, "/interview").await;
    let data = page.page_data();
    assert_eq!(data["challenges"].as_array().unwrap().len(), 30);
    assert_eq!(data["challenges"][0]["difficulty"], json!("beginner"));
}

#[tokio::test]
async fn the_git_username_answer_has_a_fixed_shape() {
    let reply = get(&real_app(), "/api/git-username").await;
    assert_eq!(reply.status, StatusCode::OK);
    let answer = reply.json();
    let username = answer["username"].as_str().unwrap();
    if answer["success"] == json!(true) {
        assert!(progress::valid_username(username), "{username}");
        assert!(matches!(
            answer["source"].as_str(),
            Some("remote-origin" | "git-config")
        ));
    } else {
        assert_eq!(
            (username, answer["source"].as_str()),
            ("", Some("not-found"))
        );
    }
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
    let body = json!({"challengeId": 1, "code": "fn x() {}"});
    for path in [
        "/api/ai/code-review",
        "/api/ai/code-hint",
        "/api/ai/interviewer-questions",
    ] {
        let reply = post(&app, path, body.clone(), &[]).await;
        assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE, "{path}");
        assert!(
            reply.json()["error"]
                .as_str()
                .unwrap()
                .contains("ANTHROPIC_API_KEY")
        );
    }
    let page = get(&app, "/interview").await;
    assert!(page.text.contains("AI is off.") && !page.text.contains("AI Ready!"));
    assert_eq!(page.page_data()["aiEnabled"], json!(false));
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
fn reviews_have_the_go_versions_shape() {
    let answer = json!({
        "overall_score": 72,
        "readability_score": 80,
        "interviewer_feedback": "Solid.",
        "issues": [{"type": "bug", "severity": "high", "line_number": 3, "description": "Overflows.", "solution": "Use checked_add."}],
        "suggestions": [{"category": "best_practice", "priority": "low", "description": "Name it.", "example": ""}],
        "follow_up_questions": ["Why i32?"],
        "complexity": {"time_complexity": "O(1)", "space_complexity": "O(1)", "can_optimize": false, "optimized_approach": ""},
        "test_coverage": "The edges."
    });
    let review: ai::Review = serde_json::from_value(answer.clone()).expect("the answer parses");
    assert_eq!(review.issues[0].kind, "bug");
    assert_eq!(
        serde_json::to_value(&review).unwrap(),
        answer,
        "and serializes back the same"
    );
}

#[test]
fn hint_prompts_never_ask_for_the_whole_solution() {
    let catalog = Catalog::load(&repo_root()).unwrap();
    let challenge = catalog.classic_challenge(1).unwrap();
    let mut prompts = Vec::new();
    for level in 1..=ai::HINT_LEVELS {
        let prompt = ai::hint_prompt(challenge, "fn sum() {}", level);
        assert!(
            prompt.contains("Never write the full solution"),
            "level {level}"
        );
        assert!(
            prompt.contains(&format!("level {level} of 4")),
            "level {level}"
        );
        assert!(prompt.contains("Sum of Two Numbers") && prompt.contains("fn sum() {}"));
        prompts.push(prompt);
    }
    prompts.dedup();
    assert_eq!(prompts.len(), 4, "each level asks for something different");
    let review = ai::review_prompt(challenge, "fn sum() {}", "2 challenges, 5 minutes elapsed");
    assert!(review.contains("mock interview: 2 challenges, 5 minutes elapsed"));
    assert!(!ai::review_prompt(challenge, "x", "").contains("mock interview"));
}
