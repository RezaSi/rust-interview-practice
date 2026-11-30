#!/usr/bin/env bash
#
# Runs a challenge's tests against one solution file.
#
#   scripts/run_challenge.sh <challenge-dir> [github-username | path/to/solution.rs]
#
# With a username it tests <challenge-dir>/submissions/<username>/solution.rs.
# With no second argument it asks for your username.
#
# Your solution never runs in place. It is copied into a scratch crate under
# target/practice/ together with the challenge's Cargo.toml and tests/, and
# `cargo test` runs there. The scratch crate is reused between runs, so after
# the first build only your code is recompiled.

set -euo pipefail

usage() {
    echo "Usage: $0 <challenge-dir> [github-username | path/to/solution.rs]" >&2
    exit 2
}

[ $# -ge 1 ] && [ $# -le 2 ] || usage

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
challenge_dir=$(cd "$1" 2>/dev/null && pwd) || {
    echo "Error: directory '$1' not found." >&2
    exit 2
}

if [ ! -f "$challenge_dir/Cargo.toml" ] || [ ! -f "$challenge_dir/tests/solution_test.rs" ]; then
    echo "Error: '$1' is not a challenge directory (no Cargo.toml or tests/solution_test.rs)." >&2
    exit 2
fi

target=${2:-}
if [ -z "$target" ]; then
    if [ ! -t 0 ]; then
        echo "Error: pass your GitHub username or a solution file." >&2
        usage
    fi
    read -r -p "Enter your GitHub username: " target
fi

case "$target" in
    *.rs) solution=$target ;;
    *) solution="$challenge_dir/submissions/$target/solution.rs" ;;
esac

if [ ! -f "$solution" ]; then
    echo "Error: solution file '$solution' not found." >&2
    echo "Run ./create_submission.sh from the repository root to set it up." >&2
    exit 1
fi
solution=$(cd "$(dirname "$solution")" && pwd)/$(basename "$solution")

# challenge-7 -> challenge-7, crates/tokio/challenge-1-tasks -> crates-tokio-challenge-1-tasks
rel=${challenge_dir#"$repo_root"/}
work="$repo_root/target/practice/${rel//\//-}"

mkdir -p "$work"
rm -rf "$work/src" "$work/tests"
mkdir "$work/src"
cp "$challenge_dir/Cargo.toml" "$work/Cargo.toml"
cp -R "$challenge_dir/tests" "$work/tests"
cp "$solution" "$work/src/lib.rs"

# The scratch crate lives inside the repo but must not join its workspace.
printf '\n[workspace]\n' >> "$work/Cargo.toml"

# Start from the workspace lock file so every run uses the same dependency
# versions as CI.
if [ -f "$repo_root/Cargo.lock" ] && [ ! -f "$work/Cargo.lock" ]; then
    cp "$repo_root/Cargo.lock" "$work/Cargo.lock"
fi

echo "Testing ${solution#"$repo_root"/}"
cd "$work"
exec cargo test --test solution_test --no-fail-fast
