//! Who solved what: a user's attempts, the leaderboards, and the GitHub
//! username of whoever is running the app.
//!
//! Everything here is read from the repository when it's asked for, so new
//! submissions and a `git pull` show up without a restart.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;

use crate::catalog::{Catalog, Challenge, Track};

/// GitHub's rules for usernames: letters, digits and single hyphens, not at
/// either end, at most 39 characters. Anything else is refused before it
/// gets near a file path.
pub fn valid_username(name: &str) -> bool {
    (1..=39).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

fn solution_path(catalog: &Catalog, challenge: &Challenge, username: &str) -> std::path::PathBuf {
    catalog
        .root
        .join(&challenge.id)
        .join("submissions")
        .join(username)
        .join("solution.rs")
}

/// Whether the user has a solution saved for the challenge.
pub fn has_submission(catalog: &Catalog, challenge: &Challenge, username: &str) -> bool {
    valid_username(username) && solution_path(catalog, challenge, username).is_file()
}

/// The user's saved solution for the challenge, if there is one.
pub fn saved_solution(catalog: &Catalog, challenge: &Challenge, username: &str) -> Option<String> {
    if !valid_username(username) {
        return None;
    }
    std::fs::read_to_string(solution_path(catalog, challenge, username)).ok()
}

/// How many people have a solution in the challenge's submissions folder.
pub fn submission_count(catalog: &Catalog, challenge: &Challenge) -> usize {
    std::fs::read_dir(catalog.root.join(&challenge.id).join("submissions"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().join("solution.rs").is_file())
                .count()
        })
        .unwrap_or(0)
}

/// The classic challenges a user has a solution for, and the share of tests
/// each passed on the scoreboard (0 until a pull request is merged).
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attempts {
    pub attempted_ids: BTreeMap<u32, bool>,
    pub scores: BTreeMap<u32, u32>,
}

pub fn attempts(catalog: &Catalog, username: &str) -> Attempts {
    let mut attempts = Attempts::default();
    for challenge in catalog.classic() {
        if !has_submission(catalog, challenge, username) {
            continue;
        }
        attempts.attempted_ids.insert(challenge.number, true);
        let score = catalog
            .scoreboard(challenge)
            .iter()
            .find(|row| row.username.eq_ignore_ascii_case(username))
            .map_or(0, |row| row.percent());
        attempts.scores.insert(challenge.number, score);
    }
    attempts
}

/// How far a user is through a crate track: the challenges they completed on
/// the scoreboard, or have a solution saved for.
pub fn track_progress(catalog: &Catalog, track: &Track, username: &str) -> BTreeMap<String, bool> {
    catalog
        .track_challenges(track)
        .into_iter()
        .filter(|challenge| {
            has_submission(catalog, challenge, username)
                || catalog
                    .scoreboard(challenge)
                    .iter()
                    .any(|row| row.completed() && row.username.eq_ignore_ascii_case(username))
        })
        .map(|challenge| (challenge.slug.clone(), true))
        .collect()
}

/// One person on the main leaderboard.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Leader {
    pub username: String,
    pub rank: usize,
    pub completed_count: usize,
    pub completion_rate: f64,
    pub achievement: &'static str,
    /// The classic challenges they completed, by number.
    pub completed_challenges: BTreeMap<u32, bool>,
}

/// The same levels as the Go version's leaderboard.
pub fn achievement(completed: usize) -> &'static str {
    match completed {
        20.. => "🔥 Master",
        15.. => "⭐ Expert",
        10.. => "💪 Advanced",
        5.. => "🚀 Intermediate",
        _ => "🌱 Beginner",
    }
}

/// Everyone who completed a classic challenge, most completed first.
pub fn main_leaderboard(catalog: &Catalog) -> Vec<Leader> {
    let total = catalog.classic().count();
    let mut completed: HashMap<String, BTreeMap<u32, bool>> = HashMap::new();
    for challenge in catalog.classic() {
        for row in catalog.scoreboard(challenge) {
            if row.completed() {
                completed
                    .entry(row.username)
                    .or_default()
                    .insert(challenge.number, true);
            }
        }
    }
    let mut board: Vec<Leader> = completed
        .into_iter()
        .map(|(username, challenges)| Leader {
            completed_count: challenges.len(),
            completion_rate: if total == 0 {
                0.0
            } else {
                challenges.len() as f64 * 100.0 / total as f64
            },
            achievement: achievement(challenges.len()),
            completed_challenges: challenges,
            username,
            rank: 0,
        })
        .collect();
    board.sort_by(|a, b| {
        b.completed_count
            .cmp(&a.completed_count)
            .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
    });
    for (index, leader) in board.iter_mut().enumerate() {
        leader.rank = index + 1;
    }
    board
}

/// The user's place on the main leaderboard: one more than the number of
/// people who completed more challenges, so ties share a place. 0 when they
/// haven't completed any.
pub fn rank_of(board: &[Leader], username: &str) -> usize {
    let Some(mine) = board
        .iter()
        .find(|leader| leader.username.eq_ignore_ascii_case(username))
    else {
        return 0;
    };
    1 + board
        .iter()
        .filter(|leader| leader.completed_count > mine.completed_count)
        .count()
}

/// One person on a crate track's leaderboard.
#[derive(Debug, Clone, Serialize)]
pub struct TrackLeader {
    pub username: String,
    pub completed: usize,
    pub total: usize,
    /// Which of the track's challenges they completed, in learning order.
    pub challenges: Vec<bool>,
}

pub fn track_leaderboard(catalog: &Catalog, track: &Track) -> Vec<TrackLeader> {
    let challenges = catalog.track_challenges(track);
    let mut done: HashMap<String, Vec<bool>> = HashMap::new();
    for (index, challenge) in challenges.iter().enumerate() {
        for row in catalog.scoreboard(challenge) {
            if row.completed() {
                done.entry(row.username)
                    .or_insert_with(|| vec![false; challenges.len()])[index] = true;
            }
        }
    }
    let mut board: Vec<TrackLeader> = done
        .into_iter()
        .map(|(username, flags)| TrackLeader {
            completed: flags.iter().filter(|done| **done).count(),
            total: challenges.len(),
            challenges: flags,
            username,
        })
        .collect();
    board.sort_by(|a, b| {
        b.completed
            .cmp(&a.completed)
            .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
    });
    board
}

/// One row of a challenge's own scoreboard.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub username: String,
    pub passed: u32,
    pub total: u32,
    pub completed: bool,
    /// When the submission was last committed, from `git log`, as an
    /// RFC 3339 date. `None` outside a git checkout.
    pub submitted_at: Option<String>,
}

/// The challenge's scoreboard, completed rows first, with commit dates.
pub async fn entries(catalog: &Catalog, challenge: &Challenge) -> Vec<Entry> {
    let dates = submission_dates(&catalog.root, &challenge.id).await;
    let mut entries: Vec<Entry> = catalog
        .scoreboard(challenge)
        .into_iter()
        .map(|row| Entry {
            completed: row.completed(),
            submitted_at: dates.get(&row.username.to_lowercase()).cloned(),
            username: row.username,
            passed: row.passed,
            total: row.total,
        })
        .collect();
    // Completed first; then the earliest submissions, as on a contest board.
    entries.sort_by(|a, b| {
        b.completed
            .cmp(&a.completed)
            .then_with(|| match (&a.submitted_at, &b.submitted_at) {
                (Some(x), Some(y)) => x.cmp(y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
            .then_with(|| a.username.to_lowercase().cmp(&b.username.to_lowercase()))
    });
    entries
}

/// Runs git in the repository, with a time limit. `None` when git isn't
/// installed, the folder isn't a checkout, or the command fails.
async fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(Duration::from_secs(10), output)
        .await
        .ok()?
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The last commit date of each user's submission, keyed by lowercased
/// username, from one `git log` over the challenge's submissions folder.
async fn submission_dates(root: &Path, challenge_id: &str) -> HashMap<String, String> {
    let folder = format!("{challenge_id}/submissions");
    let Some(log) = git(
        root,
        &["log", "--format=%x00%cI", "--name-only", "--", &folder],
    )
    .await
    else {
        return HashMap::new();
    };
    let mut dates = HashMap::new();
    let mut date = "";
    for line in log.lines() {
        if let Some(stamp) = line.strip_prefix('\0') {
            date = stamp;
        } else if let Some(rest) = line.strip_prefix(&format!("{folder}/")) {
            if let Some((user, _)) = rest.split_once('/') {
                // The log is newest first, so the first date seen is the latest.
                dates
                    .entry(user.to_lowercase())
                    .or_insert_with(|| date.to_string());
            }
        }
    }
    dates
}

/// The GitHub username of whoever runs the app, and where it came from:
/// the owner of the `origin` remote when it's on GitHub (a fork), else git's
/// `github.user` or `user.name` setting when that is a valid username.
pub async fn git_username(root: &Path) -> Option<(String, &'static str)> {
    if let Some(url) = git(root, &["remote", "get-url", "origin"]).await {
        if let Some(owner) = github_owner(url.trim()) {
            return Some((owner, "remote-origin"));
        }
    }
    for key in ["github.user", "user.name"] {
        if let Some(value) = git(root, &["config", "--get", key]).await {
            let value = value.trim();
            if valid_username(value) {
                return Some((value.to_string(), "git-config"));
            }
        }
    }
    None
}

/// The owner in a GitHub remote URL, SSH or HTTPS.
pub fn github_owner(url: &str) -> Option<String> {
    let path = url
        .strip_prefix("git@github.com:")
        .or_else(|| url.strip_prefix("ssh://git@github.com/"))
        .or_else(|| url.strip_prefix("https://github.com/"))
        .or_else(|| url.strip_prefix("http://github.com/"))?;
    let owner = path.split('/').next()?;
    valid_username(owner).then(|| owner.to_string())
}
