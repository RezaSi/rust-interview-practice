#!/usr/bin/env bash
#
# Sets up your submission folder for a challenge.
#
#   ./create_submission.sh 7
#   ./create_submission.sh crates/tokio/challenge-1-spawning-tasks
#
# It copies the starter code to <challenge>/submissions/<username>/solution.rs
# and writes a small Cargo.toml next to it, so `cargo test` and rust-analyzer
# work right inside that folder. The Cargo.toml is gitignored; only
# solution.rs goes into your pull request.

set -euo pipefail

usage() {
    echo "Usage: $0 <challenge-number | path/to/challenge> [github-username]"
    exit 1
}

[ $# -ge 1 ] && [ $# -le 2 ] || usage

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
cd "$repo_root"

if [[ "$1" =~ ^[0-9]+$ ]]; then
    challenge="challenge-$1"
else
    challenge=${1%/}
fi

if [ ! -f "$challenge/Cargo.toml" ] || [ ! -f "$challenge/src/lib.rs" ]; then
    echo "Error: '$challenge' is not a challenge directory."
    exit 1
fi

username=${2:-}
if [ -z "$username" ]; then
    read -r -p "Enter your GitHub username: " username
fi

if [[ ! "$username" =~ ^[A-Za-z0-9][A-Za-z0-9-]*$ ]]; then
    echo "Error: '$username' doesn't look like a GitHub username."
    exit 1
fi

dir="$challenge/submissions/$username"
mkdir -p "$dir"

if [ -f "$dir/solution.rs" ]; then
    echo "'$dir/solution.rs' already exists, leaving it as it is."
else
    cp "$challenge/src/lib.rs" "$dir/solution.rs"
    echo "Copied the starter code to '$dir/solution.rs'."
fi

# Same manifest as the challenge, pointed at your file and the shared tests.
sed -e 's#^path = "src/lib.rs"#path = "solution.rs"#' \
    -e 's#^path = "tests/#path = "../../tests/#' \
    "$challenge/Cargo.toml" > "$dir/Cargo.toml"
printf '\n[workspace]\n' >> "$dir/Cargo.toml"

echo
echo "Next steps:"
echo "  cd $dir"
echo "  cargo test"
echo
echo "Hints are in '$challenge/hints.md' and background reading in '$challenge/learning.md'."
echo "When all tests pass, commit solution.rs, push to your fork and open a pull request."
