# rEvolution

An evolution simulator: a population of **Evolies** lives through generation after generation
in a habitat; whoever is in the **refuge** when the lifespan ends survives and reproduces with
small mutations. Rust workspace, Bevy 0.20 desktop app (macOS + Windows). Start with the
`project-concepts` skill; the full design is in `docs/concept/README.md`.

## Running things

```bash
cargo run -p game_app                                # the game (window, opens on the main menu)
cargo run -p game_app -- --help                      # all flags
cargo run -p game_app --release -- --headless 1000   # no window: fast-forward, print the chronicle
cargo run -p game_app -- --start lab --screenshot /tmp/shot.png  # render ~5 s, save a PNG, exit
cargo run -p game_app -- --unlocked --start picker               # everything open, whatever was reached
cargo run -p game_app -- --achievement-table                     # the achievements as a store lists them
./scripts/package-steam.sh                                       # the build for Steam into target/steam (rdt package-steam)
cargo test -p <crate>                                # one crate
./scripts/gate.sh                                    # the full gate (rdt gate)
./scripts/gate.sh quick                              # fmt + clippy only (rdt lint)
./scripts/coverage.sh all                            # coverage with threshold (rdt coverage)
```

- `rdt` is the task runner; commands are defined in `.rusty_dev_tool/config.toml`.
- Local `cargo` only on machines IT marked as Rust developer machines (org policy). Everywhere
  else the checks run in Docker: `docker compose run --rm rust ./scripts/gate.sh`. The game
  window itself needs a native build.
- The game is one file: `assets/` is compiled into the binary. A changed picture, font or
  track shows after the next build. Music needs Bevy's `bevy_audio` and `vorbis` features;
  every track is Ogg Vorbis.
- The window never exits on its own. To check rendering non-interactively use `--screenshot`
  and read the PNG; OS screen capture is usually blocked.
- Judge performance only with `--release`.

## Gates

- **`scripts/gate.sh` is the gate** - fmt check, clippy, all tests, `cargo machete`, file
  size. The pre-push hook runs it locally; CI (`.github/workflows/ci.yml`) runs the same
  script on macOS and Windows for every pull request and every push to `main` - but the
  macOS job currently gets no runner, so the local gate on a Mac plus the Windows job are
  what count. Never `--no-verify`.
- Clippy: `cargo clippy --workspace --all-targets --all-features -- -D warnings`. Lint levels
  live in `[workspace.lints]` in `Cargo.toml`; do not add `-D clippy::pedantic`/`nursery` on
  the command line (it would override that table).
- Honest exit codes: never `cmd | tail && echo OK`. Capture `rc=$?` right after the command.
- `cargo test -p arch_tests` enforces the repository rules below. Its failure message names
  the file and the rule.

## Workspace

| Crate | Role |
|---|---|
| `domain_math` | Vec2, Rect, the one integer-to-float door (pure) |
| `domain_prng` | seeded, platform-independent random stream (pure) |
| `domain_genetics` | alleles, genes, genomes, mutation (pure) |
| `domain_habitat` | bounds, nursery, refuge, barriers, impediments, movement, presets, creator draft (pure) |
| `domain_simulation` | one generation tick by tick, energy, fights, the cull (pure) |
| `domain_selection` | survivors -> next population (pure) |
| `domain_chronicle` | per-generation records, long-run measurements (pure) |
| `domain_achievements` | achievement ids and unlock rules (pure) |
| `domain_census` | average and range of traits in a group of genomes (pure) |
| `domain_opening` | what of the game is open to a player, step by step (pure) |
| `domain_ancestry` | where an Evoly comes from: a note per Evoly, an optional family tree (pure) |
| `domain_i18n` | every text of the window, in ten languages (pure) |
| `domain_experiment` | settings and the generation loop (pure) |
| `infra_persistence` | versioned saves, custom habitats (also to and from others), settings (I/O, no engine) |
| `infra_store` | the store the game is sold in, as the game sees it: none, or Steam with the feature `steam` (I/O, no engine) |
| `game_app` | Bevy: window, menus, playback, HUD, habitat creator, CLI, headless |
| `arch_tests` | repository rules as tests |

Package name == directory name. Every function of the game is its own crate: something
genuinely new gets a new crate, a rule in `crates/arch_tests/src/rules.rs` and a `crate-*`
skill - not a new module somewhere convenient.

## Code rules

- **Strict lints, workspace-wide.** Clippy `pedantic` + `nursery` at deny, plus: no
  `unwrap`/`expect`/`panic`/`todo`/indexing/`as`/unchecked integer arithmetic/`println!`
  outside tests; `unsafe` forbidden. Test allowances live in `clippy.toml`.
- **Suppress only with `#[expect(lint, reason = "...")]`** - `#[allow]` is denied. Fix the code
  first.
- **Determinism.** Same seed + settings = identical history on every machine. In `domain_*`:
  no platform math functions (`sin`, `cos`, `ln`, `powf`, `hypot`), no clock, no environment,
  no files or threads, no `HashMap`/`HashSet`,
  randomness only through a passed-in `domain_prng::Prng`. Changing the number or order of
  random draws changes every seed's history - do it knowingly and say so.
- **No faked evolution.** Survival is binary. Never add a hidden fitness score, goal-directed
  mutation or a "closest ones survive" rule. A habitat nobody adapts to is a finding to report.
- **Crate boundaries** are in `crates/arch_tests/src/rules.rs`: `domain_*` is pure, only
  `game_app` touches Bevy. A `domain_*` crate takes only `serde` from outside (`rayon` for
  the simulation, `toml` for the texts), and `crates/arch_tests/src/purity.rs` reads its
  sources for what the determinism rule forbids. Change a rule deliberately with a reason - never add an exception
  to get green.
- **Bevy systems stay thin.** Logic goes into the pure modules of `game_app` (`lab.rs`,
  `shell/`, `texts.rs`, `session.rs`) or a tested helper beside the system.
  Simulation ticks run in `FixedUpdate`, never per frame.
- **Save format.** Saves and achievements are binary (`.revo`); a save holds the whole
  `Experiment`: any change to a serialized domain type (a field added, removed, moved,
  retyped) changes the layout. Raise `SAVE_FORMAT` in the same commit (a test pins the
  layout and fails otherwise) and mark the commit breaking; older files are then removed at
  start, not migrated. Custom habitats and settings are JSON with their own format numbers and are kept.
- **No word in the window that is not translated.** Every text the player reads is a
  `Msg` of `domain_i18n`, in all ten languages; `game_app` holds no words of its own
  (`crates/arch_tests/src/texts.rs` reads its sources). Never pass on what a library or
  the operating system says (`error.to_string()`): name the failure
  (`crates/game_app/src/shell/fault.rs`). Only the command line and the credits' names
  are exempt.
- **Every way a habitat enters the game goes through `Habitat::validate`.**
- **Tests with every change**: main path plus important boundary and error cases; a bug fix
  gets a test that fails without it; every assertion carries a message. Never weaken, skip or
  delete a test to get green.
- **Vocabulary** is fixed in `docs/concept/02-glossary.md`: generation (not run), habitat,
  nursery, refuge, cull, locus, allele, vitality/aggression/community/erraticism, compass directions. Fitness
  never means strength.
- File size: source soft 300 / hard 500 lines (test module excluded).
- Paths quoted in backticks in this file, the skills, agents and docs must exist (arch_tests).

## Concept and code move together

`docs/concept/` is the design. Every rule there is marked `[built]`, `[planned Mn]` or
`[open]`. Changing behaviour means changing the concept file and its marker in the same
commit. `[open]` items (`docs/concept/12-open-questions.md`) have to be decided, not assumed: ask,
do not pick silently. Build order: `docs/concept/11-roadmap.md`.

## Known traps

- The game opens step by step (`domain_opening`). A fresh data folder shows a new player's
  game: `--start creator`, `picker`, `load` or `achievements` then stay on the main menu, and
  `--start lab` runs the Open Plain with the seed `TIDEPOOL74`, paused under its first
  callout. Add `--unlocked` to see everything and no callout.

- Bevy 0.20 splits rendering from types: `bevy_sprite_render` and `bevy_ui_render` must be in
  the feature list next to `bevy_sprite` and `bevy_ui`, or the window stays black.
- Bevy 0.20 events are messages (`MessageWriter`/`MessageReader`); `ScalingMode` lives in
  `bevy::camera`. Verify APIs against the 0.20 source, not older examples.
- `clippy::redundant_pub_crate` is switched off on purpose: it contradicts `unreachable_pub`.
- Bevy 0.20 deprecates `Button` and `Interaction`: buttons are hit-tested by hand in
  `crates/game_app/src/plugins/menu.rs`. The default font has no umlauts: use `theme::Fonts`,
  which has no arrow characters - draw a direction as a picture.
- `ExperimentConfig::default()` runs The Wall, not the Open Plain: a test about the first
  habitat names it.
- A lifespan too short to cross the habitat makes every generation extinct - check a test
  fixture's lifespan before blaming the code (crossing needs about 7 s at full thrust).
- The repository uses git's SHA-256 object format; a fresh clone needs a git that supports it.
- A free-standing refuge kills "run east forever" Evolies (they overshoot). The starter
  habitats' refuges reach the east edge deliberately.
- rustfmt reflows long lines: after `cargo fmt`, re-read a file before a text-exact edit.
- Check a screen only with `--data-dir` on a scratch folder, never on the player's own
  files. Only the bundle (`rdt app`) has the icon; the bare binary opens a terminal on macOS.
- A release build on Windows has no console (`windows_subsystem` in `main.rs`): it prints
  `--headless` and `--help` only into a file or a pipe. A debug build keeps the console.
- `Settings` is `#[serde(default)]` as a whole (a missing field takes
  `Settings::default()`); `#[serde(default)]` on one field takes the type's default instead
  - how `language_from_system` is true on a first start and false in an older file.

## Working agreements

- A manual edit to a file is deliberate. It must not be reverted - ask first.
- Conventional Commits (`type(scope): subject`, enforced by `.githooks/commit-msg`); details
  in the `git` skill. No `Co-Authored-By` or other AI attribution in commits or PRs.
- Never commit or push unless asked. Leave changes in the working tree for review.
- Work happens directly on `main` for now: GitHub has no macOS runners for this repository,
  so the pipeline cannot go green. The pre-push gate is what protects `main`; see the `git`
  skill.
- Be precise and brief. Lead with the result; say what you did, did not do, or are unsure of.
- Use the latest stable dependencies; after a major bump verify APIs instead of trusting old
  examples.
- Before declaring a substantive job done, run the `skill-maintainer` skill.

## Delegating to subagents

- One editing target per agent; say explicitly "no Co-Authored-By trailers".
- Verify every claim against the real gate, not against the agent's summary.
- Findings go in the agent's final message - no report files.

## Skills and agents

- `project-concepts` - the game in one page, vocabulary, which crate owns what.
- `rust-foundations` - lint regime, determinism contract, test rules, gate.
- `crate-<name>` - one per crate (`crate-domain-genetics`, `crate-game-app`, ...): files,
  invariants, how to extend it.
- `git` - Conventional Commits, scopes, hooks, release-please versioning.
- `game-graphics` - colours, fonts, widgets, layouts, panels, assets; how to check a screen.
- `credits` - every crate, font, picture, sound and tool is credited in `CREDITS.md` and in
  the game; use it whenever one is added.
- `skill-maintainer` - keep all of this in sync; run at the end of a job.
- `/qa` (user-invoked) - scope the change, run targeted gates, read-only review.
- Agents: `crate-developer` (domain/infra work), `bevy-debugger` (runtime/rendering),
  `quality-assurance` (read-only reviewer for `/qa`).
