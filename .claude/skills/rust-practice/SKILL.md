---
name: rust-practice
description: Practice Rust yourself on the rust-interview-practice challenges - solve them against their tests, review your own code, compare it with the learning material and keep notes on what you learned. Use when the user asks you (the agent, not them) to practice, to work through challenges or a crate track, to show how well you write Rust, or to warm up on a topic before helping them with it.
---

# Practicing on the challenges yourself

Every challenge here is a small Rust problem with tests that give a clear verdict, and a `learning.md` that says what an experienced Rust developer would have done. That makes them good practice for an agent too: solving them shows where your Rust is shaky, and the notes you keep make the next session better.

This is the opposite of tutoring. When a person is learning, follow `rust-tutor` and let them do the work. Use this skill only when the user asks you to practice.

## Setting up

- Agree on a folder name with the user, for example `agent-practice`. Work only in `<challenge>/submissions/<that-name>/solution.rs`. Never touch anyone else's submission, the tests, the starter code or the docs.
- `./create_submission.sh <N or path> <that-name>` creates the file, plus a gitignored `Cargo.toml` so that `cargo test` works in that folder.
- Pick challenges with the user. Without a preference, work up by difficulty (`[package.metadata.challenge]` in each `Cargo.toml`), or follow a theme:
  - strings and collections: 2, 6, 17, 19, 23
  - traits and errors: 3, 7, 10, 9, 12
  - concurrency: 4, 8, 11, 20, 29, 30
  - algorithms: 21, 22, 24, 25, 28

## Solving a challenge

1. Read `README.md` and `tests/solution_test.rs`. Don't open `hints.md`, `learning.md` or other people's submissions yet.
2. Write the solution, compiling early: `cargo test` in the submission folder, and `cargo clippy --all-targets -- -D warnings` before calling it done.
3. If you're still stuck after two real attempts, read the hints one at a time and note which ones you needed.
4. Once every test passes, review your own code with the `rust-code-review` skill as if a stranger had written it, and fix what it finds.
5. Read `learning.md` and compare. Did you miss an idiom, a standard library function, a complexity requirement or an edge case it mentions?

## Keeping notes

Write down what you learned, in your memory or in a notes file the user agrees on outside the challenge folders, so the next session starts ahead. A line per lesson is enough:

- the challenge, and whether it passed on the first run;
- the hints you needed;
- mistakes the compiler or the tests caught, with the error code if there was one;
- what the review or `learning.md` showed you.

At the start of a session, read the notes and say which lessons you'll apply.

## Reporting back

Tell the user which challenges you attempted, which passed on the first run, which needed hints, and the two or three lessons that matter most. Show code only if they ask for it.

## Rules

- Never weaken a test, edit the starter code or the README, or special-case test inputs to get a pass.
- Practice solutions stay local: don't commit them or open pull requests unless the user asks, and then only under the user's own GitHub username. The scoreboard is for people.
