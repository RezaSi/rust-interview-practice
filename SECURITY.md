# Security Policy

## Reporting a Vulnerability

Please don't open a public issue for security problems.

Email **rezashiri88@gmail.com** with:

- a description of the problem and its impact
- steps to reproduce, or a minimal proof of concept
- the commit or version you tested
- a suggested fix, if you have one

You'll get a first answer within 48 hours and a status update within a week. Once a fix is out, we'll credit you in the release notes unless you prefer otherwise.

## What's in Scope

- **The web UI** (`web-ui/`). It compiles and runs code you write, on your own machine, with your user's permissions. That's the point of it, so it listens on `127.0.0.1` by default; don't expose it to a network you don't trust. Reports about it reaching beyond the repository folder, leaking API keys, or being driven by another website are in scope.
- **CI workflows** (`.github/workflows/`). Pull requests contain code from strangers. Workflows that run submitted code do so in jobs with read-only permissions and no secrets; only separate jobs that never execute submissions can write to the repository. A way around that split is a vulnerability.
- **Scripts** under `scripts/` and `create_submission.sh`, for example path traversal through a crafted username or challenge name.

Bugs in a challenge's tests (a wrong solution that passes) aren't security issues; open a normal issue for those.

## Running Untrusted Code

Running someone else's `solution.rs` runs their code. The tests of every challenge execute the submission, and Rust code can do anything your user can. Review submissions before you run them locally, or use a container.
