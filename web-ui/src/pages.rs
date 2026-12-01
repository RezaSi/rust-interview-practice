//! The HTML pages. They follow the Go version's web UI page for page:
//! the same layout, sections and controls, with Rust and its crates in
//! place of Go and its packages.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use minijinja::value::Serde;
use minijinja::{Value, context};
use serde_json::json;

use crate::catalog::{Challenge, Track};
use crate::progress;
use crate::web::{AppState, cookie_username, render};

pub fn not_found(message: &str) -> Response {
    let mut response = render("not_found.html", context! { message });
    *response.status_mut() = StatusCode::NOT_FOUND;
    response
}

/// `done` out of `total` as a whole percentage.
pub fn percent(done: usize, total: usize) -> usize {
    (done * 100).checked_div(total).unwrap_or(0)
}

/// GitHub-style star counts: 950, 11.1k, 1.2M.
pub fn format_stars(stars: u32) -> String {
    match stars {
        1_000_000.. => format!("{:.1}M", f64::from(stars) / 1_000_000.0),
        1_000.. => format!("{:.1}k", f64::from(stars) / 1_000.0),
        _ => stars.to_string(),
    }
}

/// The header color of a crate's card, by category.
fn category_gradient(category: &str) -> &'static str {
    match category {
        "web" => "bg-gradient-primary",
        "cli" => "bg-gradient-warning",
        "serialization" => "bg-gradient-success",
        "database" => "bg-gradient-secondary",
        _ => "bg-gradient-info",
    }
}

fn category_icon(category: &str) -> &'static str {
    match category {
        "web" => "bi-globe2",
        "cli" => "bi-terminal",
        "async" => "bi-lightning-charge",
        "serialization" => "bi-braces",
        "database" => "bi-database",
        _ => "bi-box-seam",
    }
}

/// The class that colors a challenge card by the user's score on it.
fn attempt_class(attempted: bool, score: Option<u32>) -> &'static str {
    match (attempted, score) {
        (false, _) => "",
        (true, Some(100)) => "attempted-challenge-full",
        (true, Some(40..)) => "attempted-challenge-partial",
        (true, _) => "attempted-challenge",
    }
}

/// The username a page shows progress for: the one the profile menu saved
/// in the `username` cookie or, on a first visit before there is a cookie,
/// the one git suggests, which is what the profile menu will pick too.
async fn page_username(state: &AppState, headers: &HeaderMap) -> Option<String> {
    match cookie_username(headers) {
        Some(name) => Some(name),
        None => progress::git_username(&state.catalog.root)
            .await
            .map(|(name, _source)| name),
    }
}

pub async fn home(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let catalog = &state.catalog;
    let username = page_username(&state, &headers).await;
    let attempts = username
        .as_deref()
        .map(|name| progress::attempts(catalog, name))
        .unwrap_or_default();
    let classic: Vec<Value> = catalog
        .classic()
        .map(|challenge| {
            let attempted = attempts.attempted_ids.contains_key(&challenge.number);
            context! {
                number => challenge.number,
                title => challenge.title.as_str(),
                difficulty => challenge.difficulty.as_str(),
                excerpt => challenge.excerpt.as_str(),
                attempted,
                card_class => attempt_class(attempted, attempts.scores.get(&challenge.number).copied()),
            }
        })
        .collect();
    let tracks: Vec<Value> = catalog
        .tracks
        .iter()
        .map(|track| {
            let challenges = catalog.track_challenges(track);
            let done = username.as_deref().map_or(0, |name| {
                progress::track_progress(catalog, track, name).len()
            });
            let steps: Vec<Value> = challenges
                .iter()
                .map(|challenge| {
                    context! {
                        title => challenge.title.as_str(),
                        difficulty => challenge.difficulty.as_str(),
                        icon => challenge.icon.as_deref().unwrap_or("bi-code-square"),
                    }
                })
                .collect();
            context! {
                track => Value::from(Serde(track)),
                steps,
                done,
                total => challenges.len(),
                percent => percent(done, challenges.len()),
                stars => format_stars(track.stars),
                gradient => category_gradient(&track.category),
                icon => category_icon(&track.category),
            }
        })
        .collect();
    let track_names: Vec<String> = catalog
        .tracks
        .iter()
        .map(|track| track.display_name.clone())
        .collect();
    render(
        "home.html",
        context! { classic, tracks, track_names, scripts => ["home"] },
    )
}

pub async fn challenge(
    State(state): State<AppState>,
    Path(number): Path<String>,
    headers: HeaderMap,
) -> Response {
    match number
        .parse()
        .ok()
        .and_then(|number| state.catalog.classic_challenge(number))
    {
        Some(challenge) => challenge_page(&state, challenge, None, &headers).await,
        None => not_found("There's no challenge with that number."),
    }
}

pub async fn track_challenge(
    State(state): State<AppState>,
    Path((name, slug)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let Some(track) = state.catalog.track(&name) else {
        return not_found("There's no crate track with that name.");
    };
    if slug == "scoreboard" {
        return render(
            "track_scoreboard.html",
            context! {
                track => Value::from(Serde(track)),
                total => track.challenges.len(),
                page_data => Value::from(Serde(json!({"crate": track.name}))),
                scripts => ["track-scoreboard"],
            },
        );
    }
    match state.catalog.track_challenge(&name, &slug) {
        Some(challenge) => challenge_page(&state, challenge, Some(track), &headers).await,
        None => not_found("There's no challenge with that name in this track."),
    }
}

/// A challenge's page, for a classic challenge or a crate-track one: the
/// description on the left, and the editor, tests, results, hints and
/// learning material in tabs on the right.
async fn challenge_page(
    state: &AppState,
    challenge: &Challenge,
    track: Option<&Track>,
    headers: &HeaderMap,
) -> Response {
    let existing = page_username(state, headers)
        .await
        .and_then(|name| progress::saved_solution(&state.catalog, challenge, &name));
    let storage = match track {
        None => format!("challenge_{}", challenge.number),
        Some(track) => format!("crate_challenge_{}_{}", track.name, challenge.slug),
    };
    let page_data = json!({
        "kind": if track.is_some() { "crate" } else { "classic" },
        "number": challenge.number,
        "crate": track.map(|track| &track.name),
        "crateName": track.map(|track| &track.display_name),
        "slug": challenge.slug,
        "path": challenge.id,
        "title": challenge.title,
        "difficulty": challenge.difficulty,
        "starterCode": challenge.starter_code,
        "testCode": challenge.test_code,
        "existingSolution": existing,
        "storageKey": storage,
    });
    render(
        "challenge.html",
        context! {
            challenge => Value::from(Serde(challenge)),
            track => Value::from(Serde(track)),
            has_attempted => existing.is_some(),
            page_data => Value::from(Serde(page_data)),
            scripts => ["challenge"],
        },
    )
}

pub async fn track(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Response {
    let catalog = &state.catalog;
    let Some(track) = catalog.track(&name) else {
        return not_found("There's no crate track with that name.");
    };
    let done = page_username(&state, &headers)
        .await
        .map(|name| progress::track_progress(catalog, track, &name))
        .unwrap_or_default();
    let in_track = catalog.track_challenges(track);
    let challenges: Vec<Value> = in_track
        .iter()
        .enumerate()
        .map(|(index, challenge)| {
            context! {
                challenge => Value::from(Serde(challenge)),
                step => index + 1,
                completed => done.contains_key(&challenge.slug),
                submissions => progress::submission_count(catalog, challenge),
            }
        })
        .collect();
    let leaders: Vec<Value> = progress::track_leaderboard(catalog, track)
        .into_iter()
        .take(5)
        .map(|leader| {
            context! {
                percent => percent(leader.completed, leader.total),
                username => leader.username,
                completed => leader.completed,
                total => leader.total,
            }
        })
        .collect();
    render(
        "track.html",
        context! {
            track => Value::from(Serde(track)),
            challenges,
            leaders,
            done => done.len(),
            total => in_track.len(),
            percent => percent(done.len(), in_track.len()),
            stars => format_stars(track.stars),
            icon => category_icon(&track.category),
        },
    )
}

pub async fn scoreboard() -> Response {
    render("scoreboard.html", context! { scripts => ["scoreboard"] })
}

pub async fn challenge_scoreboard(
    State(state): State<AppState>,
    Path(number): Path<String>,
) -> Response {
    let Some(challenge) = number
        .parse()
        .ok()
        .and_then(|number| state.catalog.classic_challenge(number))
    else {
        return not_found("There's no challenge with that number.");
    };
    let entries = progress::entries(&state.catalog, challenge).await;
    let completed = entries.iter().filter(|entry| entry.completed).count();
    render(
        "challenge_scoreboard.html",
        context! {
            challenge => Value::from(Serde(challenge)),
            participants => entries.len(),
            completed,
            rate => percent(completed, entries.len()),
            entries => Value::from(Serde(&entries)),
            scripts => ["challenge-scoreboard"],
        },
    )
}

pub async fn interview(State(state): State<AppState>) -> Response {
    let challenges: Vec<serde_json::Value> = state
        .catalog
        .classic()
        .map(|challenge| {
            json!({
                "id": challenge.number,
                "title": challenge.title,
                "difficulty": challenge.difficulty.to_lowercase(),
            })
        })
        .collect();
    render(
        "interview.html",
        context! {
            ai_enabled => state.ai.is_some(),
            page_data => Value::from(Serde(json!({
                "challenges": challenges,
                "aiEnabled": state.ai.is_some(),
            }))),
            scripts => ["interview"],
        },
    )
}
