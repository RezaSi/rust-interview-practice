#!/usr/bin/env python3
"""Copies re-generated SCOREBOARD.md files into the repository, after checking them.

    python3 scripts/apply_scoreboards.py DIRECTORY

DIRECTORY holds scoreboards produced by update_scoreboards.py in another job,
which ran submitted code. This script runs where the repository can be written
to, so it trusts nothing in DIRECTORY: a file is only used if its path is
<challenge>/SCOREBOARD.md for an existing challenge, and only rows naming a
user with a submission in that challenge, with sensible numbers, are kept.
"""

from __future__ import annotations

import sys
from pathlib import Path

from scoreboards import all_challenges, read_scoreboard, write_scoreboard


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    source = Path(sys.argv[1])
    applied = 0
    for challenge in all_challenges():
        candidate = source / challenge.relative / "SCOREBOARD.md"
        if not candidate.is_file() or candidate.is_symlink():
            continue
        submitters = {path.parent.name for path in (challenge.path / "submissions").glob("*/solution.rs")}
        rows = []
        for user, passed, total in read_scoreboard(candidate):
            if user in submitters and 0 <= passed <= total < 10_000:
                rows.append((user, passed, total))
            else:
                print(f"{challenge.relative}: ignoring the row for {user}")
        write_scoreboard(challenge, rows)
        applied += 1
    print(f"Applied {applied} scoreboards.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
