use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use web_ui::ai::{AiClient, AiConfig};
use web_ui::catalog::Catalog;
use web_ui::runner::LocalRunner;
use web_ui::{AppState, app};

#[tokio::main]
async fn main() {
    let env = environment();
    let root = env
        .get("REPO_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."));
    let root = root.canonicalize().unwrap_or(root);
    let catalog = match Catalog::load(&root) {
        Ok(catalog) => catalog,
        Err(error) => {
            eprintln!(
                "couldn't read the challenges in {}: {error}",
                root.display()
            );
            std::process::exit(1);
        }
    };
    println!(
        "Loaded {} challenges and {} crate tracks from {}",
        catalog.challenges.len(),
        catalog.tracks.len(),
        root.display()
    );

    // The runner calls cargo through scripts/run_challenge.sh; say so now
    // rather than on the first run.
    if std::process::Command::new("cargo")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!(
            "warning: cargo isn't on the PATH, so running tests won't work; install Rust with rustup (https://rustup.rs)"
        );
    }

    let ai = AiConfig::from_env(&env).map(|config| {
        println!(
            "AI features: on, with {:?} ({})",
            config.provider, config.model
        );
        Arc::new(AiClient::new(config))
    });
    if ai.is_none() {
        println!(
            "AI features: off (set ANTHROPIC_API_KEY, GEMINI_API_KEY or OPENAI_API_KEY to turn them on)"
        );
    }
    let timeout = env
        .get("RUN_TIMEOUT_SECS")
        .and_then(|value| value.parse().ok())
        .unwrap_or(300);
    // Listen on localhost only, unless told otherwise: the app runs code.
    let address: SocketAddr = env
        .get("BIND")
        .cloned()
        .or_else(|| env.get("PORT").map(|port| format!("127.0.0.1:{port}")))
        .unwrap_or_else(|| String::from("127.0.0.1:8080"))
        .parse()
        .unwrap_or_else(|error| {
            eprintln!("BIND or PORT isn't a valid address: {error}");
            std::process::exit(1);
        });
    let mut extra_hosts: Vec<String> = env
        .get("ALLOWED_HOSTS")
        .map(|hosts| {
            hosts
                .split(',')
                .map(|host| host.trim().to_string())
                .filter(|host| !host.is_empty())
                .collect()
        })
        .unwrap_or_default();
    // In a GitHub codespace, forwarded ports arrive as <name>-<port>.app.github.dev.
    if let Some(domain) = env.get("GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN") {
        extra_hosts.push(format!(".{domain}"));
    }

    let state = AppState {
        runner: Arc::new(LocalRunner::new(root.clone(), Duration::from_secs(timeout))),
        catalog: Arc::new(catalog),
        ai,
        extra_hosts,
    };
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("couldn't listen on {address}: {error}");
            std::process::exit(1);
        }
    };
    println!("Open http://localhost:{}", address.port());
    let shutdown = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    if let Err(error) = axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown)
        .await
    {
        eprintln!("server error: {error}");
        std::process::exit(1);
    }
}

/// The process environment, with values from a `.env` file in the current or
/// a parent directory filled in where the environment has none.
fn environment() -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    for candidate in [".env", "../.env"] {
        if let Ok(text) = std::fs::read_to_string(candidate) {
            for line in text.lines() {
                let line = line.trim();
                if line.starts_with('#') {
                    continue;
                }
                if let Some((key, value)) = line.split_once('=') {
                    let value = value.trim().trim_matches('"').trim_matches('\'');
                    env.entry(key.trim().to_string())
                        .or_insert_with(|| value.to_string());
                }
            }
            break;
        }
    }
    env
}
