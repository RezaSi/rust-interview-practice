#!/usr/bin/env bash
# Runs this challenge's tests against submissions/<your-username>/solution.rs.
# Usage: ./run_tests.sh [github-username]
exec "$(dirname "$0")/../../../scripts/run_challenge.sh" "$(dirname "$0")" "$@"
