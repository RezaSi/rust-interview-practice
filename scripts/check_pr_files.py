#!/usr/bin/env python3
"""Checks that a pull request only changes its author's own solution files.

    python3 scripts/check_pr_files.py BASE HEAD AUTHOR [--approved]

A solution pull request may only add or change
<challenge>/submissions/<AUTHOR>/solution.rs (the username is matched without
regard to case). Changing anyone else's submission fails the check. Changing
anything else needs a maintainer: they add the manual-approval-granted label,
which this script receives as --approved.

Exits 1 when the pull request can't be accepted as it is. When GITHUB_OUTPUT
is set, also writes for the workflow:

    challenges       JSON list of challenges whose solution the author changed
    needs_approval   "true" if files outside submissions changed and --approved wasn't given
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

from scoreboards import ROOT, find_challenge

SUBMISSION = re.compile(r"^(challenge-\d+|crates/[^/]+/challenge-[^/]+)/submissions/([^/]+)/(.+)$")


def changed_files(base: str, head: str) -> list[tuple[str, str]]:
    """(status, path) for every file changed between the merge base and head."""
    output = subprocess.run(
        ["git", "diff", "--name-status", "--no-renames", f"{base}...{head}"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    files = []
    for line in output.splitlines():
        status, _, path = line.partition("\t")
        files.append((status, path))
    return files


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("base")
    parser.add_argument("head")
    parser.add_argument("author")
    parser.add_argument("--approved", action="store_true")
    args = parser.parse_args()
    author = args.author.lower()

    to_test: set[str] = set()
    others: list[str] = []
    outside: list[str] = []
    for status, path in changed_files(args.base, args.head):
        match = SUBMISSION.match(path)
        if not match:
            outside.append(path)
            continue
        challenge, user, file = match.groups()
        if user.lower() != author:
            others.append(path)
        elif file != "solution.rs":
            outside.append(path)
        elif status != "D" and find_challenge(challenge):
            to_test.add(challenge)

    ok = True
    if others:
        print(f"These files belong to other people's submissions; {args.author} can't change them:")
        for path in others:
            print(f"  {path}")
        ok = args.approved
    needs_approval = bool(outside) and not args.approved
    if outside:
        print("These files aren't a solution.rs in your own submission folder:")
        for path in outside:
            print(f"  {path}")
        if needs_approval:
            print("A maintainer has to review them and add the manual-approval-granted label.")
            ok = False
    if to_test:
        print("Solutions to test: " + ", ".join(sorted(to_test)))
    elif ok:
        print("No solutions to test.")

    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as out:
            out.write(f"challenges={json.dumps(sorted(to_test))}\n")
            out.write(f"needs_approval={'true' if needs_approval else 'false'}\n")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
