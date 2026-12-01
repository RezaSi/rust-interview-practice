---
name: challenge-author
description: Conventions and checklist for adding or changing a challenge in rust-interview-practice, both classic challenges and crate tracks. Use when creating a challenge, porting one from the Go repo, or fixing a challenge's tests, hints or learning material.
---

# Writing a challenge

Every challenge is a small library crate. Learners copy the starter code, fill in the bodies, and the tests in `tests/solution_test.rs` decide whether they're done. `challenge-1` is the reference for tone and layout; read it before writing a new one.

## Layout

Classic challenges live at the top level:

```
challenge-N/
├── Cargo.toml
├── README.md
├── SCOREBOARD.md
├── hints.md
├── learning.md
├── run_tests.sh
├── src/lib.rs                  starter code, what learners copy
└── tests/solution_test.rs      the tests
```

Crate tracks group challenges about one library:

```
crates/<crate>/
├── README.md                   what the track covers and in which order
├── track.toml                  track metadata (see below)
└── challenge-N-<slug>/         same files as a classic challenge
```

`run_tests.sh` is the same three lines everywhere, only the relative path to `scripts/` changes (`../scripts` for classic challenges, `../../../scripts` in a crate track). It must be executable.

`SCOREBOARD.md` starts with just the header; CI fills it in:

```
# Scoreboard for challenge-N
| Username   | Passed Tests | Total Tests |
|------------|--------------|-------------|
```

In a crate track the title names the crate too: `# Scoreboard for tokio challenge-1-spawning-tasks`.

The workspace picks up every `challenge-*` folder automatically. A challenge folder without a `Cargo.toml` breaks `cargo` for the whole workspace, so write `Cargo.toml` first.

## Cargo.toml

```toml
[package]
name = "challenge-7"
edition = "2024"
rust-version = "1.85"

[package.metadata.challenge]
title = "Bank Account with Error Handling"
difficulty = "Intermediate"
tags = ["structs", "error-handling", "result", "mutex"]

[lib]
name = "challenge_7"
path = "src/lib.rs"
doctest = false

[[test]]
name = "solution_test"
path = "tests/solution_test.rs"

[dependencies]
```

- No `version` or `publish`: a package without a version can't be published, which is what we want.
- Keep the `[lib]` and `[[test]]` paths exactly like this. `create_submission.sh` and `scripts/run_challenge.sh` rewrite them to point at a learner's `solution.rs`.
- The file must stand on its own. No `workspace = true` inheritance, because the runner copies it into a scratch crate outside the workspace.
- Prefer the standard library. Add a dependency only when the challenge is about that crate or std really has nothing (`regex`, `sha2`). Look up the current version with `cargo info <crate>` and write its major and minor version (`"1.13"`, or `"0.23"` for 0.x crates). The workspace `Cargo.lock` pins the exact versions that CI and `run_tests.sh` use; a new dependency gets added to it the first time you build. If the crate needs a newer Rust than 1.85, raise `rust-version` to match; the resolver otherwise picks an old release.
- If the starter code doesn't use a dependency yet (only solutions will), add `[lints.cargo] unused_dependencies = "allow"` with a one-line comment, or learners get a warning before they've written anything.
- Crate-track packages are named `<crate>-challenge-N` with lib name `<crate>_challenge_N`, and their metadata also has `order` (its place in the track), `estimated_time`, `icon` (a [Bootstrap Icons](https://icons.getbootstrap.com/) class the web UI shows in the learning path), `short_description` and `learning_objectives`:

```toml
[package.metadata.challenge]
title = "Spawning Tasks"
difficulty = "Beginner"
order = 1
estimated_time = "45-60 min"
icon = "bi-play-circle"
short_description = "Run work at the same time with tokio::spawn, race tasks, and contain blocking code and panics"
tags = ["tokio", "async", "spawn", "joinset", "spawn-blocking"]
learning_objectives = [
    "Run work at the same time with tokio::spawn",
    "Race tasks with JoinSet and cancel the losers",
]
```

## track.toml

```toml
name = "tokio"
display_name = "Tokio"
description = "The async runtime most Rust network services run on."
crate_version = "1"
repository = "https://github.com/tokio-rs/tokio"
documentation = "https://docs.rs/tokio"
category = "async"            # async | web | serialization | cli | database | other
stars = 33848                 # roughly the repository's GitHub stars; the web UI orders tracks by it
prerequisites = ["ownership", "traits", "closures"]
learning_path = ["challenge-1-spawning-tasks", "challenge-2-channels"]
tags = ["async", "concurrency", "networking"]
estimated_time = "4-6 hours"
real_world_usage = ["Network services", "Proxies and load balancers"]
```

## Starter code (`src/lib.rs`)

- Declare the whole public API the tests use: types, their fields, traits, function signatures. Learners fill in bodies; they shouldn't have to guess names.
- Every body the learner writes is `todo!("...")` with a short message that mentions the parameters, so they count as used and the template compiles without warnings: `todo!("withdraw {amount} from account {}", self.id)`. A parameter that can't be formatted (a closure, a generic `T` without `Debug`) gets a leading underscore in the starter code.
- One-line `///` doc comment on each public item saying what it does, not how.
- Derive what the tests need: usually `Debug`, `Clone`, `PartialEq`.
- `cargo clippy --all-targets -- -D warnings` must be clean.
- Don't leave the answer in comments. A comment that states a rule from the README ("ids start at 1") is fine.

## Tests (`tests/solution_test.rs`)

- Integration tests: `use challenge_7::{BankAccount, AccountError};`. Only the public API is reachable, and that's intentional.
- One behavior per `#[test]`, named after what it checks: `withdraw_below_minimum_balance_is_rejected`. The names appear in the web UI, and every test counts on the scoreboard.
- Roughly: Beginner 6-12 tests, Intermediate 10-20, Advanced 15-30.
- Cover the normal path, the edges (empty input, one element, limits like `i32::MAX`, non-ASCII text), and every error the README promises.
- Deterministic and fast: the file runs in under two seconds in a debug build. No real network. No wall clock: if time matters, the API takes a clock, an `Instant` or a `Duration` from the caller. Concurrency tests synchronize with channels, `Barrier` or `join`, never with sleep-and-hope.
- Never use `#[should_panic]`. The starter code's `todo!()` panics too, so the test would pass before any work is done. Design the API to return `Result` or `Option` and assert on that.
- Compare floats with a tolerance helper, not `==`.
- Fixtures go in `tests/fixtures/` and are loaded with `include_str!("fixtures/name.txt")`, so they resolve no matter where the test crate is built.
- Add a message to an assertion when the values alone wouldn't explain the failure.
- No extra dev-dependencies unless a crate track needs one (for example `tower` to call an axum router with `oneshot`).

## README.md

Classic challenges keep the Go repo's outline. The web UI hides the last two sections, so keep their headings exactly:

```
[View the Scoreboard](SCOREBOARD.md)

# Challenge N: Title

## Problem Statement
## Function Signature          (or "## Requirements" plus "## Function Signatures" for a bigger API)
## Input Format                (when it makes sense)
## Output Format
## Constraints
## Sample Input and Output     (or "## Examples")
## Instructions
## Testing Your Solution Locally
```

Copy the last two sections from `challenge-1/README.md` and change the challenge number and function names.

Crate-track READMEs follow the Go repo's package challenges: a title, two or three sentences on what you're building, `## Challenge Requirements`, the types or API, a request/response or usage example, `## Testing Requirements`, then the same two closing sections.

## hints.md

`# Hints for <Title>`, then four to six `## Hint N: <topic>` sections. Start with a nudge and end with a near-solution for the hardest part. Never paste the whole solution.

## learning.md

`# Learning Materials for <Title>`. Teach the concepts the challenge uses with small examples that are not the solution. End with:

- `## Coming from Go`: how this problem is usually written in Go (the Go track of the same challenge lives in `RezaSi/go-interview-practice`), and what changes in Rust. Be concrete: types, ownership, errors, concurrency primitives, what the compiler now checks for you.
- `## Further Reading`: three to six links. Only link pages you know exist: the Rust Book (`https://doc.rust-lang.org/book/...`), the standard library docs, Rust by Example, the Rustonomicon, the Async Book, crate docs on docs.rs.

## Porting a challenge from the Go repo

Keep the number and the title so people can compare the two tracks. Don't translate line by line; redesign the API the way a Rust developer would write it:

- Errors are an enum implementing `std::error::Error` and `Display`, returned in a `Result`.
- "Not found" is `Option`, not a zero value or a sentinel.
- Interfaces become traits; struct embedding becomes composition.
- Take `&str` and `&[T]`, return owned values. Borrow in queries (`fn find(&self, id: u32) -> Option<&Employee>`).
- Goroutines and channels become threads, `std::sync::mpsc`, `Mutex`/`RwLock` and `Arc`, or `std::thread::scope` when the work is bounded.
- When the Go version depends on something std doesn't have (an HTTP server, gRPC, `context.Context`), keep the idea and drop the transport: handlers as functions, services behind traits, cancellation as a token type.

## Writing style

- Write like a maintainer explaining something to a colleague: plain words, short sentences, concrete examples. Say why, not only what.
- No filler or hype. Avoid "comprehensive", "robust", "seamless", "leverage", "delve", "embark", "journey", "unlock", "elevate", "powerful", "Let's dive in". No emoji in challenge files.
- Use em dashes rarely; a comma, colon or parentheses usually reads better.
- Don't restate the heading in the first sentence, and don't explain what the reader obviously knows.
- US spelling.

## Reference solution and checks

Every challenge needs a reference solution that passes all tests, written the way the hints and learning material suggest. References are not committed (people should try before they look); maintainers keep them outside the repository.

Before opening a pull request:

```bash
scripts/check_challenge.sh challenge-N path/to/reference.rs
```

It has to end with `all checks passed`. It checks the files and metadata, rustfmt, clippy with `-D warnings` on the starter code and tests, that the starter code compiles but fails, and that the reference passes every test, is clippy-clean and is formatted.

## Difficulty

- **Beginner:** one main concept, a few free functions or one small struct, no explicit lifetimes, no concurrency.
- **Intermediate:** structs, enums and traits working together, custom errors, iterators, simple threads.
- **Advanced:** concurrency, generics with trait bounds, ownership-heavy designs, algorithms where complexity matters.
