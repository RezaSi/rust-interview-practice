
# Rust Interview Practice

<div align="center">

[![GitHub Stars](https://img.shields.io/github/stars/RezaSi/rust-interview-practice?style=for-the-badge&logo=github&color=yellow)](https://github.com/RezaSi/rust-interview-practice/stargazers)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-CE422B?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Challenges](https://img.shields.io/badge/Challenges-30+-brightgreen?style=for-the-badge&logo=checkmarx)](#challenge-categories)
[![Crate Tracks](https://img.shields.io/badge/Crate%20Tracks-4-orange?style=for-the-badge)](#crate-tracks)

**⭐ Star the repo if it's useful to you**
<br/>
<br/>
</div>

Practice Rust the way you'll use it at work: interview-style problems, real crates like tokio, axum, serde and clap, tests that tell you when you're done, and a public scoreboard to keep you going.

This is the Rust sibling of [Go Interview Practice](https://github.com/RezaSi/go-interview-practice). Every classic challenge exists in both repositories, so if you know Go, or you're rewriting Go services in Rust, you can solve a problem you already understand and see exactly what changes.

---

## Visual Overview

### Interactive Challenge Platform

<div align="center">
  <img src="./images/challenges.png" alt="Rust Interview Practice web UI - challenge library" width="90%">
  <p><em>The challenge library in the local web UI: 30 classic challenges and 4 crate tracks</em></p>
</div>

---

### Code & Test Experience

<div align="center">
  <img src="./images/challenge.png" alt="Rust Interview Practice web UI - challenge" width="48%" style="margin-right: 2%;">
  <img src="./images/result.png" alt="Rust Interview Practice web UI - test results" width="48%">
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" width="48%">
        <strong>Code Editor</strong><br>
        <em>Write your solution next to the problem statement,<br>with the tests and learning material one tab away</em>
      </td>
      <td width="4%"></td>
      <td align="center" width="48%">
        <strong>Test Results</strong><br>
        <em>Every test with its result, and compiler errors<br>shown the way rustc reports them</em>
      </td>
    </tr>
  </table>
</div>

---

### Crate Tracks

<div align="center">
  <img src="./images/crate-track.png" alt="Rust Interview Practice web UI - the tokio track" width="90%">
  <p><em>Each crate track lists what to know first, where the crate is used, and its challenges in order</em></p>
</div>

---

### Interview Simulator

<div align="center">
  <img src="./images/interview.png" alt="Rust Interview Practice web UI - interview simulator" width="90%">
  <p><em>Timed mock interviews over the challenges you pick, with an AI assistant for reviews, questions and hints</em></p>
</div>

---

## 🏆 Top 10 Leaderboard

Our most accomplished Rust developers, ranked by number of challenges completed:

> **Note**: The data below is automatically updated by GitHub Actions when challenge scoreboards change.

| 🏅 | Developer | Solved | Rate | Achievement | Progress |
|:---:|:---:|:---:|:---:|:---:|:---|
| 🥇 | <img src="https://github.com/RezaSi.png" width="24" height="24" style="border-radius: 50%;"><br/>**[RezaSi](https://github.com/RezaSi)** | **4**/30 | **13.3%** | Beginner | ✅✅⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜<br/>⬜⬜⬜⬜⬜✅✅⬜⬜⬜⬜⬜⬜⬜⬜ |
| 🥈 | <img src="https://github.com/stdstring.png" width="24" height="24" style="border-radius: 50%;"><br/>**[stdstring](https://github.com/stdstring)** | **1**/30 | **3.3%** | Beginner | ✅⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜<br/>⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜ |

<div align="center">

✅ Completed • ⬜ Not Completed

*All 30 challenges shown in two rows*

</div>

*Updated automatically based on 30 available challenges*

### Challenge Progress Overview

- **Total Challenges Available**: 30
- **Active Developers**: 2
- **Most Challenges Solved**: 4 by RezaSi

<!-- END_CLASSIC_LEADERBOARD -->
## 🚀 Crate Tracks Leaderboard

Learn the crates Rust services are built on, one practical challenge at a time.

> **Note**: The data below is automatically updated by GitHub Actions when crate track scoreboards change.

| 🏅 | Developer | Total Solved | Crates | Achievement | Challenge Distribution |
|:---:|:---:|:---:|:---:|:---:|:---|
| 🥇 | <img src="https://github.com/RezaSi.png" width="24" height="24" style="border-radius: 50%;"><br/>**[RezaSi](https://github.com/RezaSi)** | **1** | **1** crate | 🌱 Crate Beginner | **serde**: 1 |

<div align="center">

🚀 **Crate Tracks** - Learn the crates Rust services are built on

</div>

### 📦 Per-Crate Progress

#### serde

| Rank | Developer | Completed | Progress |
|:---:|:---:|:---:|:---|
| 🥇 | **[RezaSi](https://github.com/RezaSi)** | 1/4 | 🟩🟩⬜⬜⬜⬜⬜⬜⬜⬜ 25% |

<!-- END_CRATE_LEADERBOARD -->
## Key Features

- **Interactive Web UI** - Write, run and submit solutions in your browser, with compiler errors right next to your code
- **Real tests** - Every challenge is a small crate, and `cargo test` decides when you're done, locally and in CI
- **Crate Tracks** - Learn tokio, axum, serde and clap through short, practical series
- **Coming from Go** - Each challenge has a Go twin, and its learning material explains what's different in Rust
- **Automated Scoreboards** - Solutions are tested on merge and ranked automatically
- **Profile Badges** - Auto-updating badges for your GitHub profile, LinkedIn or portfolio
- **AI Interview Simulation** - Code review, follow-up questions and progressive hints from Gemini, OpenAI or Claude
- **Agent Skills** - Make your coding agent tutor you instead of solving the challenge for you

## AI Interview Simulation

Turn practice into something closer to a real interview:

**Code Review** - Feedback on correctness, ownership and borrowing, error handling, complexity and idiomatic Rust

**Interview Questions** - Follow-up questions based on how you solved the problem

**Progressive Hints** - Four levels, from a subtle nudge to a detailed explanation

**Multi-LLM Support** - Gemini (free tier), OpenAI or Claude

Open **Interview Simulator** in the web UI, pick challenges and a time limit, and ask the AI assistant while the clock runs. Add an API key to `web-ui/.env` to turn it on. See [AI_CONFIG.md](AI_CONFIG.md).

## Learning with AI Agents

Coding agents write Rust well, which is exactly the problem when you're trying to learn it. This repository ships an [`AGENTS.md`](AGENTS.md) and a set of skills so that Claude Code, Codex, Cursor, Copilot and similar tools act as a tutor here instead of handing you the answer.

| Skill | What it does |
|-------|--------------|
| [`rust-tutor`](.claude/skills/rust-tutor/SKILL.md) | Helps you through a challenge with questions and the challenge's hints, one step at a time, and explains compiler errors instead of silencing them |
| [`rust-code-review`](.claude/skills/rust-code-review/SKILL.md) | Reviews your solution the way a senior Rust developer would, with the most important fix first |
| [`rust-interviewer`](.claude/skills/rust-interviewer/SKILL.md) | Runs a mock interview about your solution, changes the problem halfway like real interviewers do, and ends with a scorecard |
| [`go-to-rust`](.claude/skills/go-to-rust/SKILL.md) | Maps Go concepts to Rust and walks through porting Go code without writing Go in Rust syntax |
| [`rust-practice`](.claude/skills/rust-practice/SKILL.md) | Lets your agent practice on the challenges itself: it solves them against the tests, reviews its own code and keeps notes on what it learned |
| [`challenge-author`](.claude/skills/challenge-author/SKILL.md) | The conventions for adding challenges, for contributors and their agents |

Open the repository in your agent and try "I'm stuck on challenge 7", "review my solution to challenge 28" or "interview me on challenge 4".

Agents can practice here too. Ask yours to "practice on the concurrency challenges and tell me what you learned", and it works through them like a student would: tests first, hints only when stuck, a self-review at the end, and notes it can build on next time.

`rust-code-review` and `go-to-rust` are useful outside this repo too. Copy them into `~/.claude/skills/` (or your agent's skills folder) to use them in your own projects.

Agents that look for an index first will find one in [`llms.txt`](llms.txt).

---

## Quick Start

> **Important**: Fork this repository before cloning, otherwise you won't be able to push your solutions or open pull requests.

You need Rust 1.85 or newer. If you don't have it, install it with [rustup](https://rustup.rs).

### Option 1: Web UI (Recommended)

```bash
# 1. Fork https://github.com/RezaSi/rust-interview-practice
#    (the "Fork" button in the top-right corner)

# 2. Clone your fork (replace 'yourusername' with your GitHub username)
git clone https://github.com/yourusername/rust-interview-practice.git
cd rust-interview-practice

# 3. Start the web interface
cd web-ui
cargo run --release

# 4. Open http://localhost:8080 in your browser

# 5. Optional: enable the AI features with a free Gemini API key
echo "AI_PROVIDER=gemini" > .env
echo "GEMINI_API_KEY=your_actual_api_key_here" >> .env
# Get a key at https://aistudio.google.com/apikey
# .env files are ignored by git
```

The first build takes a few minutes. After that the web UI starts in seconds, and running a challenge's tests only recompiles your code.

**After your tests pass and you press Submit Solution:**
- **Save to Filesystem** writes your solution to `challenge-N/submissions/yourusername/solution.rs` in your local clone
- The web UI shows the git commands to commit and push it
- Open a pull request to get on the scoreboard

### Option 2: GitHub Codespaces

1. **Fork this repository**
2. Click the green **Code** button on your fork, open the **Codespaces** tab and click **Create codespace on main**
3. When it's ready, run in the terminal:
   ```bash
   cd web-ui
   cargo run --release
   ```
4. Open the **Ports** tab and click the globe icon next to port 8080

The codespace comes with Rust, rust-analyzer and the dependencies already fetched.

### Option 3: Command Line

```bash
# 1. Fork and clone (see above)
cd rust-interview-practice

# 2. Set up your submission for challenge 1
./create_submission.sh 1

# 3. Implement challenge-1/submissions/yourusername/solution.rs in your editor

# 4. Run the tests
cd challenge-1/submissions/yourusername
cargo test
```

`create_submission.sh` puts a small, gitignored `Cargo.toml` next to your solution, so `cargo test` and rust-analyzer work right in that folder.

## Profile Badges for Contributors

Show your progress on your GitHub profile, portfolio or website with badges that update automatically.

```markdown
[![Rust Interview Practice Achievement](https://raw.githubusercontent.com/RezaSi/rust-interview-practice/main/badges/YOUR_USERNAME.svg)](https://github.com/RezaSi/rust-interview-practice)
```

After your first merged solution, your badges are generated in [`badges/`](badges/) along with a `YOUR_USERNAME_badges.md` file listing every format.

**[Badge guide →](docs/profile-badges-guide.md)**

## Challenge Categories

### Beginner
For people new to Rust, or brushing up on the basics
- **[Challenge 1](./challenge-1)**: Sum of Two Numbers
- **[Challenge 2](./challenge-2)**: Reverse a String
- **[Challenge 3](./challenge-3)**: Employee Data Management
- **[Challenge 6](./challenge-6)**: Word Frequency Counter
- **[Challenge 17](./challenge-17)**: Palindrome Checker
- **[Challenge 18](./challenge-18)**: Temperature Converter
- **[Challenge 19](./challenge-19)**: Slice Operations
- **[Challenge 21](./challenge-21)**: Binary Search Implementation
- **[Challenge 22](./challenge-22)**: Greedy Coin Change

### Intermediate
For developers who know the syntax and want to get comfortable with ownership, traits and errors
- **[Challenge 4](./challenge-4)**: Concurrent Graph BFS Queries
- **[Challenge 5](./challenge-5)**: HTTP Authentication Middleware
- **[Challenge 7](./challenge-7)**: Bank Account with Error Handling
- **[Challenge 10](./challenge-10)**: Polymorphic Shape Calculator
- **[Challenge 13](./challenge-13)**: SQL Database Operations
- **[Challenge 14](./challenge-14)**: Microservices with gRPC-Style Services
- **[Challenge 16](./challenge-16)**: Performance Optimization
- **[Challenge 20](./challenge-20)**: Circuit Breaker Pattern
- **[Challenge 23](./challenge-23)**: String Pattern Matching
- **[Challenge 27](./challenge-27)**: Generic Data Structures

### Advanced
Problems that test real command of Rust and of computer science fundamentals
- **[Challenge 8](./challenge-8)**: Chat Server with Channels
- **[Challenge 9](./challenge-9)**: Book Management Service
- **[Challenge 11](./challenge-11)**: Concurrent Web Content Aggregator
- **[Challenge 12](./challenge-12)**: File Processing Pipeline with Advanced Error Handling
- **[Challenge 15](./challenge-15)**: OAuth2 Authentication System
- **[Challenge 24](./challenge-24)**: Longest Increasing Subsequence
- **[Challenge 25](./challenge-25)**: Graph Algorithms: Shortest Paths
- **[Challenge 26](./challenge-26)**: Regular Expression Text Processor
- **[Challenge 28](./challenge-28)**: Cache with Multiple Eviction Policies
- **[Challenge 29](./challenge-29)**: Rate Limiter
- **[Challenge 30](./challenge-30)**: Context Management

## Crate Tracks

Each track is a short series about one crate, from the first steps to the patterns you'll meet in production code.

| Track | What you build | Challenges |
|-------|----------------|:----------:|
| **[tokio](./crates/tokio)** | Tasks, channels, timeouts and `select!`, and a server that shuts down gracefully | 4 |
| **[axum](./crates/axum)** | A REST API with routing, middleware, validation and authentication | 4 |
| **[serde](./crates/serde)** | JSON models, enum representations, custom formats and real-world payloads | 4 |
| **[clap](./crates/clap)** | Command-line tools with flags, validation, subcommands and config layering | 4 |

## How to Use This Repository

### 1. Pick a Challenge
Browse them in the web UI or in this repository. Each challenge has:
- A problem statement and the API to implement
- Tests that define "done"
- Hints, from a nudge to a near-solution
- Learning material, including what's different if you're coming from Go

### 2. Implement Your Solution
Write code that passes every test. Let the compiler help: in Rust, a lot of the learning happens in the error messages.

### 3. Test and Refine
Once it passes, make it better:
- Correctness on edge cases
- Fewer clones and allocations
- Clear, idiomatic code (`cargo clippy` is a good second opinion)

### 4. Submit and Compare
Open a pull request with your `solution.rs`:
- CI runs the same tests on your code
- Passing solutions are merged and added to the scoreboard
- Your profile badge updates

### 5. Learn and Progress
Read the learning material, compare your solution with others in the challenge's `submissions/` folder, and move on to the next challenge or a crate track.

## Contributing

Contributions are welcome:

**Submit solutions** to classic challenges and crate tracks.

**Add challenges**, especially new crate tracks (sqlx, reqwest, tracing and rayon are on the wish list).

**Improve the web UI**, the docs or the agent skills.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the details.

---

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

The MIT License covers the code and the challenges. It doesn't cover the project's name: you're welcome to fork it, run your own copy or build something new on it, but please don't call your version "Rust Interview Practice" or present it as the official project.

## Stargazers over time

<a href="https://www.star-history.com/?repos=RezaSi%2Frust-interview-practice&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=rezasi/rust-interview-practice&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=rezasi/rust-interview-practice&type=date&legend=top-left" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=rezasi/rust-interview-practice&type=date&legend=top-left" />
 </picture>
</a>

---

**Happy coding!** 🦀
