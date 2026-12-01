//! Reads the challenges and tracks from the repository.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, Options, Parser, html};
use serde::{Deserialize, Serialize};

/// One challenge, with everything the pages show about it.
#[derive(Debug, Clone, Serialize)]
pub struct Challenge {
    /// The challenge's folder relative to the repository root, like
    /// `challenge-7` or `crates/tokio/challenge-1-spawning-tasks`.
    pub id: String,
    /// The crate for a crate-track challenge.
    pub track: Option<String>,
    pub number: u32,
    pub title: String,
    pub difficulty: String,
    pub tags: Vec<String>,
    pub short_description: Option<String>,
    pub estimated_time: Option<String>,
    /// The README without the scoreboard link and the submission instructions,
    /// which don't apply in the web UI.
    pub readme_markdown: String,
    pub readme_html: String,
    pub hints_html: String,
    pub learning_html: String,
    pub starter_code: String,
    pub scoreboard: Vec<ScoreRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScoreRow {
    pub username: String,
    pub passed: u32,
    pub total: u32,
}

impl ScoreRow {
    pub fn completed(&self) -> bool {
        self.total > 0 && self.passed == self.total
    }
}

/// A crate track, with its challenges in learning order.
#[derive(Debug, Clone, Serialize)]
pub struct Track {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub challenges: Vec<String>,
}

pub struct Catalog {
    pub root: PathBuf,
    pub challenges: Vec<Challenge>,
    pub tracks: Vec<Track>,
}

#[derive(Deserialize)]
struct Manifest {
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    metadata: Metadata,
}

#[derive(Deserialize)]
struct Metadata {
    challenge: ChallengeMetadata,
}

#[derive(Deserialize)]
struct ChallengeMetadata {
    title: String,
    difficulty: String,
    #[serde(default)]
    tags: Vec<String>,
    short_description: Option<String>,
    estimated_time: Option<String>,
}

#[derive(Deserialize)]
struct TrackFile {
    display_name: String,
    description: String,
    learning_path: Vec<String>,
}

impl Catalog {
    /// Reads every challenge under `root`: `challenge-N/` and
    /// `crates/<crate>/challenge-N-<slug>/`, each with a test file.
    pub fn load(root: &Path) -> io::Result<Catalog> {
        let mut challenges = Vec::new();
        for dir in subdirectories(root)? {
            let name = file_name(&dir);
            if name.starts_with("challenge-") && dir.join("tests/solution_test.rs").is_file() {
                challenges.push(load_challenge(&dir, name.to_string(), None)?);
            }
        }
        challenges.sort_by_key(|challenge| challenge.number);

        let mut tracks = Vec::new();
        let crates = root.join("crates");
        if crates.is_dir() {
            for track_dir in subdirectories(&crates)? {
                let track = file_name(&track_dir).to_string();
                let mut in_track = Vec::new();
                for dir in subdirectories(&track_dir)? {
                    let name = file_name(&dir);
                    if name.starts_with("challenge-")
                        && dir.join("tests/solution_test.rs").is_file()
                    {
                        let id = format!("crates/{track}/{name}");
                        in_track.push(load_challenge(&dir, id, Some(track.clone()))?);
                    }
                }
                in_track.sort_by_key(|challenge| challenge.number);
                let file = read_optional(&track_dir.join("track.toml"));
                let info: Option<TrackFile> = toml::from_str(&file).ok();
                let order =
                    |challenges: &[Challenge]| challenges.iter().map(|c| c.id.clone()).collect();
                tracks.push(match info {
                    Some(info) => Track {
                        name: track.clone(),
                        display_name: info.display_name,
                        description: info.description,
                        challenges: info
                            .learning_path
                            .iter()
                            .map(|slug| format!("crates/{track}/{slug}"))
                            .filter(|id| in_track.iter().any(|c| &c.id == id))
                            .collect(),
                    },
                    None => Track {
                        name: track.clone(),
                        display_name: track.clone(),
                        description: String::new(),
                        challenges: order(&in_track),
                    },
                });
                challenges.extend(in_track);
            }
        }
        Ok(Catalog {
            root: root.to_path_buf(),
            challenges,
            tracks,
        })
    }

    pub fn challenge(&self, id: &str) -> Option<&Challenge> {
        self.challenges.iter().find(|challenge| challenge.id == id)
    }

    pub fn classic(&self) -> impl Iterator<Item = &Challenge> {
        self.challenges
            .iter()
            .filter(|challenge| challenge.track.is_none())
    }

    pub fn track(&self, name: &str) -> Option<&Track> {
        self.tracks.iter().find(|track| track.name == name)
    }

    pub fn track_challenges(&self, track: &Track) -> Vec<&Challenge> {
        track
            .challenges
            .iter()
            .filter_map(|id| self.challenge(id))
            .collect()
    }

    /// Users and how many of the given challenges they completed, most
    /// first, then by name.
    pub fn leaderboard<'a>(
        &self,
        challenges: impl Iterator<Item = &'a Challenge>,
    ) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for challenge in challenges {
            for row in challenge.scoreboard.iter().filter(|row| row.completed()) {
                *counts.entry(row.username.clone()).or_default() += 1;
            }
        }
        let mut board: Vec<(String, usize)> = counts.into_iter().collect();
        board.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
        });
        board
    }
}

fn subdirectories(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    Ok(dirs)
}

fn file_name(path: &Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
}

fn read_optional(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn load_challenge(dir: &Path, id: String, track: Option<String>) -> io::Result<Challenge> {
    let manifest_text = fs::read_to_string(dir.join("Cargo.toml"))?;
    let metadata = toml::from_str::<Manifest>(&manifest_text)
        .map(|manifest| manifest.package.metadata.challenge)
        .map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{id}/Cargo.toml: {error}"),
            )
        })?;
    let number = file_name(dir)
        .trim_start_matches("challenge-")
        .split('-')
        .next()
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0);
    let readme_markdown = web_readme(&read_optional(&dir.join("README.md")));
    Ok(Challenge {
        readme_html: markdown_to_html(&readme_markdown),
        readme_markdown,
        hints_html: markdown_to_html(&read_optional(&dir.join("hints.md"))),
        learning_html: markdown_to_html(&read_optional(&dir.join("learning.md"))),
        starter_code: read_optional(&dir.join("src/lib.rs")),
        scoreboard: parse_scoreboard(&read_optional(&dir.join("SCOREBOARD.md"))),
        id,
        track,
        number,
        title: metadata.title,
        difficulty: metadata.difficulty,
        tags: metadata.tags,
        short_description: metadata.short_description,
        estimated_time: metadata.estimated_time,
    })
}

/// Drops the scoreboard link at the top of a README and its last two
/// sections, "Instructions" and "Testing Your Solution Locally", which are
/// about the command line rather than the web UI.
pub fn web_readme(readme: &str) -> String {
    let without_link: Vec<&str> = readme
        .lines()
        .skip_while(|line| line.trim().is_empty() || line.starts_with("[View the Scoreboard]"))
        .collect();
    let end = without_link
        .iter()
        .position(|line| line.trim() == "## Instructions")
        .unwrap_or(without_link.len());
    without_link[..end].join("\n").trim_end().to_string() + "\n"
}

/// Renders Markdown to HTML. Raw HTML in the Markdown is shown as text, not
/// passed through, so a challenge file can't inject markup into the page.
pub fn markdown_to_html(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let events = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// The rows of a SCOREBOARD.md table: `| username | passed | total |`.
pub fn parse_scoreboard(text: &str) -> Vec<ScoreRow> {
    text.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            match cells.as_slice() {
                [username, passed, total] => Some(ScoreRow {
                    username: username.to_string(),
                    passed: passed.parse().ok()?,
                    total: total.parse().ok()?,
                }),
                _ => None,
            }
        })
        .collect()
}
