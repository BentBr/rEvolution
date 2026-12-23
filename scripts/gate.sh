#!/usr/bin/env bash
# The quality gate: everything that must be green before a push and a merge.
# Used by `rdt gate`, the pre-push hook and CI (.github/workflows/ci.yml), so
# all three check exactly the same thing.
#
# Usage:
#   scripts/gate.sh          # fmt + clippy + tests + machete + file size
#   scripts/gate.sh quick    # fmt + clippy only

set -euo pipefail
cd "$(dirname "$0")/.."

step() { echo; echo "==> $*"; }

step "rustfmt"
cargo fmt --all -- --check

# Lint levels live in [workspace.lints] in Cargo.toml (pedantic + nursery at
# deny). Do NOT add -D clippy::pedantic / -D clippy::nursery here: command-line
# flags override the table and would re-enable the one lint it switches off.
step "clippy"
cargo clippy --workspace --all-targets --all-features -- -D warnings

if [ "${1:-}" = "quick" ]; then
    exit 0
fi

step "tests"
cargo test --workspace --all-targets

step "unused dependencies"
cargo machete

step "file size"
./scripts/check-file-size.sh
