# rEvolution

An evolution simulator. A population of simple creatures — **Evolies** — is born in a nursery,
each acts out its inherited genome for a fixed lifespan, and when time is up everyone outside
the **refuge** dies. Survivors reproduce with small mutations. Watch a few generations, or
fast-forward ten thousand, and see a random crowd turn into one that all finds its way home.

![The main menu of rEvolution](docs/images/main-menu.png)

Built with Rust and Bevy for macOS and Windows.

- **The design:** [docs/concept](docs/concept/README.md) — vision, glossary, rules, goals,
  achievements, architecture, roadmap.
- **Status:** evolution works end to end, with menus, a setup screen, named saves, a habitat
  creator and texts in ten languages. Evolies inherit four traits - vitality, aggression,
  community, erraticism - spend energy and can kill each other
  ([how](docs/concept/13-predation-plan.md)); crowding is planned
  ([crowding](docs/concept/14-crowding-plan.md));
  the order of work is in the [roadmap](docs/concept/11-roadmap.md).

## Run it

```bash
cargo run -p game_app --release
```

The game opens on the main menu: **New experiment** (choose habitat, seed, founders, capacity,
offspring per survivor, motor genes, lifespan, mutation), **Load experiment**,
**Habitat creator**, **Achievements**, **Settings** (language - ten to choose from, display mode, window size, interface scale, sound
levels, credits).
The version of the game is shown in a corner.

In a running experiment:

| Input | Action |
|---|---|
| Space | pause / resume |
| 1 2 3 4 5 8 9 | speed 1× 3× 5× 10× 20× 50× 100× |
| 6 | fast-forward without drawing: counters only, stops when every Evoly survives |
| 7 | fast-forward a number of generations: type it, Enter starts |
| click an Evoly | its state, current action, whole genome and family line; the cross closes it |
| buttons below the habitat | the same as Space and 1-7 |
| setup screen | rest the pointer on a line for an explanation; click the habitat name for pictures of all habitats |
| Esc | pause menu: resume, save under a name, restart with the same settings, main menu; and for the experiment, from the next generation on: change habitat, next habitat (once this one is mastered), settings, change founders. Restart and main menu ask first when generations would be lost |

In the habitat creator: pick a tool (nursery, refuge, barrier, impediment, tar pit, move, erase) and
drag on the canvas. A valid habitat can be saved and then appears in the experiment setup.
**Load habitat** puts a saved or built-in habitat on the canvas to change it; a built-in one
has to be saved under a name of its own. **Reset** starts over.

Options (`cargo run -p game_app -- --help`). The experiment flags preset the setup screen and
define headless runs:

| Flag | Meaning | Default |
|---|---|---|
| `--habitat <name>` | `open-plain`, `the-mire`, `the-wall`, `chicane`, `the-island`, `the-maze`, `tar-fields`, `the-gauntlet`, `the-labyrinth`, `the-warren`, `the-catacombs`, `the-minotaur` | `the-wall` |
| `--seed <seed>` | up to 10 letters and digits; the same seed replays the same evolution | `0000000001` |
| `--loci <n>` | motor genes per Evoly (degrees of freedom), 1–100 | `4` |
| `--lifespan <secs>` | length of one generation | `20` |
| `--capacity <n>` | carrying capacity: the largest population | `100` |
| `--founders <n>` | size of the first population | `100` |
| `--traits <v,e,c,a>` | how much vitality, erraticism, community and aggression count, each 0–100 % | `100,100,100,100` |
| `--headless <n>` | simulate *n* generations without a window and print the chronicle | — |
| `--until-adapted` | with `--headless`: stop as soon as every Evoly survives; *n* is the limit | off |
| `--save <file>` | with `--headless`: write the experiment as a save the game can load | — |
| `--from <file>` | with `--headless`: found the experiment with the population of that save instead of random genomes | — |
| `--mutation <r,s>` | mutation rate and mutation step, each 0–100 % | `10,5` |
| `--unlocked` | in the window: everything is open for this start (the game otherwise opens step by step) | off |
| `--locale <code>` | `en`, `de`, `fr`, `es`, `it`, `pt`, `nl`, `sv`, `pl` or `uk` | as chosen in the menu |
| `--data-dir <dir>` | folder for saves, habitats, settings and achievements | see below |
| `--start <screen>` | open on `menu`, `setup`, `picker`, `load`, `lab`, `creator`, `habitats`, `achievements`, `settings` or `credits`; `pause`, `overview`, `founders`: over a running experiment; `lose`, `staged`: the questions before unsaved generations are lost and before changed settings are left; `extinct`: the question after an extinction (needs a save); `unsaved`: the creator's question before unsaved changes are left | `menu` |
| `--screenshot <file>` | render a few seconds, save a PNG of the window, exit | — |

```bash
# 10 000 generations on the chicane:
cargo run -p game_app --release -- --headless 10000 --habitat chicane --seed 3
```

Saves, custom habitats, unlocked achievements and the settings are stored in

| System | Folder |
|---|---|
| macOS | `~/.rEvolution` |
| Windows | `C:\Users\<name>\Saved Games\rEvolution` |
| Linux | `~/.local/share/rEvolution` |

with `saves/` and `habitats/` inside. The load screen shows the folder in use.
Every save records the game version that wrote it.

## Requirements

- Rust via [rustup](https://rustup.rs). The exact toolchain is pinned in `rust-toolchain.toml`
  and installed automatically on first build.
- **Windows:** the MSVC toolchain (Visual Studio Build Tools with "Desktop development with
  C++"). Then `cargo run -p game_app --release` as on macOS.
- For the checks: `cargo install cargo-machete cargo-llvm-cov`.
- Without a local Rust toolchain the checks (not the game window) run in Docker:
  `docker compose run --rm rust ./scripts/gate.sh`.

## Develop

The repository uses git's **SHA-256** object format; clone it with a current git.

```bash
git config core.hooksPath .githooks   # once per clone: commit-msg + pre-push hooks
./scripts/gate.sh                     # everything that must be green
```

| Command | `rdt` alias | What it does |
|---|---|---|
| `cargo run -p game_app` | `rdt run` | run the game |
| `cargo run -p game_app --release` | `rdt run-release` | run optimized |
| `cargo run -p game_app --release -- --headless 1000` | `rdt headless` | fast-forward on the command line |
| `./scripts/gate.sh` | `rdt gate` | fmt check, clippy, tests, unused deps, file size |
| `./scripts/gate.sh quick` | `rdt lint` | fmt check + clippy |
| `cargo fmt --all` | `rdt fmt` | format |
| `cargo test --workspace --all-targets` | `rdt test` | all unit and integration tests |
| `cargo test -p arch_tests` | `rdt test-arch` | repository rules only |
| `./scripts/coverage.sh all` | `rdt coverage` | coverage report with threshold |
| `docker compose run --rm rust ./scripts/gate.sh` | `rdt docker-gate` | the gate inside Docker |
| `./scripts/bundle-macos.sh` | `rdt bundle-mac` | macOS: build `target/bundle/rEvolution.app` with the app icon |

| Script | Purpose |
|---|---|
| `scripts/gate.sh` | the quality gate: run locally and by CI on macOS and Windows |
| `scripts/coverage.sh` | `cargo llvm-cov` wrapper: exclusions and threshold in one place |
| `scripts/check-file-size.sh` | source files: soft 300 / hard 500 lines |

### Layout

```
crates/
  domain_math  domain_prng  domain_genetics  domain_habitat      pure rules of the game:
  domain_simulation  domain_selection  domain_chronicle          no engine, no I/O,
  domain_achievements  domain_census  domain_experiment          deterministic
  domain_ancestry  domain_opening
  domain_i18n                                                    texts, ten languages   
  infra_persistence                                              saves, habitats, settings
  infra_store                                                    the store: none, or Steam (feature steam)
  game_app                                                       Bevy window, menus, HUD, CLI
  arch_tests                                                     repository rules as tests
docs/concept/                                                    the design
docs/design/                                                     the look, and how to build it in Bevy
assets/                                                          pictures, fonts and music
packaging/                                                       app icons, Steam pictures
.claude/                                                         skills and agents for Claude Code
```

Which crate may depend on which is enforced by `crates/arch_tests`; the reasoning is in
[docs/concept/10-architecture.md](docs/concept/10-architecture.md).

### Standards

Very strict by design: clippy `pedantic` and `nursery` at deny, no `unwrap`/`expect`/`panic`/
indexing/`as` outside tests, `#[allow]` itself forbidden, every assertion with a message,
tests with every change. Commit subjects follow Conventional Commits; versions and the
changelog are derived from them by release-please (`release-please-config.json`).

## Licence and credits

rEvolution is published under the [Business Source License 1.1](LICENSE): free for
personal, non-commercial use; each release becomes Apache 2.0 four years after it came out.
Everything the game is built with - Rust, Bevy, the crates, the fonts, the graphics and the
tools - is credited in [CREDITS.md](CREDITS.md) and in the game under Settings -> Credits.
