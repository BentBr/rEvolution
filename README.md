# rEvolution

An evolution simulator. A population of simple creatures — **Evolies** — is born in a nursery,
each acts out its inherited genome for a fixed lifespan, and when time is up everyone outside
the **refuge** dies. Survivors reproduce with small mutations. Watch a few generations, or
fast-forward ten thousand, and see a random crowd turn into one that all finds its way home.

Built with Rust and Bevy for macOS and Windows.

- **The design:** [docs/concept](docs/concept/README.md) — vision, glossary, rules, goals,
  achievements, architecture, roadmap.
- **Status:** foundation milestone (M0). Evolution works end to end; predation, background
  fast-forward, menus and charts are on the [roadmap](docs/concept/11-roadmap.md).

## Run it

```bash
cargo run -p game_app --release
```

| Key | Action |
|---|---|
| Space | pause / resume |
| 1 2 3 4 5 | speed 1× 3× 5× 10× 20× |

Options (`cargo run -p game_app -- --help`):

| Flag | Meaning | Default |
|---|---|---|
| `--habitat <name>` | `open-plain`, `the-wall`, `chicane` | `the-wall` |
| `--seed <n>` | random seed; the same seed replays the same evolution | `1` |
| `--loci <n>` | motor genes per Evoly (degrees of freedom), 1–16 | `4` |
| `--lifespan <secs>` | length of one generation | `20` |
| `--capacity <n>` | carrying capacity: the largest population | `1000` |
| `--founders <n>` | size of the first population | `100` |
| `--headless <n>` | simulate *n* generations without a window and print the chronicle | — |
| `--save <file>` | with `--headless`: write chronicle and achievements as JSON | — |
| `--screenshot <file>` | render a few seconds, save a PNG of the window, exit | — |

```bash
# 10 000 generations on the chicane, about half a minute:
cargo run -p game_app --release -- --headless 10000 --habitat chicane --seed 3
```

## Requirements

- Rust via [rustup](https://rustup.rs). The exact toolchain is pinned in `rust-toolchain.toml`
  and installed automatically on first build.
- **Windows:** the MSVC toolchain (Visual Studio Build Tools with "Desktop development with
  C++"). Then `cargo run -p game_app --release` as on macOS.
- For the checks: `cargo install cargo-machete cargo-llvm-cov`.
- Without a local Rust toolchain the checks (not the game window) run in Docker:
  `docker compose run --rm rust ./scripts/gate.sh`.

## Develop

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

| Script | Purpose |
|---|---|
| `scripts/gate.sh` | the local quality gate (there is no CI yet) |
| `scripts/coverage.sh` | `cargo llvm-cov` wrapper: exclusions and threshold in one place |
| `scripts/check-file-size.sh` | source files: soft 300 / hard 500 lines |

### Layout

```
crates/
  domain_math  domain_prng  domain_genetics  domain_habitat      pure rules of the game:
  domain_simulation  domain_selection  domain_chronicle          no engine, no I/O,
  domain_achievements  domain_experiment                         deterministic
  infra_persistence                                              save / load
  game_app                                                       Bevy window, HUD, CLI
  arch_tests                                                     repository rules as tests
docs/concept/                                                    the design
.claude/                                                         skills and agents for Claude Code
```

Which crate may depend on which is enforced by `crates/arch_tests`; the reasoning is in
[docs/concept/10-architecture.md](docs/concept/10-architecture.md).

### Standards

Very strict by design: clippy `pedantic` and `nursery` at deny, no `unwrap`/`expect`/`panic`/
indexing/`as` outside tests, `#[allow]` itself forbidden, every assertion with a message,
tests with every change. Commit subjects follow Conventional Commits.
