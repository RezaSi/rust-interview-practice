# Profile Badges

Every developer who solves a challenge gets badges in the [`badges/`](../badges/) folder. GitHub Actions regenerates them whenever the scoreboards change, so a badge in your profile keeps itself up to date.

## Getting Yours

1. Solve a challenge and get your pull request merged. Your badges appear within a few minutes of the merge.
2. Open `badges/YOUR_USERNAME_badges.md` in the repository. It has every badge with its Markdown, ready to copy.
3. Paste the one you like into your profile README, your project's README, or anywhere that shows Markdown or images.

## The Badges

**Card**, 350 by 120 pixels, with your level and progress:

```markdown
[![Rust Interview Practice](https://raw.githubusercontent.com/RezaSi/rust-interview-practice/main/badges/YOUR_USERNAME.svg)](https://github.com/RezaSi/rust-interview-practice)
```

**Compact**, 400 by 60 pixels, for the top of a profile:

```markdown
[![Rust Interview Practice](https://raw.githubusercontent.com/RezaSi/rust-interview-practice/main/badges/YOUR_USERNAME_compact.svg)](https://github.com/RezaSi/rust-interview-practice)
```

**Shields.io**, to sit in a row of other shields badges:

```markdown
[![Rust Interview Practice](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/RezaSi/rust-interview-practice/main/badges/YOUR_USERNAME.json&style=for-the-badge&logo=rust&logoColor=white)](https://github.com/RezaSi/rust-interview-practice)
```

Replace `YOUR_USERNAME` with your GitHub username, matching its case.

## Levels

Levels follow the number of classic challenges you've solved and the share of all of them:

| Level | Challenges solved | Completion |
|-------|-------------------|------------|
| 🌱 Beginner | 1 or more | any |
| ⚡ Advanced | 10 or more | 30% or more |
| 🎯 Expert | 15 or more | 50% or more |
| 🏆 Master | 20 or more | 65% or more |

A challenge counts as solved when your solution passes every one of its tests.

## Your GitHub Profile README

GitHub shows a README on your profile page when you have a repository with the same name as your username, with a `README.md` in it. GitHub's documentation on [managing your profile README](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme) walks through creating one.

## LinkedIn and Elsewhere

Sites that don't render Markdown can still use the image itself. Link to the card's URL, `https://raw.githubusercontent.com/RezaSi/rust-interview-practice/main/badges/YOUR_USERNAME.svg`, or add it as an image to a portfolio page.

## Troubleshooting

- **No badge for you yet.** Badges are made when the scoreboards update after a merge. Check that your username is in the challenge's `SCOREBOARD.md`.
- **The badge shows an old level.** GitHub caches images in READMEs for a while. It updates on its own; a hard refresh of the page can speed it up.
- **The image doesn't load.** Check the username's case: `RezaSi.svg` and `rezasi.svg` are different files.
