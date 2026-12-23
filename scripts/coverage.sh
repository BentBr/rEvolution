#!/usr/bin/env bash
# Workspace-wide `cargo llvm-cov` wrapper. Single source of truth for what is
# excluded from coverage and for the minimum threshold.
#
# Usage:
#   scripts/coverage.sh profile    # run tests with profiling (no report)
#   scripts/coverage.sh lcov       # emit coverage/rust.lcov
#   scripts/coverage.sh summary    # print the per-file table
#   scripts/coverage.sh check      # fail if line coverage < threshold
#   scripts/coverage.sh all        # profile + lcov + summary + check
#   scripts/coverage.sh threshold  # print the threshold integer

set -euo pipefail
cd "$(dirname "$0")/.."

# Excluded: code that only runs inside a live Bevy App with a window and GPU.
#   - game_app/src/main.rs: process entry point and App assembly
#   - game_app/src/plugins/: systems. Their logic lives in pure helpers that
#     ARE tested in the same files; the system bodies themselves cannot run
#     headless, so counting them would only punish keeping systems thin.
# Everything in domain_* and infra_* is measured without exception.
IGNORE='(/game_app/src/main\.rs$|/game_app/src/plugins/)'

# Minimum line coverage (percent) over everything not ignored.
MIN_LINES=95

case "${1:-help}" in
    profile)   cargo llvm-cov --workspace --no-report --ignore-filename-regex "$IGNORE" ;;
    lcov)      mkdir -p coverage
               cargo llvm-cov report --lcov --output-path coverage/rust.lcov --ignore-filename-regex "$IGNORE" ;;
    summary)   cargo llvm-cov report --summary-only --ignore-filename-regex "$IGNORE" ;;
    check)     cargo llvm-cov report --fail-under-lines "$MIN_LINES" --ignore-filename-regex "$IGNORE" ;;
    all)       "$0" profile; "$0" lcov; "$0" summary; "$0" check ;;
    threshold) echo "$MIN_LINES" ;;
    *)         echo "usage: $0 {profile|lcov|summary|check|all|threshold}" >&2; exit 1 ;;
esac
