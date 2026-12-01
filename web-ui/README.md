# Web UI

A local web app for the challenges: browse them, read each one's description, hints and learning material, write your solution in the browser, run its tests, and save it to your submissions folder, ready for a pull request. With an API key, it can also review your code, give hints and interview you about your solution.

![The challenge page after a test run](../images/result.png)

## Running It

```bash
cd web-ui
cargo run --release
```

Then open <http://localhost:8080>. The first build takes a few minutes. Running a challenge's tests the first time compiles its dependencies too; after that, only your code is recompiled.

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

**Run tests** saves the editor's code to a temporary file and runs [`scripts/run_challenge.sh`](../scripts/run_challenge.sh) on it: the same script `run_tests.sh` and CI use, so a pass in the web UI is a pass on the scoreboard. One run happens at a time, and a run that takes longer than `RUN_TIMEOUT_SECS` is stopped.

**Save** writes the code to `<challenge>/submissions/<username>/solution.rs`, with the same local `Cargo.toml` that `create_submission.sh` writes, and shows the git commands to commit it. Until you save, your work is kept as a draft in the browser.

## Security

The web UI runs whatever code is in the editor on your machine, so it only takes requests from you:

- It listens on 127.0.0.1 unless `BIND` says otherwise. Don't bind it to a public address.
- It only answers requests addressed to localhost, or a host in `ALLOWED_HOSTS`, which stops DNS rebinding attacks.
- Requests that run or save code are refused when they come from another site open in the same browser, judged by the `Origin` and `Sec-Fetch-Site` headers.
- Pages load no third-party scripts, and a Content-Security-Policy keeps it that way. Markdown from the challenges is rendered on the server, with any raw HTML shown as text.
- Saved files can only go into a challenge's `submissions/<username>/` folder, with the username checked against GitHub's rules.

## The API

The pages use a small JSON API, which also works from scripts:

| Method and path | Body or query | Returns |
|-----------------|---------------|---------|
| `POST /api/run` | `{"challenge", "code"}` | the test report: `compiled`, `timed_out`, `passed`, `failed`, `tests`, `output` |
| `POST /api/save` | `{"challenge", "username", "code"}` | `{"path"}` |
| `GET /api/submission` | `?challenge=&username=` | `{"code"}` of a saved solution |
| `GET /api/ai/status` | | `{"enabled", "provider", "model"}` |
| `POST /api/ai/review` | `{"challenge", "code"}` | `{"summary", "issues", "suggestions"}` |
| `POST /api/ai/hint` | `{"challenge", "code", "level"}` | `{"hint", "level"}` |
| `POST /api/ai/questions` | `{"challenge", "code"}` | `{"questions"}` |

A challenge is named by its folder: `challenge-7` or `crates/tokio/challenge-1-spawning-tasks`.

```bash
curl -s localhost:8080/api/run -H 'Content-Type: application/json' \
  -d "$(jq -n --rawfile code challenge-1/submissions/you/solution.rs '{challenge: "challenge-1", code: $code}')"
```

## Development

```bash
cargo test -p web-ui
cargo clippy -p web-ui --all-targets -- -D warnings
```

The tests read the real challenges, swap the test runner for a fake one, and never call an AI provider.
