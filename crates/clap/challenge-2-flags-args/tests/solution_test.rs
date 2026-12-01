use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use clap_challenge_2::{MAX_CREATE_SIZE, run};
use serde_json::{Value, json};

/// A directory of its own for each test, removed when the test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("filecli-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a temporary directory");
        TempDir(path)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }

    fn write(&self, name: &str, contents: &str) -> String {
        let path = self.path(name);
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent).expect("a parent directory");
        }
        fs::write(&path, contents).expect("a test file");
        path
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.0.join(name)).ok()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn filecli(args: &[&str]) -> Run {
    let mut argv = vec!["filecli"];
    argv.extend_from_slice(args);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).expect("UTF-8 output"),
        err: String::from_utf8(err).expect("UTF-8 errors"),
    }
}

fn assert_ok(run: &Run) {
    assert_eq!(
        run.code, 0,
        "expected success, got {}: {}",
        run.code, run.err
    );
    assert!(
        run.err.is_empty(),
        "nothing should go to stderr: {}",
        run.err
    );
}

fn assert_fails(run: &Run, mentions: &str) {
    assert_eq!(
        run.code, 1,
        "a failed command exits with 1 (stderr: {})",
        run.err
    );
    assert!(
        run.err.contains(mentions),
        "stderr should mention {mentions:?}: {}",
        run.err
    );
}

fn assert_usage_error(run: &Run, mentions: &str) {
    assert_eq!(
        run.code, 2,
        "wrong usage exits with 2 (stderr: {})",
        run.err
    );
    assert!(
        run.err.contains(mentions),
        "stderr should mention {mentions:?}: {}",
        run.err
    );
}

/// A directory with two files, a subdirectory and a hidden file.
fn sample() -> TempDir {
    let dir = TempDir::new();
    dir.write("notes.txt", "hello");
    dir.write("b.log", "twelve bytes");
    dir.write("docs/readme.md", "# docs");
    dir.write(".secret", "shh");
    dir
}

// ---------------------------------------------------------------------------
// list
// ---------------------------------------------------------------------------

#[test]
fn lists_files_and_directories_sorted_by_name() {
    let dir = sample();
    let run = filecli(&["list", &dir.path("")]);
    assert_ok(&run);
    assert_eq!(run.out, "b.log\t12\ndocs/\t-\nnotes.txt\t5\n");
}

#[test]
fn list_shows_hidden_entries_only_with_all() {
    let dir = sample();
    for flag in ["--all", "-a"] {
        let run = filecli(&["list", &dir.path(""), flag]);
        assert_ok(&run);
        assert_eq!(
            run.out, ".secret\t3\nb.log\t12\ndocs/\t-\nnotes.txt\t5\n",
            "{flag}"
        );
    }
}

#[test]
fn lists_as_json() {
    let dir = sample();
    let run = filecli(&["list", "--format", "json", &dir.path("")]);
    assert_ok(&run);
    let listed: Value = serde_json::from_str(&run.out).expect("JSON output");
    assert_eq!(
        listed,
        json!([
            {"name": "b.log", "type": "file", "size": 12},
            {"name": "docs", "type": "dir"},
            {"name": "notes.txt", "type": "file", "size": 5},
        ])
    );
    assert_usage_error(
        &filecli(&["list", "--format", "xml", &dir.path("")]),
        "invalid value 'xml'",
    );
}

#[test]
fn listing_a_missing_directory_fails() {
    let dir = TempDir::new();
    let missing = dir.path("nope");
    let run = filecli(&["list", &missing]);
    assert_fails(&run, &missing);
    assert!(run.out.is_empty());
}

// ---------------------------------------------------------------------------
// copy
// ---------------------------------------------------------------------------

#[test]
fn copies_a_file_quietly() {
    let dir = sample();
    let run = filecli(&["copy", &dir.path("notes.txt"), &dir.path("copy.txt")]);
    assert_ok(&run);
    assert!(
        run.out.is_empty(),
        "without --verbose, a successful copy prints nothing: {}",
        run.out
    );
    assert_eq!(dir.read("copy.txt").as_deref(), Some("hello"));
}

#[test]
fn copy_replaces_a_file_only_with_overwrite() {
    let dir = sample();
    let run = filecli(&["copy", &dir.path("notes.txt"), &dir.path("b.log")]);
    assert_fails(&run, "already exists");
    assert_eq!(
        dir.read("b.log").as_deref(),
        Some("twelve bytes"),
        "the destination is untouched"
    );

    assert_ok(&filecli(&[
        "copy",
        "--overwrite",
        &dir.path("notes.txt"),
        &dir.path("b.log"),
    ]));
    assert_eq!(dir.read("b.log").as_deref(), Some("hello"));
}

#[test]
fn copying_a_missing_file_fails() {
    let dir = TempDir::new();
    let missing = dir.path("missing.txt");
    assert_fails(
        &filecli(&["copy", &missing, &dir.path("out.txt")]),
        &missing,
    );
    assert_eq!(dir.read("out.txt"), None);
    assert_usage_error(&filecli(&["copy", &missing]), "<DEST>");
}

// ---------------------------------------------------------------------------
// delete
// ---------------------------------------------------------------------------

#[test]
fn delete_needs_force() {
    let dir = sample();
    let run = filecli(&["delete", &dir.path("notes.txt")]);
    assert_usage_error(&run, "--force");
    assert!(
        dir.read("notes.txt").is_some(),
        "nothing is deleted without --force"
    );
    assert_usage_error(&filecli(&["delete", "--force"]), "<FILES>");
}

#[test]
fn deletes_several_files() {
    let dir = sample();
    let run = filecli(&["delete", "-f", &dir.path("notes.txt"), &dir.path("b.log")]);
    assert_ok(&run);
    assert_eq!((dir.read("notes.txt"), dir.read("b.log")), (None, None));
    assert!(dir.read(".secret").is_some());
}

#[test]
fn delete_keeps_going_after_a_failure() {
    let dir = sample();
    let missing = dir.path("missing.txt");
    let run = filecli(&[
        "delete",
        "--force",
        &dir.path("notes.txt"),
        &missing,
        &dir.path("b.log"),
    ]);
    assert_fails(&run, &missing);
    assert_eq!(
        (dir.read("notes.txt"), dir.read("b.log")),
        (None, None),
        "both real files are deleted"
    );
}

// ---------------------------------------------------------------------------
// create
// ---------------------------------------------------------------------------

#[test]
fn creates_a_file_of_the_given_size() {
    let dir = TempDir::new();
    assert_ok(&filecli(&["create", &dir.path("ten.txt"), "--size", "10"]));
    assert_eq!(dir.read("ten.txt").as_deref(), Some("xxxxxxxxxx"));
    assert_ok(&filecli(&[
        "create",
        &dir.path("dashes.txt"),
        "--size",
        "3",
        "--fill",
        "-",
    ]));
    assert_eq!(dir.read("dashes.txt").as_deref(), Some("---"));
    assert_ok(&filecli(&["create", &dir.path("empty.txt"), "--size", "0"]));
    assert_eq!(dir.read("empty.txt").as_deref(), Some(""));
    let max = MAX_CREATE_SIZE.to_string();
    assert_ok(&filecli(&["create", &dir.path("big.bin"), "--size", &max]));
    assert_eq!(
        fs::metadata(dir.path("big.bin")).map(|m| m.len()).ok(),
        Some(MAX_CREATE_SIZE)
    );
}

#[test]
fn create_checks_its_values() {
    let dir = TempDir::new();
    let path = dir.path("file.txt");
    let too_big = (MAX_CREATE_SIZE + 1).to_string();
    assert_usage_error(&filecli(&["create", &path, "--size", &too_big]), "--size");
    assert_usage_error(&filecli(&["create", &path, "--size", "-1"]), "-1");
    assert_usage_error(
        &filecli(&["create", &path, "--size", "lots"]),
        "invalid value 'lots'",
    );
    assert_usage_error(&filecli(&["create", &path]), "--size <BYTES>");
    assert_usage_error(
        &filecli(&["create", &path, "--size", "3", "--fill", "ab"]),
        "--fill",
    );
    assert_usage_error(
        &filecli(&["create", &path, "--size", "3", "--fill", "é"]),
        "--fill",
    );
    assert_eq!(
        dir.read("file.txt"),
        None,
        "no file is created by a rejected command"
    );
}

#[test]
fn create_never_replaces_a_file() {
    let dir = sample();
    let run = filecli(&["create", &dir.path("notes.txt"), "--size", "1"]);
    assert_fails(&run, "already exists");
    assert_eq!(dir.read("notes.txt").as_deref(), Some("hello"));
}

#[test]
fn create_help_shows_the_value_names_and_the_default() {
    let run = filecli(&["create", "--help"]);
    assert_eq!(run.code, 0);
    for expected in ["--size <BYTES>", "--fill <CHAR>", "[default: x]", "<PATH>"] {
        assert!(
            run.out.contains(expected),
            "the help should show {expected:?}:\n{}",
            run.out
        );
    }
}

// ---------------------------------------------------------------------------
// --verbose
// ---------------------------------------------------------------------------

#[test]
fn verbose_says_what_each_command_did() {
    let dir = sample();
    let (notes, copy, new) = (
        dir.path("notes.txt"),
        dir.path("copy.txt"),
        dir.path("new.txt"),
    );

    let run = filecli(&["--verbose", "copy", &notes, &copy]);
    assert_ok(&run);
    assert_eq!(run.out, format!("copied {notes} to {copy} (5 bytes)\n"));

    // A global flag works after the subcommand too.
    let run = filecli(&["create", &new, "--size", "4", "-v"]);
    assert_ok(&run);
    assert_eq!(run.out, format!("created {new} (4 bytes)\n"));

    let run = filecli(&["delete", "-v", "--force", &copy, &new]);
    assert_ok(&run);
    assert_eq!(run.out, format!("deleted {copy}\ndeleted {new}\n"));
}
