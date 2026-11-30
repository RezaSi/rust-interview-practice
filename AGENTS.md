# AGENTS.md

Notes for AI coding agents (Claude Code, Codex, Cursor, Copilot, Gemini CLI and others) working in this repository.

This repo is for practicing Rust. Every `challenge-N/` and `crates/<crate>/challenge-N-<slug>/` folder is a small crate: starter code in `src/lib.rs`, tests in `tests/solution_test.rs`, and a `README.md`, `hints.md` and `learning.md` around them. People learn by writing the code themselves, so your job here is usually different from your job in other repositories.

## If you're helping someone solve a challenge

- Teach, don't solve. Don't write their solution unless they explicitly ask for the full answer. The `rust-tutor` skill describes how to help without taking the problem away from them.
- Their code lives in one file: `<challenge>/submissions/<their-github-username>/solution.rs`. Only edit it when they ask you to.
- Never edit a challenge's tests, starter code, README or hints to make something pass, and never touch other people's submissions.
- Run the tests and read compiler errors together. Rust's error messages are a big part of what they're here to learn (`rustc --explain E0382` gives the long version of any error code).
- When the tests pass, offer a review (`rust-code-review`) or a few interview questions about their solution (`rust-interviewer`).
- If they mention Go, the `learning.md` of every challenge has a "Coming from Go" section, and the `go-to-rust` skill maps Go concepts to Rust.

## If you're asked to practice yourself

The challenges work as practice for agents too: the tests give a clear verdict, and each `learning.md` shows what an experienced Rust developer would have done differently. When the user asks you to practice, or to work through some challenges or a crate track, follow the `rust-practice` skill:

- Work in a submissions folder the user agrees on, such as `submissions/agent-practice/`, never in someone else's.
- Solve against the tests before you read `hints.md`, `learning.md` or other submissions.
- Review your own code once it passes, compare it with `learning.md`, and keep notes on what you learned for the next session.
- Practice solutions stay local. Commit them or open a pull request only if the user asks, and then under their own GitHub username.

## Commands

```bash
./create_submission.sh 7                 # set up challenge-7/submissions/<user>/solution.rs
./create_submission.sh crates/tokio/challenge-1-spawning-tasks

cd challenge-7/submissions/<user> && cargo test     # test a submission (Cargo.toml there is local and gitignored)
challenge-7/run_tests.sh <user>                       # same thing from the challenge folder

scripts/check_challenge.sh challenge-7 [reference.rs] # validate a challenge definition (maintainers)

cd web-ui && cargo run                   # web UI on http://localhost:8080
```

The workspace has dozens of crates. Scope cargo commands with `-p <package>` or `--manifest-path`, and don't run workspace-wide `cargo fmt` unless you mean to.

## Layout

```
challenge-N/                  classic challenges (1-30), beginner to advanced
crates/<crate>/               crate tracks (tokio, axum, serde, clap), each with track.toml and README.md
  challenge-N-<slug>/
scripts/                      run_challenge.sh (how every solution is tested), check_challenge.sh, scoreboard and badge generators
web-ui/                       the local web app (axum + minijinja)
.claude/skills/               agent skills, see below
.github/workflows/            PR tests, scoreboards, badges, auto-merge
```

Each challenge's `Cargo.toml` carries its metadata in `[package.metadata.challenge]` (title, difficulty, tags).

## If you're changing the repository

- Adding or fixing a challenge: follow `.claude/skills/challenge-author/SKILL.md` and run `scripts/check_challenge.sh`; it has to end with "all checks passed".
- Solution pull requests may only add or change `submissions/<own-username>/solution.rs`. CI rejects anything else unless a maintainer approves it.
- Rust style: edition 2024, rustfmt defaults, `cargo clippy --all-targets -- -D warnings` clean.
- Docs style: plain and specific, written for a developer who's busy. No marketing language, no emoji in challenge files.

## Skills

The skills in `.claude/skills/` use the SKILL.md format. Claude Code loads them automatically in this repo; other agents can read them as plain Markdown.

| Skill | Use it to |
|-------|-----------|
| `rust-tutor` | guide someone through a challenge with questions and hints instead of answers |
| `rust-practice` | practice on the challenges yourself and keep notes on what you learned |
| `rust-code-review` | review Rust code the way a senior Rust developer would |
| `rust-interviewer` | run a mock technical interview around a challenge |
| `go-to-rust` | move Go knowledge, or actual Go code, to idiomatic Rust |
| `challenge-author` | add a challenge or fix one, following the repo's conventions |

`rust-code-review` and `go-to-rust` aren't tied to this repo. Copy them into `~/.claude/skills/` (or wherever your agent loads skills from) to use them in your own projects.
