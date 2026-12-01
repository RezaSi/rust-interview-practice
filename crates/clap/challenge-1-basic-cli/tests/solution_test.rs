use clap_challenge_1::{VERSION, run};

/// What one run printed, and how it ended.
struct Run {
    code: i32,
    out: String,
    err: String,
}

fn taskcli(args: &[&str]) -> Run {
    let mut argv = vec!["taskcli"];
    argv.extend_from_slice(args);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).expect("UTF-8 output"),
        err: String::from_utf8(err).expect("UTF-8 errors"),
    }
}

fn assert_help(run: &Run) {
    assert_eq!(run.code, 0, "help isn't an error: {}", run.err);
    assert!(
        run.err.is_empty(),
        "help goes to stdout, not stderr: {}",
        run.err
    );
    for expected in [
        "Task Manager CLI - Manage your tasks efficiently",
        "Usage: taskcli",
        "version",
        "Show version information",
        "about",
        "About this application",
        "add",
        "Add a task",
    ] {
        assert!(
            run.out.contains(expected),
            "the help should mention {expected:?}:\n{}",
            run.out
        );
    }
}

fn assert_usage_error(run: &Run, mentions: &str) {
    assert_eq!(run.code, 2, "usage errors exit with 2");
    assert!(
        run.out.is_empty(),
        "errors go to stderr, not stdout: {}",
        run.out
    );
    assert!(
        run.err.contains(mentions),
        "the error should mention {mentions:?}:\n{}",
        run.err
    );
}

#[test]
fn no_command_shows_the_help() {
    assert_help(&taskcli(&[]));
}

#[test]
fn help_flags_show_the_help() {
    assert_help(&taskcli(&["--help"]));
    assert_help(&taskcli(&["-h"]));
    assert_help(&taskcli(&["help"]));
}

#[test]
fn help_for_one_command() {
    let run = taskcli(&["help", "add"]);
    assert_eq!(run.code, 0);
    for expected in ["Add a task", "Usage: taskcli add", "<TITLE>", "--priority"] {
        assert!(
            run.out.contains(expected),
            "should mention {expected:?}:\n{}",
            run.out
        );
    }
    let run = taskcli(&["add", "--help"]);
    assert_eq!(run.code, 0);
    assert!(run.out.contains("Usage: taskcli add"), "{}", run.out);
}

#[test]
fn the_version_command() {
    let run = taskcli(&["version"]);
    assert_eq!((run.code, run.out.as_str()), (0, "taskcli version 1.0.0\n"));
    assert_eq!(VERSION, "1.0.0");
}

#[test]
fn the_version_flag() {
    for flag in ["--version", "-V"] {
        let run = taskcli(&[flag]);
        assert_eq!(
            (run.code, run.out.as_str()),
            (0, "taskcli 1.0.0\n"),
            "{flag}"
        );
    }
}

#[test]
fn the_about_command() {
    let run = taskcli(&["about"]);
    assert_eq!(run.code, 0);
    assert_eq!(
        run.out,
        "Task Manager CLI v1.0.0\n\
         A simple and efficient task management tool built with Rust and clap.\n\
         Perfect for managing your daily tasks from the command line.\n\
         \n\
         License: MIT\n"
    );
}

#[test]
fn adding_a_task() {
    let run = taskcli(&["add", "Buy milk"]);
    assert_eq!(
        (run.code, run.out.as_str()),
        (0, "Added task: Buy milk (priority: medium)\n")
    );
    let run = taskcli(&["add", "Ship the release", "--priority", "high"]);
    assert_eq!(run.out, "Added task: Ship the release (priority: high)\n");
    let run = taskcli(&["add", "-p", "low", "Water the plants"]);
    assert_eq!(run.out, "Added task: Water the plants (priority: low)\n");
    let run = taskcli(&["add", "--", "--not-a-flag"]);
    assert_eq!(
        run.out, "Added task: --not-a-flag (priority: medium)\n",
        "everything after -- is an argument"
    );
}

#[test]
fn a_bad_priority_is_a_usage_error() {
    let run = taskcli(&["add", "Buy milk", "--priority", "urgent"]);
    assert_usage_error(&run, "invalid value 'urgent'");
    for value in ["low", "medium", "high"] {
        assert!(
            run.err.contains(value),
            "the error should list {value}:\n{}",
            run.err
        );
    }
}

#[test]
fn a_missing_title_is_a_usage_error() {
    assert_usage_error(&taskcli(&["add"]), "<TITLE>");
}

#[test]
fn unknown_commands_and_arguments_are_usage_errors() {
    assert_usage_error(&taskcli(&["remove"]), "unrecognized subcommand 'remove'");
    assert_usage_error(
        &taskcli(&["version", "extra"]),
        "unexpected argument 'extra'",
    );
    assert_usage_error(&taskcli(&["--colour"]), "unexpected argument '--colour'");
}
