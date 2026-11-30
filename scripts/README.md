# Scripts

## For everyone

| Script | What it does |
|--------|--------------|
| `run_challenge.sh <challenge> [username \| solution.rs]` | Runs a challenge's tests against one solution. Every other way of testing (`run_tests.sh`, CI, the web UI) goes through it. |

## For maintainers

| Script | What it does |
|--------|--------------|
| `check_challenge.sh <challenge> [reference.rs]` | Checks a challenge definition: required files, `Cargo.toml` metadata, formatting, clippy, a starter that compiles and fails, and, given a reference solution, that it passes. |
| `update_scoreboards.py <challenge>... \| --all` | Re-tests every submission of the given challenges and rewrites their `SCOREBOARD.md`. It runs submitted code. |
| `generate_main_scoreboard.py` | Rebuilds the classic and crate track leaderboards in the root `README.md` from the `SCOREBOARD.md` files. |
| `generate_contributor_badges.py` | Writes the achievement badges in `badges/`. |

## Used by the workflows

| Script | What it does |
|--------|--------------|
| `check_pr_files.py BASE HEAD AUTHOR [--approved]` | PR Tests: checks that a pull request only changes its author's own `solution.rs` files, and lists the challenges to test. |
| `changed_challenges.py BASE HEAD --submissions \| --definitions` | Lists the challenges whose submissions, or whose definitions, changed between two commits. |
| `apply_scoreboards.py DIRECTORY` | Copies scoreboards produced by another job into the repository, keeping only well-formed rows for users who have a submission. |
| `scoreboards.py` | Shared code: finding challenges and reading and writing `SCOREBOARD.md`. |

The Python scripts need Python 3.9 or later and only the standard library.

## How a solution reaches the scoreboard

1. A pull request adds `challenge-N/submissions/<username>/solution.rs`.
2. **PR Tests** (`.github/workflows/pr-tests.yml`) checks the changed paths and runs the tests, with a read-only token. Its `pr-status` check sums it up.
3. The pull request is merged, by a maintainer or by **Auto Merge Ready PRs** (`auto-merge.yml`), which merges solutions whose `pr-status` passed after they've been open for 12 hours, checking the changed files itself first.
4. **Update Scoreboards** (`update-scoreboards.yml`) re-tests every submission of the changed challenges in a job without write access, then a second job validates the results, regenerates the leaderboards and badges, and commits them.
