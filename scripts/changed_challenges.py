#!/usr/bin/env python3
"""Lists the challenges whose files changed between two commits.

    python3 scripts/changed_challenges.py BASE HEAD --submissions
    python3 scripts/changed_challenges.py BASE HEAD --definitions

--submissions lists challenges with changed files under submissions/,
--definitions those with any other changed file (tests, starter code, docs).
Prints one challenge directory per line, relative to the repository root.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys

from scoreboards import ROOT, find_challenge

CHALLENGE_FILE = re.compile(r"^(challenge-\d+|crates/[^/]+/challenge-[^/]+)/(.+)$")


def changed_files(base: str, head: str) -> list[str]:
    output = subprocess.run(
        ["git", "diff", "--name-only", base, head],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return [line for line in output.splitlines() if line]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("base")
    parser.add_argument("head")
    kind = parser.add_mutually_exclusive_group(required=True)
    kind.add_argument("--submissions", action="store_true")
    kind.add_argument("--definitions", action="store_true")
    args = parser.parse_args()

    found = set()
    for path in changed_files(args.base, args.head):
        match = CHALLENGE_FILE.match(path)
        if not match:
            continue
        challenge, rest = match.groups()
        if rest.startswith("submissions/") == args.submissions and find_challenge(challenge):
            found.add(challenge)
    for challenge in sorted(found):
        print(challenge)
    return 0


if __name__ == "__main__":
    sys.exit(main())
