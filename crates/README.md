# Crate Tracks

Classic challenges teach the language. Crate tracks teach the libraries you'll meet in almost every Rust codebase, through short series of practical challenges that build on each other.

| Track | Category | Challenges | What you build |
|-------|----------|:----------:|----------------|
| [tokio](./tokio) | async | 4 | Tasks, channels, timeouts and `select!`, and a server that shuts down gracefully |
| [axum](./axum) | web | 4 | A REST API with routing, middleware, validation and authentication |
| [serde](./serde) | serialization | 4 | JSON models, enum representations, custom formats, real-world payloads |
| [clap](./clap) | cli | 4 | CLIs with flags, validation, subcommands and config layering |

Do the challenges of a track in order; each one assumes the previous ones. The tracks are independent of each other, though axum is easier after tokio, and serde shows up in the axum track.

## Layout

```
crates/
└── <crate>/
    ├── README.md                     what the track covers
    ├── track.toml                    track metadata and learning path
    └── challenge-N-<slug>/
        ├── Cargo.toml                dependencies and challenge metadata
        ├── README.md                 what to build
        ├── src/lib.rs                starter code
        ├── tests/solution_test.rs    the tests
        ├── hints.md
        ├── learning.md
        ├── run_tests.sh
        ├── SCOREBOARD.md
        └── submissions/<username>/solution.rs
```

Solving a crate challenge works like a classic one:

```bash
./create_submission.sh crates/tokio/challenge-1-spawning-tasks
cd crates/tokio/challenge-1-spawning-tasks/submissions/yourusername
cargo test
```

The first build compiles the crate's dependencies, which takes a minute or two. They're shared through the repository's `target/` folder, so later challenges start fast.

## Adding a Track

Open an issue with the crate and the four or five challenges you'd like to write, then follow the crate-track section of [the challenge conventions](../.claude/skills/challenge-author/SKILL.md). Tracks we'd like to have: sqlx, reqwest, tracing, rayon, thiserror/anyhow.
