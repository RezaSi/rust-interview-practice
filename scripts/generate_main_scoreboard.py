#!/usr/bin/env python3
"""Rebuilds the two leaderboards in README.md from the challenges' SCOREBOARD.md files.

    python3 scripts/generate_main_scoreboard.py

A challenge counts as solved when a user's solution passes all of its tests.
The classic leaderboard replaces everything from "## 🏆 Top 10 Leaderboard" to
<!-- END_CLASSIC_LEADERBOARD -->, and the crate tracks leaderboard everything
from "## 🚀 Crate Tracks Leaderboard" to <!-- END_CRATE_LEADERBOARD -->.
"""

from __future__ import annotations

import re
import sys
import urllib.request
from collections import defaultdict

from scoreboards import ROOT, classic_challenges, completed_by, crate_challenges

CLASSIC_START = "## 🏆 Top 10 Leaderboard"
CLASSIC_END = "<!-- END_CLASSIC_LEADERBOARD -->"
CRATES_START = "## 🚀 Crate Tracks Leaderboard"
CRATES_END = "<!-- END_CRATE_LEADERBOARD -->"


def load_sponsors() -> set[str]:
    """Usernames from the public GitHub Sponsors page. Empty if it can't be read."""
    try:
        request = urllib.request.Request(
            "https://github.com/sponsors/RezaSi",
            headers={"User-Agent": "rust-interview-practice-scoreboard"},
        )
        with urllib.request.urlopen(request, timeout=10) as response:
            page = response.read().decode("utf-8", errors="replace")
    except Exception:
        return set()
    return {name for name in re.findall(r'alt="@([A-Za-z0-9][A-Za-z0-9-]*)"', page) if name != "RezaSi"}


def medal(rank: int) -> str:
    return {1: "🥇", 2: "🥈", 3: "🥉"}.get(rank, str(rank))


def profile(user: str, sponsors: set[str]) -> str:
    heart = " ❤️" if user in sponsors else ""
    return (
        f'<img src="https://github.com/{user}.png" width="24" height="24" style="border-radius: 50%;">'
        f"<br/>**[{user}](https://github.com/{user})**{heart}"
    )


def classic_level(solved: int) -> str:
    for minimum, name in ((20, "Master"), (15, "Expert"), (10, "Advanced"), (5, "Intermediate")):
        if solved >= minimum:
            return name
    return "Beginner"


def crate_level(solved: int) -> str:
    levels = (
        (15, "🔥 Crate Master"),
        (10, "⭐ Crate Expert"),
        (5, "💪 Crate Advanced"),
        (3, "🚀 Crate Intermediate"),
    )
    for minimum, name in levels:
        if solved >= minimum:
            return name
    return "🌱 Crate Beginner"


def progress_bar(done: int, total: int, length: int = 10) -> str:
    filled = round(done / total * length) if total else 0
    return "🟩" * filled + "⬜" * (length - filled) + f" {round(done / total * 100) if total else 0}%"


def classic_section(sponsors: set[str]) -> str:
    challenges = classic_challenges()
    solved: dict[str, set[int]] = defaultdict(set)
    for challenge in challenges:
        for user in completed_by(challenge):
            solved[user].add(challenge.number)
    ranking = sorted(solved.items(), key=lambda item: (-len(item[1]), item[0].lower()))
    total = len(challenges)

    lines = [
        CLASSIC_START,
        "",
        "Our most accomplished Rust developers, ranked by number of challenges completed:",
        "",
        "> **Note**: The data below is automatically updated by GitHub Actions when challenge scoreboards change.",
        "",
    ]
    if not ranking:
        lines += ["No solutions yet. Solve a challenge and open a pull request to be the first one here.", ""]
    else:
        numbers = [challenge.number for challenge in challenges]
        half = (len(numbers) + 1) // 2
        lines += [
            "| 🏅 | Developer | Solved | Rate | Achievement | Progress |",
            "|:---:|:---:|:---:|:---:|:---:|:---|",
        ]
        for rank, (user, done) in enumerate(ranking[:10], 1):
            marks = ["✅" if number in done else "⬜" for number in numbers]
            progress = "".join(marks[:half]) + "<br/>" + "".join(marks[half:])
            lines.append(
                f"| {medal(rank)} | {profile(user, sponsors)} | **{len(done)}**/{total} "
                f"| **{len(done) / total * 100:.1f}%** | {classic_level(len(done))} | {progress} |"
            )
        lines += [
            "",
            '<div align="center">',
            "",
            "✅ Completed • ⬜ Not Completed",
            "",
            f"*All {total} challenges shown in two rows*",
            "",
            "</div>",
            "",
        ]
        leader, leader_done = ranking[0]
        lines += [
            f"*Updated automatically based on {total} available challenges*",
            "",
            "### Challenge Progress Overview",
            "",
            f"- **Total Challenges Available**: {total}",
            f"- **Active Developers**: {len(ranking)}",
            f"- **Most Challenges Solved**: {len(leader_done)} by {leader}",
            "",
        ]
    lines.append(CLASSIC_END)
    return "\n".join(lines) + "\n"


def crates_section(sponsors: set[str]) -> str:
    challenges = crate_challenges()
    per_crate_total: dict[str, int] = defaultdict(int)
    per_crate: dict[str, dict[str, int]] = defaultdict(lambda: defaultdict(int))
    for challenge in challenges:
        per_crate_total[challenge.track] += 1
        for user in completed_by(challenge):
            per_crate[challenge.track][user] += 1

    overall: dict[str, dict[str, int]] = defaultdict(dict)
    for crate, users in per_crate.items():
        for user, count in users.items():
            overall[user][crate] = count
    ranking = sorted(overall.items(), key=lambda item: (-sum(item[1].values()), item[0].lower()))

    lines = [
        CRATES_START,
        "",
        "Learn the crates Rust services are built on, one practical challenge at a time.",
        "",
        "> **Note**: The data below is automatically updated by GitHub Actions when crate track scoreboards change.",
        "",
    ]
    if not ranking:
        lines += ["No solutions yet.", ""]
    else:
        lines += [
            "| 🏅 | Developer | Total Solved | Crates | Achievement | Challenge Distribution |",
            "|:---:|:---:|:---:|:---:|:---:|:---|",
        ]
        for rank, (user, crates) in enumerate(ranking[:10], 1):
            solved = sum(crates.values())
            distribution = " • ".join(f"**{crate}**: {count}" for crate, count in sorted(crates.items()))
            lines.append(
                f"| {medal(rank)} | {profile(user, sponsors)} | **{solved}** | **{len(crates)}** "
                f"{'crate' if len(crates) == 1 else 'crates'} | {crate_level(solved)} | {distribution} |"
            )
        lines += [
            "",
            '<div align="center">',
            "",
            "🚀 **Crate Tracks** - Learn the crates Rust services are built on",
            "",
            "</div>",
            "",
            "### 📦 Per-Crate Progress",
            "",
        ]
        for crate in sorted(per_crate):
            total = per_crate_total[crate]
            lines += [
                f"#### {crate}",
                "",
                "| Rank | Developer | Completed | Progress |",
                "|:---:|:---:|:---:|:---|",
            ]
            users = sorted(per_crate[crate].items(), key=lambda item: (-item[1], item[0].lower()))
            for rank, (user, count) in enumerate(users, 1):
                lines.append(
                    f"| {medal(rank)} | **[{user}](https://github.com/{user})** "
                    f"| {count}/{total} | {progress_bar(count, total)} |"
                )
            lines.append("")
    lines.append(CRATES_END)
    return "\n".join(lines) + "\n"


def replace_section(text: str, start: str, end: str, section: str) -> str:
    begin = text.find(start)
    finish = text.find(end)
    if begin == -1 or finish == -1 or finish < begin:
        raise ValueError(f"README.md needs both {start!r} and {end!r}, in that order")
    finish = text.index("\n", finish) + 1 if "\n" in text[finish:] else len(text)
    return text[:begin] + section + text[finish:]


def main() -> int:
    sponsors = load_sponsors()
    readme = ROOT / "README.md"
    text = readme.read_text(encoding="utf-8")
    try:
        text = replace_section(text, CLASSIC_START, CLASSIC_END, classic_section(sponsors))
        text = replace_section(text, CRATES_START, CRATES_END, crates_section(sponsors))
    except ValueError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    readme.write_text(text, encoding="utf-8")
    print("README.md leaderboards updated.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
