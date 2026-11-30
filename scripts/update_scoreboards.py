#!/usr/bin/env python3
"""Re-tests every submission of some challenges and rewrites their SCOREBOARD.md.

    python3 scripts/update_scoreboards.py challenge-7 crates/tokio/challenge-1-spawning-tasks
    python3 scripts/update_scoreboards.py --all

A submission scores the number of the challenge's tests that pass; one that
doesn't compile scores 0. This runs submitted code: CI runs it in a job without
write access to the repository.
"""

from __future__ import annotations

import argparse
import os
import re
import signal
import subprocess
import sys
from typing import Optional

from scoreboards import ROOT, Challenge, all_challenges, find_challenge, write_scoreboard

RUN_CHALLENGE = ROOT / "scripts" / "run_challenge.sh"
TIMEOUT_SECONDS = 600
RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", re.MULTILINE)
PASSED = re.compile(r"^test \S+ \.\.\. ok$", re.MULTILINE)


def run_tests(challenge: Challenge, solution: str) -> str:
    """Runs the challenge's tests against a solution file and returns the output."""
    # A new session, so that a timeout can stop the test binary cargo started too.
    process = subprocess.Popen(
        [str(RUN_CHALLENGE), str(challenge.path), solution],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        stdin=subprocess.DEVNULL,
        start_new_session=True,
    )
    try:
        output, _ = process.communicate(timeout=TIMEOUT_SECONDS)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        output, _ = process.communicate()
        output += f"\nStopped after {TIMEOUT_SECONDS} seconds.\n".encode()
    return output.decode("utf-8", errors="replace")


def count_tests(output: str) -> Optional[int]:
    match = RESULT.search(output)
    return sum(int(n) for n in match.groups()) if match else None


def update(challenge: Challenge) -> list[tuple[str, int, int]]:
    submissions = sorted((challenge.path / "submissions").glob("*/solution.rs"))
    total_from_starter: Optional[int] = None
    rows = []
    for solution in submissions:
        user = solution.parent.name
        output = run_tests(challenge, str(solution))
        passed = len(PASSED.findall(output))
        total = count_tests(output)
        if total is None:
            # It didn't compile, or the test binary crashed: take the number of
            # tests from the starter code, which always compiles.
            if total_from_starter is None:
                starter = run_tests(challenge, str(challenge.path / "src" / "lib.rs"))
                total_from_starter = count_tests(starter) or 0
            total = total_from_starter
        print(f"  {user}: {passed}/{total}")
        rows.append((user, passed, total))
    write_scoreboard(challenge, rows)
    return rows


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("challenges", nargs="*", help="challenge directories, relative to the repository root")
    parser.add_argument("--all", action="store_true", help="every challenge in the repository")
    args = parser.parse_args()

    if args.all:
        challenges = all_challenges()
    else:
        challenges = []
        for path in args.challenges:
            challenge = find_challenge(path)
            if challenge is None:
                print(f"error: {path} is not a challenge directory", file=sys.stderr)
                return 2
            challenges.append(challenge)
    if not challenges:
        print("No challenges to update.")
        return 0

    for challenge in challenges:
        print(f"{challenge.relative}:")
        rows = update(challenge)
        if not rows:
            print("  no submissions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
