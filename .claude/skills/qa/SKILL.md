---
name: qa
description: Validate the current change before commit or push - scope the changed files, run the matching gates with honest exit codes, then get a read-only review from the quality-assurance agent.
argument-hint: "[delta]"
disable-model-invocation: true
---

# /qa - validate the current change

## 1. Scope

- Default: everything not yet on `main` - `git diff --stat main...HEAD` plus uncommitted and
  untracked files (`git status --short`). If the repository has no commits yet, the scope is
  the whole tree.
- `delta`: only what is new since the upstream branch (`@{u}`); falls back to the default
  when there is no upstream.
- Nothing in scope -> say exactly that and stop. Never report it as "clean".

## 2. Checks

Run each command on its own and take the exit code from the command itself. Record every
command with its exit code.

| In scope | Run |
|---|---|
| any `.rs` in one crate | `cargo clippy -p <crate> --all-targets -- -D warnings`; `cargo test -p <crate>` |
| a `domain_*` crate | additionally `cargo test -p domain_experiment --test evolution` (does evolution still work?) |
| `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `rustfmt.toml` | the full `./scripts/gate.sh` |
| anything under `.claude/`, `docs/`, `CLAUDE.md`, `README.md`, or a crate added/removed | `cargo test -p arch_tests` |
| `crates/game_app/src/plugins/` or `main.rs` | `cargo run -p game_app -- --screenshot <scratch>.png`, then look at the PNG |
| `.docker/`, `compose.yaml` | `docker compose config -q`; hadolint on the Dockerfile (in Docker) |
| always | `cargo fmt --all -- --check` |

Before a push the whole gate runs anyway (pre-push hook); `/qa` is the faster targeted pass.

## 3. Review

Hand the `quality-assurance` agent: the scope, the diff stat, the base ref, and every check
with its exit code. It reads the diff and reports; it does not edit.

## 4. Report

Verdict first, then three lists, each item with `file:line`:

- **Blockers** - failing checks, new behaviour without tests, broken repository rules,
  determinism violations.
- **Should fix** - convention breaks, unclear names, missing reasons, docs out of date.
- **Notes** - optional polish.

Then: what ran (command -> exit code), and what did not run and why.
