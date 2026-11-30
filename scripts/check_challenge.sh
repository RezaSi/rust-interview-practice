#!/usr/bin/env bash
#
# Checks that a challenge is well-formed. CI runs this on every challenge, and
# challenge authors should run it before opening a pull request. You don't
# need it to solve challenges.
#
#   scripts/check_challenge.sh <challenge-dir> [reference-solution.rs]
#
# Without a reference solution it checks the files, formatting and lints, and
# that the starter code compiles but does not pass the tests. With one it also
# checks that the reference passes every test and is clippy-clean.

set -uo pipefail

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "Usage: $0 <challenge-dir> [reference-solution.rs]" >&2
    exit 2
fi

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
dir=$(cd "$1" && pwd) || exit 2
reference=${2:-}
name=${dir#"$repo_root"/}
failures=0

fail() {
    echo "  FAIL: $*"
    failures=$((failures + 1))
}

pass() {
    echo "  ok:   $*"
}

echo "Checking $name"

for f in README.md Cargo.toml src/lib.rs tests/solution_test.rs hints.md learning.md SCOREBOARD.md run_tests.sh; do
    [ -f "$dir/$f" ] || fail "missing $f"
done
[ -x "$dir/run_tests.sh" ] || fail "run_tests.sh is not executable"

manifest="$dir/Cargo.toml"
grep -q '^path = "src/lib.rs"' "$manifest" || fail 'Cargo.toml must set [lib] path = "src/lib.rs"'
grep -q '^path = "tests/solution_test.rs"' "$manifest" || fail 'Cargo.toml must set [[test]] path = "tests/solution_test.rs"'
grep -q '^doctest = false' "$manifest" || fail 'Cargo.toml must set doctest = false'
grep -q '^\[package.metadata.challenge\]' "$manifest" || fail 'Cargo.toml needs a [package.metadata.challenge] table'
grep -q '^title = ' "$manifest" || fail 'challenge metadata needs a title'
grep -Eq '^difficulty = "(Beginner|Intermediate|Advanced)"' "$manifest" ||
    fail 'difficulty must be Beginner, Intermediate or Advanced'
head -1 "$dir/README.md" | grep -q '^\[View the Scoreboard\](SCOREBOARD.md)' ||
    fail 'README.md must start with the scoreboard link'

if cargo fmt --manifest-path "$manifest" --check >/dev/null 2>&1; then
    pass "rustfmt"
else
    fail "not formatted, run: cargo fmt --manifest-path $name/Cargo.toml"
fi

# Cargo's own lints (an unused dependency, say) are warnings even with
# -D warnings, so look at the output as well as the exit status.
if cargo clippy --manifest-path "$manifest" --all-targets -- -D warnings >/tmp/clippy.$$ 2>&1 &&
    ! grep -q '^warning' /tmp/clippy.$$; then
    pass "clippy on starter code and tests"
else
    fail "clippy found problems in the starter code or tests:"
    grep -E -A12 '^(warning|error)' /tmp/clippy.$$ | head -40 | sed 's/^/        /'
fi
rm -f /tmp/clippy.$$

# The starter code has to compile, and it must not already solve the challenge.
output=$(cargo test --manifest-path "$manifest" --test solution_test --no-fail-fast 2>&1)
status=$?
summary=$(echo "$output" | grep -E '^test result:' | tail -1)
if ! echo "$output" | grep -q '^test result:'; then
    fail "starter code or tests don't compile:"
    echo "$output" | grep -E -A8 '^error' | head -40 | sed 's/^/        /'
elif [ $status -eq 0 ]; then
    fail "starter code passes every test, the tests check nothing"
else
    pass "starter code compiles and fails (${summary#test result: })"
fi

if [ -n "$reference" ]; then
    output=$("$repo_root/scripts/run_challenge.sh" "$dir" "$reference" 2>&1)
    status=$?
    summary=$(echo "$output" | grep -E '^test result:' | tail -1)
    if [ $status -eq 0 ]; then
        pass "reference solution passes (${summary#test result: })"
    else
        fail "reference solution fails:"
        echo "$output" | tail -40 | sed 's/^/        /'
    fi

    work="$repo_root/target/practice/${name//\//-}"
    if (cd "$work" && cargo clippy --quiet --all-targets -- -D warnings) 2>/tmp/clippy.$$; then
        pass "clippy on the reference solution"
    else
        fail "clippy found problems in the reference solution:"
        sed 's/^/        /' /tmp/clippy.$$ | head -40
    fi
    rm -f /tmp/clippy.$$

    if rustfmt --edition 2024 --check "$reference" >/dev/null 2>&1; then
        pass "reference solution is formatted"
    else
        fail "reference solution is not formatted (rustfmt --edition 2024 $reference)"
    fi
fi

if [ $failures -eq 0 ]; then
    echo "  all checks passed"
else
    echo "  $failures check(s) failed"
    exit 1
fi
