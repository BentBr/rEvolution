---
name: git
description: Git conventions for rEvolution - Conventional Commits with the type and scope tables, what belongs in one commit, the commit-msg and pre-push hooks, branch names, release-please versioning, and the pre-commit QA pass. Use before every commit, when choosing a commit type or scope, when a hook rejects something, or when preparing a release.
---

# Git conventions

## Conventional Commits

Format: `<type>(<scope>): <subject>` - the scope is optional, the subject is imperative,
lower-case, without a full stop, at most 72 characters. `.githooks/commit-msg` rejects
anything else.

| What changed | Type | Shows in the changelog |
|---|---|---|
| New capability for the player or a new rule of the game | `feat` | yes, bumps minor |
| A bug fixed | `fix` | yes, bumps patch |
| Faster, same behaviour | `perf` | yes |
| Restructured, same behaviour | `refactor` | no |
| Tests only | `test` | no |
| Docs, concept, skills, agents only | `docs` | no |
| Formatting only | `style` | no |
| Dependencies, toolchain, Cargo manifests | `build` | no |
| Hooks, gate scripts, CI | `ci` | no |
| Anything else that is maintenance | `chore` | no |

Breaking change (old save files no longer load, a seed replays differently): add `!` after
the type or scope - `feat(prng)!: ...` - and say in the body what breaks.

### Scopes

The scope is the crate without its prefix, or an area:

`math`, `prng`, `genetics`, `habitat`, `simulation`, `selection`, `chronicle`,
`achievements`, `census`, `opening`, `ancestry`, `experiment`, `i18n`, `persistence`, `app`,
`arch`, `concept`, `claude`,
`deps`, `release`.

Several crates for one purpose: use the one that carries the change, or no scope.

### Examples

```
feat(habitat): add impediment zones that slow evolies down
fix(simulation): keep arrival tick when an evoly re-enters the refuge
feat(prng)!: switch bell sampling to eight uniforms
test(selection): cover brood sizes above carrying capacity
docs(concept): plan predation rules
build(deps): bump bevy to 0.20.2
```

### Body

Only when the subject is not enough. Say **why**; the diff shows what. Mention:

- a changed random stream ("seeds replay differently from this commit on"),
- a save-format change,
- a removed test, and which of the two allowed reasons applies (removed together with the
  behaviour it covered / replaced by an equivalent or broader check).

**No `Co-Authored-By`, no "Generated with", no AI attribution of any kind.**

## One commit, one purpose

- A behaviour change travels with its tests and its concept/skill update in the same commit.
- A dependency change travels with its `Cargo.lock` change.
- Pure formatting or renames go in their own commit, before the change that needs them.
- Do not mix a refactor with a behaviour change.

## Before every commit

1. The checks for what changed are green: the tests of the touched crates, `./scripts/gate.sh
   quick` (fmt + clippy), and `cargo test -p arch_tests` for docs. The whole gate runs in the
   pre-push hook and in CI.
2. Read the full staged diff: bugs, leftover debug code, commented-out code.
3. Check the staged diff for secrets (keys, tokens, passwords, `.env` content). If one is
   found: stop, do not commit.
4. Stage files explicitly; no `git add -A` without having looked at `git status`.

Commit or push only when asked to. Never `--no-verify`, never force-push.

## Hooks

Enabled once per clone with `git config core.hooksPath .githooks`.

| Hook | Does |
|---|---|
| `.githooks/commit-msg` | Enforces the Conventional Commits subject. |
| `.githooks/pre-push` | Runs `scripts/gate.sh` (fmt, clippy, tests, machete, file size). |

A failing hook is a finding. Fix the cause; the hooks are never bypassed.

## Object format: SHA-256

The repository was created with `git init --object-format=sha256`, and so was its GitHub
remote. Consequences:

- Commit ids are 64 hex characters; abbreviations work as usual.
- A SHA-1 repository cannot push to or fetch from it. Never re-create the repository with a
  plain `git init`; clone it, or use `git init --object-format=sha256`.
- `git rev-parse --show-object-format` must print `sha256`.
- Tools that embed their own git (older clients, some CI actions) may not support it yet:
  check before adding one, release-please included.

## Branches

`main` is the default branch, and for now work happens directly on it (decided 2026-12-23):
GitHub provides no macOS runners for this repository at the moment, so a pull request can
never show a green pipeline. The pre-push hook runs the full gate on the Mac; the Windows
job still runs on every push to `main` - look at it afterwards (`gh run list`).

When macOS runners are available again: `type/kebab-name` branches
(`feat/habitat-creator`, `fix/refuge-overshoot`) and pull requests.

## CI

`.github/workflows/ci.yml` runs `scripts/gate.sh` on `macos-latest` and `windows-latest` for
every pull request and every push to `main`. The macOS job currently
gets no runner and is cancelled by GitHub; the Windows job runs. A red job is fixed, never
bypassed.

- Actions are pinned to a commit id, with the version as a comment. Bump both together.
- The toolchain comes from `rust-toolchain.toml`; the workflow names no version.
- After changing the workflow: `actionlint` and `yamllint` (both run from their Docker images).

## Versioning and releases

- One version for the whole workspace: `[workspace.package] version` in the root `Cargo.toml`,
  marked `# x-release-please-version`. Never edit it by hand.
- release-please (config: `release-please-config.json`, state: `.release-please-manifest.json`)
  derives the next version and `CHANGELOG.md` from the commit types above - which is why the
  types have to be right.
- Save files record the version that wrote them (see the `crate-infra-persistence` skill), so
  a release that changes the save format must be a breaking-change commit.
- The release-please GitHub workflow is not set up yet; the config is in place so the
  workflow only has to be added.
