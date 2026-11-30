#!/usr/bin/env python3
"""Generates achievement badges for everyone who has solved a challenge.

    python3 scripts/generate_contributor_badges.py

For each user it writes, into badges/:

    USERNAME.svg           a 350x120 card with level and progress
    USERNAME_compact.svg   a 400x60 strip for the top of a profile README
    USERNAME.json          data for a shields.io endpoint badge
    USERNAME_badges.md     the Markdown to copy for each of them
"""

from __future__ import annotations

import json
import sys
from collections import defaultdict
from html import escape

from scoreboards import REPO, REPO_URL, ROOT, classic_challenges, completed_by, crate_challenges

BADGES = ROOT / "badges"
RAW = f"https://raw.githubusercontent.com/{REPO}/main/badges"
FONT = "-apple-system,BlinkMacSystemFont,Segoe UI,Helvetica,Arial,sans-serif"

# Same thresholds as the Go repository: challenges solved and completion rate.
LEVELS = [
    ("Master", 20, 65, "#B8860B", "🏆"),
    ("Expert", 15, 50, "#0969DA", "🎯"),
    ("Advanced", 10, 30, "#D9480F", "⚡"),
    ("Beginner", 1, 0, "#2DA44E", "🌱"),
]


def level_for(solved: int, total: int) -> tuple[str, str, str]:
    rate = solved / total * 100 if total else 0
    for name, minimum, minimum_rate, color, emoji in LEVELS:
        if solved >= minimum and rate >= minimum_rate:
            return name, color, emoji
    name, _, _, color, emoji = LEVELS[-1]
    return name, color, emoji


def card_svg(user: str, solved: int, total: int, crates_solved: int, crates: int) -> str:
    level, color, emoji = level_for(solved, total)
    rate = solved / total * 100 if total else 0
    bar = max(6, round(140 * rate / 100)) if solved else 0
    name = escape(user)
    crate_lines = ""
    if crates_solved:
        crate_lines = (
            f'  <text x="245" y="94" font-family="{FONT}" font-size="10" fill="#57606a">Crate Tracks</text>\n'
            f'  <text x="245" y="106" font-family="{FONT}" font-size="9" font-weight="600" fill="#24292f">'
            f"{crates_solved} solved, {crates} {'crate' if crates == 1 else 'crates'}</text>\n"
        )
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="350" height="120" viewBox="0 0 350 120" role="img" aria-label="{name}: {level}, {solved} of {total} Rust Interview Practice challenges">
  <title>{name}: {level}, {solved}/{total} challenges</title>
  <defs>
    <linearGradient id="header" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#A33A0D"/>
      <stop offset="1" stop-color="#E2652B"/>
    </linearGradient>
  </defs>
  <rect x="0.5" y="0.5" width="349" height="119" rx="12" fill="#f6f8fa" stroke="#d0d7de"/>
  <path d="M0.5 12.5a12 12 0 0 1 12-12h325a12 12 0 0 1 12 12v22.5h-349z" fill="url(#header)"/>
  <text x="15" y="16" font-family="{FONT}" font-size="10" font-weight="600" fill="#ffffff">RUST INTERVIEW PRACTICE</text>
  <text x="15" y="28" font-family="{FONT}" font-size="8" fill="#ffffff" opacity="0.85">github.com/{REPO}</text>
  <text x="325" y="24" font-family="{FONT}" font-size="16" text-anchor="middle">{emoji}</text>
  <text x="15" y="57" font-family="{FONT}" font-size="14" font-weight="700" fill="#24292f">@{name}</text>
  <text x="15" y="74" font-family="{FONT}" font-size="12" font-weight="600" fill="{color}">{emoji} {level} Developer</text>
  <text x="15" y="94" font-family="{FONT}" font-size="10" fill="#57606a">Classic Challenges</text>
  <rect x="15" y="100" width="140" height="6" rx="3" fill="#d0d7de"/>
  <rect x="15" y="100" width="{bar}" height="6" rx="3" fill="{color}"/>
  <text x="162" y="106" font-family="{FONT}" font-size="9" font-weight="600" fill="#24292f">{solved}/{total} ({rate:.1f}%)</text>
{crate_lines}</svg>
"""


def compact_svg(user: str, solved: int, total: int) -> str:
    level, color, emoji = level_for(solved, total)
    rate = solved / total * 100 if total else 0
    name = escape(user)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="400" height="60" viewBox="0 0 400 60" role="img" aria-label="{name}: {level}, {solved} of {total} Rust Interview Practice challenges">
  <title>{name}: {level}, {solved}/{total} challenges</title>
  <rect x="0.5" y="0.5" width="399" height="59" rx="8" fill="#ffffff" stroke="#d0d7de"/>
  <rect x="0" y="0" width="6" height="60" rx="3" fill="{color}"/>
  <text x="20" y="21" font-family="{FONT}" font-size="12" font-weight="700" fill="#24292f">🦀 Rust Interview Practice</text>
  <text x="20" y="38" font-family="{FONT}" font-size="11" fill="#57606a">@{name}</text>
  <text x="20" y="52" font-family="{FONT}" font-size="10" font-weight="600" fill="{color}">{emoji} {level} Developer</text>
  <text x="385" y="28" font-family="{FONT}" font-size="18" font-weight="700" fill="#24292f" text-anchor="end">{solved}/{total}</text>
  <text x="385" y="45" font-family="{FONT}" font-size="10" fill="#57606a" text-anchor="end">challenges solved · {rate:.0f}%</text>
</svg>
"""


def shields_json(solved: int, total: int) -> str:
    level, color, emoji = level_for(solved, total)
    data = {
        "schemaVersion": 1,
        "label": "Rust Interview Practice",
        "message": f"{emoji} {level} ({solved}/{total})",
        "color": color.lstrip("#"),
        "style": "for-the-badge",
    }
    return json.dumps(data, indent=2, ensure_ascii=False) + "\n"


def badges_markdown(user: str, solved: int, total: int) -> str:
    level, _, emoji = level_for(solved, total)
    return f"""# Rust Interview Practice badges for {user}

{emoji} **{level}**: {solved} of {total} classic challenges solved.

Copy any of these into your GitHub profile README. They update by themselves whenever you solve another challenge.

## Card

[![Rust Interview Practice](https://raw.githubusercontent.com/{REPO}/main/badges/{user}.svg)]({REPO_URL})

```markdown
[![Rust Interview Practice]({RAW}/{user}.svg)]({REPO_URL})
```

## Compact

[![Rust Interview Practice]({RAW}/{user}_compact.svg)]({REPO_URL})

```markdown
[![Rust Interview Practice]({RAW}/{user}_compact.svg)]({REPO_URL})
```

## Shields.io

[![Rust Interview Practice](https://img.shields.io/endpoint?url={RAW}/{user}.json&style=for-the-badge&logo=rust&logoColor=white)]({REPO_URL})

```markdown
[![Rust Interview Practice](https://img.shields.io/endpoint?url={RAW}/{user}.json&style=for-the-badge&logo=rust&logoColor=white)]({REPO_URL})
```
"""


README = f"""# Badges

Every developer who solves a challenge gets a set of badges here, regenerated by GitHub Actions whenever the scoreboards change.

- `USERNAME.svg`: a 350x120 card with your level and progress
- `USERNAME_compact.svg`: a 400x60 strip for the top of a profile README
- `USERNAME.json`: data for a [shields.io endpoint badge](https://shields.io/badges/endpoint-badge)
- `USERNAME_badges.md`: the Markdown for all of them, ready to copy

Levels follow the number of classic challenges solved and the share of all of them:

| Level | Challenges solved | Completion |
|-------|-------------------|------------|
| 🌱 Beginner | 1 or more | any |
| ⚡ Advanced | 10 or more | 30% or more |
| 🎯 Expert | 15 or more | 50% or more |
| 🏆 Master | 20 or more | 65% or more |

To use yours, open `YOUR_USERNAME_badges.md` in this folder, or paste this into your profile README:

```markdown
[![Rust Interview Practice]({RAW}/YOUR_USERNAME.svg)]({REPO_URL})
```
"""


def main() -> int:
    classic = classic_challenges()
    total = len(classic)
    solved: dict[str, int] = defaultdict(int)
    for challenge in classic:
        for user in completed_by(challenge):
            solved[user] += 1
    crate_solved: dict[str, dict[str, int]] = defaultdict(lambda: defaultdict(int))
    for challenge in crate_challenges():
        for user in completed_by(challenge):
            crate_solved[user][challenge.track] += 1

    BADGES.mkdir(exist_ok=True)
    (BADGES / "README.md").write_text(README, encoding="utf-8")
    users = sorted(set(solved) | set(crate_solved), key=str.lower)
    for user in users:
        crates = crate_solved.get(user, {})
        files = {
            f"{user}.svg": card_svg(user, solved[user], total, sum(crates.values()), len(crates)),
            f"{user}_compact.svg": compact_svg(user, solved[user], total),
            f"{user}.json": shields_json(solved[user], total),
            f"{user}_badges.md": badges_markdown(user, solved[user], total),
        }
        for filename, content in files.items():
            (BADGES / filename).write_text(content, encoding="utf-8")
    print(f"Wrote badges for {len(users)} {'developer' if len(users) == 1 else 'developers'}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
