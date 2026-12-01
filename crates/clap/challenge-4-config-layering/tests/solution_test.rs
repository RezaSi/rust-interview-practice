use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use clap_challenge_4::run;

/// A directory for config files, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("serverctl-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a temporary directory");
        Dir(path)
    }

    fn file(&self, name: &str, contents: &str) -> String {
        let path = self.0.join(name);
        fs::write(&path, contents).expect("a config file");
        path.to_string_lossy().into_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn serverctl(args: &[&str], env: &[(&str, &str)]) -> Run {
    let mut argv = vec!["serverctl"];
    argv.extend_from_slice(args);
    let env: HashMap<String, String> = env
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &env, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).expect("UTF-8 output"),
        err: String::from_utf8(err).expect("UTF-8 errors"),
    }
}

fn show(args: &[&str], env: &[(&str, &str)]) -> String {
    let mut argv = vec!["show"];
    argv.extend_from_slice(args);
    let run = serverctl(&argv, env);
    assert_eq!(run.code, 0, "show {args:?} failed: {}", run.err);
    run.out
}

fn assert_fails(run: &Run, mentions: &[&str]) {
    assert_eq!(run.code, 1, "expected a failure (stderr: {})", run.err);
    assert!(
        run.out.is_empty(),
        "nothing on stdout when it fails: {}",
        run.out
    );
    for text in mentions {
        assert!(
            run.err.contains(text),
            "stderr should mention {text:?}:\n{}",
            run.err
        );
    }
}

const DEFAULTS: &str = "\
host = 127.0.0.1 (default)
port = 8080 (default)
workers = 4 (default)
log_level = info (default)
tls = false (default)
";

// ---------------------------------------------------------------------------
// Layers
// ---------------------------------------------------------------------------

#[test]
fn defaults_when_nothing_is_set() {
    assert_eq!(show(&[], &[]), DEFAULTS);
    let run = serverctl(&["check"], &[]);
    assert_eq!(
        (run.code, run.out.as_str()),
        (0, "configuration is valid\n")
    );
}

#[test]
fn the_file_overrides_the_defaults() {
    let dir = Dir::new();
    let file = dir.file(
        "app.toml",
        "port = 9000\nlog_level = \"debug\"\ntls = true\n",
    );
    assert_eq!(
        show(&["--config", &file], &[]),
        format!(
            "host = 127.0.0.1 (default)\nport = 9000 (file {file})\nworkers = 4 (default)\n\
             log_level = debug (file {file})\ntls = true (file {file})\n"
        )
    );
}

#[test]
fn the_environment_overrides_the_file() {
    let dir = Dir::new();
    let file = dir.file("app.toml", "port = 9000\nhost = \"10.0.0.1\"\n");
    let env = [
        ("SERVERCTL_PORT", "9100"),
        ("SERVERCTL_WORKERS", "16"),
        ("UNRELATED", "x"),
    ];
    assert_eq!(
        show(&["--config", &file], &env),
        format!(
            "host = 10.0.0.1 (file {file})\nport = 9100 (env SERVERCTL_PORT)\nworkers = 16 (env SERVERCTL_WORKERS)\n\
             log_level = info (default)\ntls = false (default)\n"
        )
    );
}

#[test]
fn flags_override_everything() {
    let dir = Dir::new();
    let file = dir.file("app.toml", "port = 9000\nworkers = 8\n");
    let env = [("SERVERCTL_PORT", "9100"), ("SERVERCTL_LOG_LEVEL", "warn")];
    let expected = format!(
        "host = 0.0.0.0 (flag --host)\nport = 9200 (flag --port)\nworkers = 8 (file {file})\n\
         log_level = trace (flag --log-level)\ntls = false (default)\n"
    );
    let flags = [
        "--port",
        "9200",
        "--host",
        "0.0.0.0",
        "--log-level",
        "trace",
    ];
    let mut after = vec!["--config", file.as_str()];
    after.extend(flags);
    assert_eq!(show(&after, &env), expected, "flags after the command");

    let mut before: Vec<&str> = flags.to_vec();
    before.extend(["--config", file.as_str(), "show"]);
    let run = serverctl(&before, &env);
    assert_eq!(run.out, expected, "flags before the command: {}", run.err);
}

#[test]
fn the_config_file_can_be_named_in_the_environment() {
    let dir = Dir::new();
    let from_env = dir.file("env.toml", "workers = 2\n");
    let from_flag = dir.file("flag.toml", "workers = 3\n");
    let env = [("SERVERCTL_CONFIG", from_env.as_str())];
    assert!(show(&[], &env).contains(&format!("workers = 2 (file {from_env})")));
    assert!(
        show(&["--config", &from_flag], &env).contains(&format!("workers = 3 (file {from_flag})")),
        "--config wins over SERVERCTL_CONFIG"
    );
}

#[test]
fn tls_can_be_turned_on_and_off_from_every_layer() {
    let dir = Dir::new();
    let on = dir.file("on.toml", "tls = true\n");
    let tls_line = |args: &[&str], env: &[(&str, &str)]| {
        show(args, env)
            .lines()
            .nth(4)
            .unwrap_or_default()
            .to_string()
    };
    assert_eq!(
        tls_line(&["--config", &on, "--no-tls"], &[]),
        "tls = false (flag --no-tls)"
    );
    assert_eq!(
        tls_line(&["--tls"], &[("SERVERCTL_TLS", "false")]),
        "tls = true (flag --tls)"
    );
    assert_eq!(
        tls_line(&["--tls", "--no-tls"], &[]),
        "tls = false (flag --no-tls)",
        "the last flag wins"
    );
    assert_eq!(
        tls_line(&["--no-tls", "--tls"], &[]),
        "tls = true (flag --tls)",
        "the last flag wins"
    );
    for (value, expected) in [
        ("1", true),
        ("yes", true),
        ("TRUE", true),
        ("0", false),
        ("No", false),
    ] {
        assert_eq!(
            tls_line(&["--config", &on], &[("SERVERCTL_TLS", value)]),
            format!("tls = {expected} (env SERVERCTL_TLS)"),
            "SERVERCTL_TLS={value}"
        );
    }
}

#[test]
fn empty_environment_variables_count_as_unset() {
    let env = [
        ("SERVERCTL_PORT", ""),
        ("SERVERCTL_HOST", ""),
        ("SERVERCTL_CONFIG", ""),
    ];
    assert_eq!(show(&[], &env), DEFAULTS);
}

#[test]
fn show_as_toml_writes_a_config_file() {
    let dir = Dir::new();
    let env = [("SERVERCTL_HOST", "0.0.0.0"), ("SERVERCTL_TLS", "yes")];
    let toml = show(&["--format", "toml", "--port", "9443"], &env);
    assert_eq!(
        toml,
        "host = \"0.0.0.0\"\nport = 9443\nworkers = 4\nlog_level = \"info\"\ntls = true\n"
    );
    let saved = dir.file("saved.toml", &toml);
    let text = show(&["--config", &saved], &[]);
    assert!(
        text.starts_with(&format!(
            "host = 0.0.0.0 (file {saved})\nport = 9443 (file {saved})"
        )),
        "{text}"
    );
}

// ---------------------------------------------------------------------------
// Problems
// ---------------------------------------------------------------------------

#[test]
fn a_missing_config_file_is_an_error() {
    let dir = Dir::new();
    let missing = dir.0.join("nope.toml").to_string_lossy().into_owned();
    assert_fails(
        &serverctl(&["show", "--config", &missing], &[]),
        &[&missing],
    );
}

#[test]
fn unknown_keys_in_the_file_are_errors() {
    let dir = Dir::new();
    let file = dir.file("typo.toml", "prot = 9000\n");
    assert_fails(
        &serverctl(&["check", "--config", &file], &[]),
        &[&file, "prot"],
    );
}

#[test]
fn wrong_types_in_the_file_say_where() {
    let dir = Dir::new();
    let file = dir.file("types.toml", "host = \"a\"\nport = \"9000\"\n");
    assert_fails(
        &serverctl(&["check", "--config", &file], &[]),
        &[&file, "line 2"],
    );
    let file = dir.file("level.toml", "log_level = \"loud\"\n");
    assert_fails(&serverctl(&["check", "--config", &file], &[]), &["loud"]);
}

#[test]
fn bad_environment_values_name_the_variable() {
    let run = serverctl(
        &["check"],
        &[
            ("SERVERCTL_PORT", "eighty"),
            ("SERVERCTL_LOG_LEVEL", "loud"),
        ],
    );
    assert_fails(
        &run,
        &["SERVERCTL_PORT", "eighty", "SERVERCTL_LOG_LEVEL", "loud"],
    );
    assert_fails(
        &serverctl(&["check"], &[("SERVERCTL_TLS", "maybe")]),
        &["SERVERCTL_TLS"],
    );
}

#[test]
fn bad_flag_values_are_usage_errors() {
    for args in [
        vec!["check", "--port", "eighty"],
        vec!["check", "--port", "70000"],
        vec!["check", "--log-level", "loud"],
        vec!["show", "--format", "yaml"],
    ] {
        let run = serverctl(&args, &[]);
        assert_eq!(run.code, 2, "{args:?} is a usage error: {}", run.err);
    }
}

#[test]
fn ranges_are_checked_on_the_final_value() {
    let dir = Dir::new();
    let zero = dir.file("zero.toml", "workers = 0\n");
    let run = serverctl(&["check", "--config", &zero, "--workers", "4"], &[]);
    assert_eq!(
        run.code, 0,
        "a flag can fix a value from the file: {}",
        run.err
    );

    let run = serverctl(&["check", "--config", &zero], &[]);
    assert_fails(&run, &["workers", &format!("file {zero}")]);
    assert_fails(
        &serverctl(&["check", "--workers", "257"], &[]),
        &["workers", "flag --workers"],
    );
    assert_fails(
        &serverctl(&["show"], &[("SERVERCTL_PORT", "0")]),
        &["port", "env SERVERCTL_PORT"],
    );
}

#[test]
fn every_problem_is_reported_at_once() {
    let run = serverctl(
        &["check", "--workers", "0", "--port", "0", "--host", " "],
        &[],
    );
    assert_fails(&run, &["workers", "port", "host"]);
    assert_eq!(
        run.err.lines().count(),
        3,
        "one line per problem:\n{}",
        run.err
    );
}

#[test]
fn help_lists_the_layered_options() {
    let run = serverctl(&["--help"], &[]);
    assert_eq!(run.code, 0);
    for option in [
        "--config <FILE>",
        "--host",
        "--port",
        "--workers",
        "--log-level",
        "--tls",
        "--no-tls",
        "show",
        "check",
    ] {
        assert!(
            run.out.contains(option),
            "--help should mention {option}:\n{}",
            run.out
        );
    }
}
