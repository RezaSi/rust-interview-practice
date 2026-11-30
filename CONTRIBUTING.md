# Contributing to Rust Interview Practice

Thanks for helping out. You can contribute by submitting solutions, adding new challenges or crate tracks, or improving the docs and the web UI.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Submitting a Solution](#submitting-a-solution)
  - [Classic Challenges](#classic-challenges)
  - [Crate Tracks](#crate-tracks)
  - [What Happens After You Open the PR](#what-happens-after-you-open-the-pr)
- [Adding a New Challenge](#adding-a-new-challenge)
  - [Classic Challenge or Crate Track?](#classic-challenge-or-crate-track)
  - [Steps](#steps)
- [Style Guidelines](#style-guidelines)
- [Pull Request Process](#pull-request-process)
- [Reporting Issues](#reporting-issues)
- [Contact](#contact)

---

## Code of Conduct

This project is released with a [Contributor Code of Conduct](CODE_OF_CONDUCT.md). By participating, you agree to abide by its terms.

---

## Submitting a Solution

A submission is one file: `solution.rs` in a folder named after your GitHub username.

### Classic Challenges

1. **Fork** the repository and clone your fork:

   ```bash
   git clone https://github.com/yourusername/rust-interview-practice.git
   cd rust-interview-practice
   ```

2. **Create a branch:**

   ```bash
   git checkout -b challenge-7-solution
   ```

3. **Set up your submission:**

   ```bash
   ./create_submission.sh 7
   ```

   This copies the starter code to `challenge-7/submissions/yourusername/solution.rs` and drops a small `Cargo.toml` next to it, so `cargo test` and rust-analyzer work inside that folder. The `Cargo.toml` is gitignored.

4. **Implement your solution** in `solution.rs` and run the tests:

   ```bash
   cd challenge-7/submissions/yourusername
   cargo test
   ```

   Or from the challenge folder: `./run_tests.sh yourusername`.

5. **Commit and push** only your `solution.rs`:

   ```bash
   git add challenge-7/submissions/yourusername/solution.rs
   git commit -m "Add solution for Challenge 7 by yourusername"
   git push origin challenge-7-solution
   ```

### Crate Tracks

Same flow, with the challenge's path instead of a number:

```bash
./create_submission.sh crates/tokio/challenge-1-spawning-tasks
cd crates/tokio/challenge-1-spawning-tasks/submissions/yourusername
cargo test
```

The first build of a crate track compiles its dependencies (tokio, axum, ...) and takes a minute or two. Later runs reuse them.

```bash
git add crates/tokio/challenge-1-spawning-tasks/submissions/yourusername/solution.rs
git commit -m "Add solution for tokio challenge 1 by yourusername"
```

### What Happens After You Open the PR

- Open the pull request against `main` with a title that names the challenge.
- CI checks that the PR only touches `submissions/yourusername/` folders and runs the challenge tests against your `solution.rs`, with the same command you ran locally.
- PRs that pass are merged automatically, and the scoreboards, the README leaderboard and your profile badge update after the merge.
- A PR that changes anything outside your own submission folders needs a maintainer to look at it first.

---

## Adding a New Challenge

### Classic Challenge or Crate Track?

**Classic challenges** (`challenge-N/`) are about the language and about problem solving: algorithms, data structures, ownership, traits, error handling, concurrency with the standard library. They should work with std only, unless the problem really needs a crate (like `regex` in challenge 26).

**Crate tracks** (`crates/<crate>/challenge-N-<slug>/`) teach one library through a short series of practical challenges: an axum API, a tokio worker pool, a clap CLI. Each track has a `track.toml` with its metadata and learning path, and a `README.md`.

### Steps

1. **Open an issue first** with the idea: what the challenge teaches, roughly what the API looks like, and the difficulty. For a new crate track, list the challenges you have in mind.
2. **Follow the conventions** in [`.claude/skills/challenge-author/SKILL.md`](.claude/skills/challenge-author/SKILL.md). It covers the folder layout, `Cargo.toml` metadata, how to write starter code that compiles without warnings, what good tests look like, and the outline for `README.md`, `hints.md` and `learning.md`. (It's written as an agent skill, so if you use Claude Code or another coding agent, it will follow the same rules.)
3. **Write a reference solution** and keep it out of the repository. Learners should try before they can look.
4. **Check the challenge:**

   ```bash
   scripts/check_challenge.sh challenge-31 path/to/your/reference.rs
   ```

   It checks the files and metadata, formatting, clippy on the starter code and tests, that the starter code compiles but fails, and that your reference passes every test. It has to end with `all checks passed`. CI runs the same script (without a reference) on every challenge you change.
5. **Add it to the challenge list** in `README.md`.
6. **Commit and open a PR:**

   ```bash
   git add challenge-31/
   git commit -m "Add Challenge 31: Title"
   ```

---

## Style Guidelines

- **Formatting:** `cargo fmt`. CI checks it.
- **Lints:** `cargo clippy --all-targets -- -D warnings` must be clean for starter code, tests and the web UI.
- **Naming:** standard Rust conventions: `snake_case` for functions and variables, `CamelCase` for types, `SCREAMING_SNAKE_CASE` for constants.
- **Comments:** `///` doc comments on public items. Inside functions, comment the *why*, not the *what*.
- **Tests:** one behavior per `#[test]` function, with a name that says what it checks. Test names show up in the web UI and on the scoreboard.
- **Docs:** write plainly and specifically. No marketing language, no emoji in challenge files.

---

## Pull Request Process

1. **Run the checks locally** before pushing: the challenge tests for a solution, `scripts/check_challenge.sh` for a new or changed challenge, `cargo clippy -p web-ui --all-targets -- -D warnings` and `cargo test -p web-ui` for web UI changes.
2. **Describe what changed and why**, and link the related issue.
3. **One topic per pull request.** A new challenge, a fix and a web UI feature are three PRs.
4. **Expect review.** Be responsive to feedback; a maintainer will merge when it's ready.

---

## Reporting Issues

If something is broken or you have a suggestion, open an issue in the [Issues](https://github.com/RezaSi/rust-interview-practice/issues) tab. For a broken challenge, include the challenge number, your Rust version (`rustc --version`) and the test output.

---

## Contact

- **Email:** [rezashiri88@gmail.com](mailto:rezashiri88@gmail.com)
- **GitHub:** [RezaSi](https://github.com/RezaSi)

---

Thank you for contributing to Rust Interview Practice!
