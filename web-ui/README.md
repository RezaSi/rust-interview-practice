# Web UI

A local web app for the challenges, with the same pages as the Go version's web UI: browse the classic challenges and the crate tracks, write a solution in the browser, run its tests, submit it and save it to your submissions folder, ready for a pull request, follow the scoreboards, and practice timed interviews. With an API key, the interview simulator's AI assistant reviews your code, gives hints and asks follow-up questions.

![The challenge page after a test run](../images/result.png)

## Running It

```bash
cd web-ui
cargo run --release
```

Then open <http://localhost:8080>. The first build takes a few minutes. Running a challenge's tests the first time compiles its dependencies too; after that, only your code is recompiled.

## Pages

| Page | What's on it |
|------|--------------|
| `/` | The classic challenges, filtered by difficulty and sorted by difficulty or number, and the crate tracks in the **Crate Mastery** tab, with your progress on each |
| `/challenge/N` | A challenge's description, and tabs for the editor, the tests, the results, the scoreboard, progressive hints and the learning material |
| `/crates/<crate>` | A crate track: its prerequisites, where the crate is used, the learning path and the top contributors |
| `/crates/<crate>/<challenge>` | A crate-track challenge, laid out like a classic one |
| `/interview` | The interview simulator: pick challenges and a time limit, solve them against the clock, and ask the AI assistant for help |
| `/scoreboard`, `/scoreboard/N`, `/crates/<crate>/scoreboard` | The leaderboards |

The profile menu at the top right shows your progress, your rank and your badge. It takes your GitHub username from the repository's `origin` remote (your fork) or from git's settings, and **Change Username** overrides it. What it shows comes from your clone: your solutions in `submissions/<username>/` and the `SCOREBOARD.md` files, so `git pull` to see the latest scoreboards.

Work in the editor is kept in the browser as a draft until you save it. Highlights you make in the learning material are kept in the browser too.

## Settings

All settings are environment variables, which can also go in a `.env` file in `web-ui/` or the repository root; [`env.example`](../env.example) lists them.

| Variable | Default | What it does |
|----------|---------|--------------|
| `PORT` | `8080` | The port to listen on, on 127.0.0.1. |
| `BIND` | `127.0.0.1:8080` | The full address to listen on, if you need another interface. |
| `ALLOWED_HOSTS` | none | More host names to answer, comma-separated. A name starting with a dot, like `.example.com`, allows its subdomains. |
| `RUN_TIMEOUT_SECS` | `300` | How long one test run may take before it's stopped. |
| `REPO_ROOT` | the parent of `web-ui/` | Where the repository is. |

The AI settings are in [AI_CONFIG.md](../AI_CONFIG.md).

In a GitHub codespace, the web UI also answers the codespace's forwarded address, so the **Ports** tab's link works without settings.

## How Tests Run

**Run Tests** (or Ctrl+Enter in the editor, Cmd+Enter on a Mac) saves the editor's code to a temporary file and runs [`scripts/run_challenge.sh`](../scripts/run_challenge.sh) on it: the same script `run_tests.sh` and CI use, so a pass in the web UI is a pass on the scoreboard. One run happens at a time, and a run that takes longer than `RUN_TIMEOUT_SECS` is stopped.

**Submit Solution** runs the tests too. When they all pass, **Save to Filesystem** writes the code to `<challenge>/submissions/<username>/solution.rs`, with the same local `Cargo.toml` that `create_submission.sh` writes, and the page shows the git commands and the steps to open the pull request.

## Security

The web UI runs whatever code is in the editor on your machine, so it only takes requests from you:

- It listens on 127.0.0.1 unless `BIND` says otherwise. Don't bind it to a public address.
- It only answers requests addressed to localhost, or a host in `ALLOWED_HOSTS`, which stops DNS rebinding attacks.
- Requests that run or save code are refused when they come from another site open in the same browser, judged by the `Origin` and `Sec-Fetch-Site` headers.
- Pages run no inline scripts, and a Content-Security-Policy keeps it that way. Scripts and styles load from this server and two CDNs, jsDelivr (Bootstrap and its icons) and cdnjs (the Ace editor, highlight.js and marked), each pinned to an exact version with a Subresource Integrity hash, so a changed file is refused.
- Markdown from the challenges is rendered on the server, and AI answers in the page; both show raw HTML as text.
- Saved files can only go into a challenge's `submissions/<username>/` folder, with the username checked against GitHub's rules.

Because the libraries come from CDNs, as in the Go version, the pages need an internet connection to load.

## The API

The pages use a JSON API whose routes and fields follow the Go version's. It works from scripts too:

| Method and path | Body or query | Returns |
|-----------------|---------------|---------|
| `GET /api/challenges` | | the classic challenges: `id`, `title`, `difficulty` |
| `GET /api/challenges/{n}` | | one challenge, with its `description` in Markdown, `descriptionHtml` and the starter `template` |
| `POST /api/run` | `{"challengeId", "code"}` | the test run: `passed`, `compiled`, `timedOut`, `testsPassed`, `testsTotal`, `tests`, `output`, `executionMs` |
| `POST /api/submissions` | `{"username", "challengeId", "code"}` | the same, for **Submit Solution** |
| `POST /api/save-to-filesystem` | `{"username", "challengeId", "code"}` | `{"success", "message", "filePath", "gitCommands"}` |
| `POST /api/crates/{crate}/{challenge}/test` | `{"code"}` | the test run of a crate-track challenge |
| `POST /api/crates/{crate}/{challenge}/submit` | `{"code", "username"}` | the same, for **Submit Solution** |
| `POST /api/crates-save-to-filesystem` | `{"username", "crateName", "challengeId", "code"}` | like `/api/save-to-filesystem` |
| `POST /api/refresh-attempts` | `{"username"}` | the classic challenges you have a solution for (`attemptedIds`) and your score on each (`scores`) |
| `GET /api/git-username` | | `{"success", "username", "source"}` |
| `GET /api/main-leaderboard` | | everyone who completed a classic challenge, ranked, and `totalChallenges` |
| `GET /api/main-scoreboard-rank` | `?username=` | `{"rank"}`, 0 when unranked |
| `GET /api/crate-leaderboard` | `?crate=` | a crate track's leaderboard |
| `GET /api/scoreboard/{n}` | | a classic challenge's scoreboard, with commit dates |
| `GET /api/ai/status` | | `{"enabled", "provider", "model"}` |
| `POST /api/ai/code-review` | `{"challengeId", "code", "context"}` | `overall_score`, `readability_score`, `interviewer_feedback`, `issues`, `suggestions`, `follow_up_questions`, `complexity`, `test_coverage` |
| `POST /api/ai/code-hint` | `{"challengeId", "code", "hintLevel"}` | `{"hint", "hintLevel"}`, for levels 1 to 4 |
| `POST /api/ai/interviewer-questions` | `{"challengeId", "code", "userProgress"}` | `{"questions"}` |

A crate-track challenge is named by its crate and folder, like `tokio` and `challenge-1-spawning-tasks`.

```bash
curl -s localhost:8080/api/run -H 'Content-Type: application/json' \
  -d "$(jq -n --rawfile code challenge-1/submissions/you/solution.rs '{challengeId: 1, code: $code}')"
```

## Development

```bash
cargo test -p web-ui
cargo clippy -p web-ui --all-targets -- -D warnings
```

The tests read the real challenges, swap the test runner for a fake one, and never call an AI provider. The templates, styles and scripts in `templates/` and `static/` are built into the binary, so restart the server after changing them.
