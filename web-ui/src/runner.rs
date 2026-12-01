//! Runs a challenge's tests against submitted code.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;
use tokio::sync::Semaphore;

use crate::catalog::Challenge;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TestCase {
    pub name: String,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunReport {
    /// False when the code didn't compile, or the tests didn't run at all.
    pub compiled: bool,
    pub timed_out: bool,
    pub passed: usize,
    pub failed: usize,
    pub tests: Vec<TestCase>,
    /// The end of cargo's output, for compiler errors and failure messages.
    pub output: String,
}

/// Something that can run a challenge's tests. The web app uses
/// `LocalRunner`; tests swap in a fake.
pub trait Runner: Send + Sync {
    fn run<'a>(
        &'a self,
        challenge: &'a Challenge,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = RunReport> + Send + 'a>>;
}

/// Runs `scripts/run_challenge.sh`, the same script CI uses, so results here
/// match the scoreboard's.
pub struct LocalRunner {
    root: PathBuf,
    timeout: Duration,
    // Builds share one target directory and would wait for each other anyway.
    slots: Semaphore,
    next: AtomicU64,
}

impl LocalRunner {
    pub fn new(root: PathBuf, timeout: Duration) -> Self {
        LocalRunner {
            root,
            timeout,
            slots: Semaphore::new(1),
            next: AtomicU64::new(0),
        }
    }
}

/// How much of cargo's output to keep, from the end.
const OUTPUT_LIMIT: usize = 20_000;

impl Runner for LocalRunner {
    fn run<'a>(
        &'a self,
        challenge: &'a Challenge,
        code: &'a str,
    ) -> Pin<Box<dyn Future<Output = RunReport> + Send + 'a>> {
        Box::pin(async move {
            let _slot = self
                .slots
                .acquire()
                .await
                .expect("the semaphore is never closed");
            let number = self.next.fetch_add(1, Ordering::Relaxed);
            let dir = self
                .root
                .join("target/web-ui-runs")
                .join(format!("run-{}-{number}", std::process::id()));
            let report = self.run_in(&dir, challenge, code).await;
            let _ = tokio::fs::remove_dir_all(&dir).await;
            report
        })
    }
}

impl LocalRunner {
    async fn run_in(&self, dir: &std::path::Path, challenge: &Challenge, code: &str) -> RunReport {
        let file = dir.join("solution.rs");
        let written = async {
            tokio::fs::create_dir_all(dir).await?;
            tokio::fs::write(&file, code).await
        };
        if let Err(error) = written.await {
            return failure(format!(
                "couldn't write the solution to a temporary file: {error}"
            ));
        }
        let child = Command::new("bash")
            .arg(self.root.join("scripts/run_challenge.sh"))
            .arg(self.root.join(&challenge.id))
            .arg(&file)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn();
        let child = match child {
            Ok(child) => child,
            Err(error) => return failure(format!("couldn't start the test runner: {error}")),
        };
        match tokio::time::timeout(self.timeout, child.wait_with_output()).await {
            Ok(Ok(output)) => {
                let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
                text.push_str(&String::from_utf8_lossy(&output.stdout));
                report_from(&relative_paths(&text, &self.root))
            }
            Ok(Err(error)) => failure(format!("the test runner failed: {error}")),
            // Dropping the child on timeout kills it, thanks to kill_on_drop.
            Err(_) => RunReport {
                timed_out: true,
                ..failure(format!(
                    "the tests were still running after {} seconds and were stopped; look for a loop that never ends",
                    self.timeout.as_secs()
                ))
            },
        }
    }
}

/// cargo prints absolute paths; inside the repository they're shorter, and
/// say less about the machine, relative to its root.
pub fn relative_paths(output: &str, root: &std::path::Path) -> String {
    let prefix = format!("{}/", root.display());
    output.replace(&prefix, "")
}

fn failure(message: String) -> RunReport {
    RunReport {
        compiled: false,
        timed_out: false,
        passed: 0,
        failed: 0,
        tests: Vec::new(),
        output: message,
    }
}

/// Reads libtest's output: one `test <name> ... ok` or `... FAILED` line per
/// test, and a `test result:` line once the tests ran.
pub fn report_from(output: &str) -> RunReport {
    let mut tests = Vec::new();
    for line in output.lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        if let Some(name) = rest.strip_suffix(" ... ok") {
            tests.push(TestCase {
                name: name.to_string(),
                passed: true,
            });
        } else if let Some(name) = rest.strip_suffix(" ... FAILED") {
            tests.push(TestCase {
                name: name.to_string(),
                passed: false,
            });
        }
    }
    tests.sort_by(|a, b| a.name.cmp(&b.name));
    let passed = tests.iter().filter(|test| test.passed).count();
    let compiled = output.lines().any(|line| line.starts_with("test result:"));
    RunReport {
        compiled,
        timed_out: false,
        passed,
        failed: tests.len() - passed,
        tests,
        output: tail(output, OUTPUT_LIMIT),
    }
}

fn tail(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let mut start = text.len() - limit;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    format!("[...]\n{}", &text[start..])
}
