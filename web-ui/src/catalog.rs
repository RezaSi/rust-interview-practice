//! Reads the challenges and crate tracks from the repository.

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
    /// The folder's own name, like `challenge-1-spawning-tasks`.
    pub slug: String,
    /// The crate, for a crate-track challenge.
    pub track: Option<String>,
    pub number: u32,
    pub title: String,
    pub difficulty: String,
    pub tags: Vec<String>,
    pub short_description: Option<String>,
    /// A sentence or two for the challenge cards.
    pub excerpt: String,
    pub estimated_time: Option<String>,
    /// A Bootstrap Icons class for the learning path, like `bi-layers`.
    pub icon: Option<String>,
    /// The README without the scoreboard link and the command-line
    /// instructions, which don't apply in the web UI.
    pub readme_markdown: String,
    pub readme_html: String,
    pub hints: Vec<Hint>,
    pub learning_html: String,
    pub starter_code: String,
    pub test_code: String,
}

/// One `## Hint N: Title` section of a hints.md.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hint {
    pub title: String,
    /// The title rendered as inline Markdown, for titles like "`sum` Is One
    /// Operator".
    pub title_html: String,
    pub html: String,
}

/// A row of a SCOREBOARD.md.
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

    /// The share of tests passed, 0 to 100.
    pub fn percent(&self) -> u32 {
        (self.passed * 100).checked_div(self.total).unwrap_or(0)
    }
}

/// A crate track, from its track.toml, with its challenges in learning order.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Track {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub crate_version: String,
    pub repository: String,
    pub documentation: String,
    pub category: String,
    pub prerequisites: Vec<String>,
    pub tags: Vec<String>,
    pub estimated_time: String,
    pub real_world_usage: Vec<String>,
    /// GitHub stars of the crate's repository, roughly, to order the tracks.
    pub stars: u32,
    /// The challenges' ids, in learning order.
    pub challenges: Vec<String>,
}

pub struct Catalog {
    pub root: PathBuf,
    pub challenges: Vec<Challenge>,
    /// The tracks, most popular first.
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
    icon: Option<String>,
}

#[derive(Deserialize)]
struct TrackFile {
    display_name: String,
    description: String,
    #[serde(default)]
    crate_version: String,
    #[serde(default)]
    repository: String,
    #[serde(default)]
    documentation: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    prerequisites: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    estimated_time: String,
    #[serde(default)]
    real_world_usage: Vec<String>,
    #[serde(default)]
    stars: u32,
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
                let name = file_name(&track_dir).to_string();
                let mut in_track = Vec::new();
                for dir in subdirectories(&track_dir)? {
                    let slug = file_name(&dir);
                    if slug.starts_with("challenge-")
                        && dir.join("tests/solution_test.rs").is_file()
                    {
                        let id = format!("crates/{name}/{slug}");
                        in_track.push(load_challenge(&dir, id, Some(name.clone()))?);
                    }
                }
                in_track.sort_by_key(|challenge| challenge.number);
                let text = read_optional(&track_dir.join("track.toml"));
                let track = match toml::from_str::<TrackFile>(&text) {
                    Ok(file) => Track {
                        challenges: file
                            .learning_path
                            .iter()
                            .map(|slug| format!("crates/{name}/{slug}"))
                            .filter(|id| in_track.iter().any(|c| &c.id == id))
                            .collect(),
                        name,
                        display_name: file.display_name,
                        description: file.description,
                        crate_version: file.crate_version,
                        repository: file.repository,
                        documentation: file.documentation,
                        category: file.category,
                        prerequisites: file.prerequisites,
                        tags: file.tags,
                        estimated_time: file.estimated_time,
                        real_world_usage: file.real_world_usage,
                        stars: file.stars,
                    },
                    Err(_) => Track {
                        display_name: name.clone(),
                        challenges: in_track.iter().map(|c| c.id.clone()).collect(),
                        name,
                        ..Track::default()
                    },
                };
                tracks.push(track);
                challenges.extend(in_track);
            }
        }
        tracks.sort_by(|a, b| b.stars.cmp(&a.stars).then_with(|| a.name.cmp(&b.name)));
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

    /// The classic challenge with this number.
    pub fn classic_challenge(&self, number: u32) -> Option<&Challenge> {
        self.classic().find(|challenge| challenge.number == number)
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

    /// A crate-track challenge by its crate and folder name.
    pub fn track_challenge(&self, track: &str, slug: &str) -> Option<&Challenge> {
        self.challenge(&format!("crates/{track}/{slug}"))
            .filter(|challenge| challenge.track.as_deref() == Some(track))
    }

    /// The challenge's SCOREBOARD.md, read now so a `git pull` shows up
    /// without restarting the server.
    pub fn scoreboard(&self, challenge: &Challenge) -> Vec<ScoreRow> {
        parse_scoreboard(&read_optional(
            &self.root.join(&challenge.id).join("SCOREBOARD.md"),
        ))
    }

    /// Users and how many of the given challenges they completed, most
    /// first, then by name.
    pub fn leaderboard<'a>(
        &self,
        challenges: impl Iterator<Item = &'a Challenge>,
    ) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for challenge in challenges {
            for row in self
                .scoreboard(challenge)
                .into_iter()
                .filter(ScoreRow::completed)
            {
                *counts.entry(row.username).or_default() += 1;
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
    let slug = file_name(dir).to_string();
    let number = slug
        .trim_start_matches("challenge-")
        .split('-')
        .next()
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0);
    let readme_markdown = web_readme(&read_optional(&dir.join("README.md")));
    let excerpt = match &metadata.short_description {
        Some(text) => text.clone(),
        None => excerpt(&readme_markdown, 120),
    };
    Ok(Challenge {
        readme_html: markdown_to_html(&readme_markdown),
        excerpt,
        readme_markdown,
        hints: split_hints(&read_optional(&dir.join("hints.md"))),
        learning_html: markdown_to_html(&read_optional(&dir.join("learning.md"))),
        starter_code: read_optional(&dir.join("src/lib.rs")),
        test_code: read_optional(&dir.join("tests/solution_test.rs")),
        id,
        slug,
        track,
        number,
        title: metadata.title,
        difficulty: metadata.difficulty,
        tags: metadata.tags,
        short_description: metadata.short_description,
        estimated_time: metadata.estimated_time,
        icon: metadata.icon,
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

/// The first paragraph of the README as plain text, cut to about `limit`
/// characters at a word boundary.
pub fn excerpt(readme: &str, limit: usize) -> String {
    let mut paragraph = Vec::new();
    let mut in_fence = false;
    for line in readme.lines() {
        let line = line.trim();
        if line.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let skip = line.starts_with('#')
            || line.starts_with('|')
            || line.starts_with('!')
            || line.starts_with('<')
            || line.starts_with("---")
            || line.starts_with("- ")
            || line.starts_with("* ");
        if line.is_empty() || skip {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        paragraph.push(line);
    }
    let text = plain_text(&paragraph.join(" "));
    if text.chars().count() <= limit {
        return text;
    }
    let cut: String = text.chars().take(limit).collect();
    let cut = match cut.rfind(' ') {
        Some(space) if space > limit / 2 => &cut[..space],
        _ => cut.as_str(),
    };
    format!("{}...", cut.trim_end_matches([',', '.', ';', ':']))
}

/// Markdown inline syntax removed: links keep their text, and backticks and
/// emphasis markers go.
fn plain_text(markdown: &str) -> String {
    let mut out = String::new();
    let mut rest = markdown;
    while let Some(start) = rest.find('[') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find("](").and_then(|middle| {
            let close = after[middle + 2..].find(')')?;
            Some((middle, middle + 2 + close))
        }) {
            Some((middle, end)) => {
                out.push_str(&after[..middle]);
                rest = &after[end + 1..];
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.replace(['`', '*'], "").replace("__", "")
}

/// Splits a hints.md into its `## Hint N: Title` sections. Lines inside code
/// fences never start a section, so a `#[derive]` or a `## ` in a code
/// sample stays in its hint.
pub fn split_hints(markdown: &str) -> Vec<Hint> {
    let mut hints: Vec<(String, String)> = Vec::new();
    // Whether the lines being read belong to the last hint.
    let mut in_hint = false;
    let mut in_fence = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }
        if !in_fence {
            if let Some(title) = hint_title(line) {
                hints.push((title, String::new()));
                in_hint = true;
                continue;
            }
            if line.starts_with("# ") || line.starts_with("## ") {
                // A heading that isn't a hint ends the current one.
                in_hint = false;
                continue;
            }
        }
        if let (true, Some((_, body))) = (in_hint, hints.last_mut()) {
            body.push_str(line);
            body.push('\n');
        }
    }
    hints
        .into_iter()
        .map(|(title, body)| Hint {
            title_html: inline_markdown(&title),
            title,
            html: markdown_to_html(body.trim()),
        })
        .collect()
}

/// `Some("Title")` for a `## Hint 3: Title` line.
fn hint_title(line: &str) -> Option<String> {
    let rest = line.strip_prefix("## Hint ")?;
    let (number, title) = rest.split_once(':')?;
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(title.trim().to_string())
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

/// Renders a line of Markdown, like a heading's text, without the paragraph
/// around it.
pub fn inline_markdown(text: &str) -> String {
    let html = markdown_to_html(text);
    let trimmed = html.trim();
    match trimmed
        .strip_prefix("<p>")
        .and_then(|rest| rest.strip_suffix("</p>"))
    {
        Some(inner) => inner.to_string(),
        None => trimmed.to_string(),
    }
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
