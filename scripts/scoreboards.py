"""Finding challenges and reading the SCOREBOARD.md files that CI keeps up to date.

Shared by update_scoreboards.py, generate_main_scoreboard.py and
generate_contributor_badges.py. Standard library only.
"""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path
from typing import Optional

ROOT = Path(__file__).resolve().parent.parent
REPO = "RezaSi/rust-interview-practice"
REPO_URL = f"https://github.com/{REPO}"

# A scoreboard row: | username | passed | total |
ROW = re.compile(r"^\|\s*([A-Za-z0-9][A-Za-z0-9-]*)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*$")
TITLE = re.compile(r'^title\s*=\s*"(.*)"\s*$', re.MULTILINE)


@dataclass(frozen=True)
class Challenge:
    path: Path
    # The crate for a crate-track challenge, None for a classic one.
    track: Optional[str]
    number: int

    @property
    def name(self) -> str:
        return self.path.name

    @property
    def display_name(self) -> str:
        """The name a scoreboard's title uses: challenge-7, or tokio challenge-1-spawning-tasks."""
        return f"{self.track} {self.name}" if self.track else self.name

    @property
    def relative(self) -> str:
        return self.path.relative_to(ROOT).as_posix()

    @property
    def title(self) -> str:
        cargo_toml = self.path / "Cargo.toml"
        if cargo_toml.is_file():
            match = TITLE.search(cargo_toml.read_text(encoding="utf-8"))
            if match:
                return match.group(1)
        return self.name


def _number(directory: Path) -> int:
    match = re.match(r"challenge-(\d+)", directory.name)
    return int(match.group(1)) if match else 0


def _is_challenge(directory: Path) -> bool:
    return directory.is_dir() and (directory / "tests" / "solution_test.rs").is_file()


def classic_challenges() -> list[Challenge]:
    found = [d for d in ROOT.glob("challenge-*") if _is_challenge(d)]
    return [Challenge(d, None, _number(d)) for d in sorted(found, key=_number)]


def crate_challenges() -> list[Challenge]:
    found = [d for d in ROOT.glob("crates/*/challenge-*") if _is_challenge(d)]
    found.sort(key=lambda d: (d.parent.name, _number(d)))
    return [Challenge(d, d.parent.name, _number(d)) for d in found]


def all_challenges() -> list[Challenge]:
    return classic_challenges() + crate_challenges()


def find_challenge(path: str) -> Optional[Challenge]:
    """The challenge at a path like "challenge-7" or "crates/tokio/challenge-1-tasks"."""
    for challenge in all_challenges():
        if challenge.relative == path.strip().rstrip("/"):
            return challenge
    return None


def read_scoreboard(path: Path) -> list[tuple[str, int, int]]:
    """The (username, passed, total) rows of a SCOREBOARD.md file."""
    if not path.is_file():
        return []
    rows = []
    for line in path.read_text(encoding="utf-8").splitlines():
        match = ROW.match(line.strip())
        if match:
            rows.append((match.group(1), int(match.group(2)), int(match.group(3))))
    return rows


def completed_by(challenge: Challenge) -> set[str]:
    """Users whose solution passes every test of the challenge."""
    return {
        user
        for user, passed, total in read_scoreboard(challenge.path / "SCOREBOARD.md")
        if total > 0 and passed == total
    }


def write_scoreboard(challenge: Challenge, rows: list[tuple[str, int, int]]) -> None:
    """Writes SCOREBOARD.md, best first, then by username."""
    rows = sorted(rows, key=lambda row: (-row[1], row[0].lower()))
    lines = [
        f"# Scoreboard for {challenge.display_name}",
        "| Username   | Passed Tests | Total Tests |",
        "|------------|--------------|-------------|",
    ]
    lines += [f"| {user} | {passed} | {total} |" for user, passed, total in rows]
    (challenge.path / "SCOREBOARD.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
