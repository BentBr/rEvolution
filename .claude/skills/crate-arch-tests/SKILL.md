---
name: crate-arch-tests
description: Use when touching crates/arch_tests or when its tests fail - the crate dependency matrix (RULES), the every-crate-has-a-skill rule, untranslated text in the window, or dangling path references in CLAUDE.md, skills, agents and docs. Symptoms - "must not depend on", "no dependency rule", "crates without a skill file", "dangling path references", "texts of the window outside domain_i18n", adding or removing a crate, renaming a file that docs mention.
paths:
  - "crates/arch_tests/**"
---

# crate-arch-tests (`arch_tests`)

Repository rules as tests. Run with `cargo test -p arch_tests`. A failure names the file and
the broken rule - read it before changing anything.

| File | Responsibility |
|---|---|
| `crates/arch_tests/src/rules.rs` | `RULES`: the dependency matrix; `PURE_EXTERNAL` (`serde`) and `PURE_EXTRA` (`rayon` for the simulation, `toml` for the texts): all a `domain_*` crate may take from outside the workspace (data only). |
| `crates/arch_tests/src/deps.rs` | Reads `cargo metadata`, checks crates against `RULES` and the outside dependencies of the pure crates. |
| `crates/arch_tests/src/purity.rs` | Reads the sources of every `domain_*` crate (test module and comments left out): no `std::fs`/`net`/`process`/`thread`/`time`/`env`, no `HashMap`/`HashSet` (their order is random per start), no platform math (`.sin(`, `f32::sin(`, `.powf(`, `.ln(`, ...; `sqrt` and `mul_add` are exact and allowed). |
| `crates/arch_tests/src/texts.rs` | Reads the sources of `game_app` (test module, comments, lint reasons, byte strings left out; not `cli.rs`, `headless.rs`, `shell/credits.rs`): no string that reads as words (`reads_as_words`: a word with a capital letter, or two words with a space - files, `https://` addresses and `NAMES` pass), and none of `FOREIGN` (`error.to_string()`, `{error}`, `:?}`). |
| `crates/arch_tests/src/refs.rs` | Finds backticked repo paths in markdown, reports missing ones. |
| `crates/arch_tests/tests/repo_rules.rs` | The five tests against the real repository. |

## The rules

1. **Dependency matrix.** Each crate may depend only on the workspace crates in its
   `allowed_internal` list; only crates with `may_use_engine` may depend on `bevy*`. Normal
   dependencies only - dev-dependencies are free. A crate without a rule fails; so does a rule
   for a crate that no longer exists.
2. **Every crate has a skill** at `.claude/skills/crate-<name-with-dashes>/SKILL.md`.
3. **Docs quote only existing paths.** Any backticked token in `CLAUDE.md`, `README.md`,
   `.claude/skills`, `.claude/agents` or `docs` that starts with `crates/`, `docs/`, `scripts/`,
   `.claude/`, `.githooks/`, `.docker/` or `.rusty_dev_tool/` must exist. Tokens with `*`, `<`,
   `{` or spaces are treated as patterns and skipped; a `:line` suffix is stripped.

4. **No untranslated text in the window.** `game_app` holds no words of its own and passes
   on none of a library or the operating system. One word in small letters cannot be told
   from the name of a picture and passes: the reviewer still has to look.

## When a test fails

- *"must not depend on X"* - the dependency is the problem, almost never the rule. Move the
  code to the layer that may have that dependency. Widening `allowed_internal` is a design
  decision: do it deliberately, say why in the commit, and update
  `docs/concept/10-architecture.md`. **Never add an exception just to get green.**
- *"no dependency rule"* - you added a crate: add its `Rule`, its skill, and a row in the
  crate table of `CLAUDE.md`.
- *"texts of the window outside domain_i18n"* - make the words a `Msg` in all ten
  languages; for an error, map it to a `Fault` (or a new named case with its own `Msg`). A
  name that is the same in every language goes into `NAMES`, with a reason in the commit.
- *"dangling path references"* - you renamed or removed a file: fix the document that quotes it.

## Adding a rule

Put the pure check in `src/` with unit tests on synthetic input (see `deps.rs`), then one test
in `tests/repo_rules.rs` that runs it on the real repository with a failure message that says
what to do.
