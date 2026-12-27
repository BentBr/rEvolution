# 10 — Architecture

A Cargo workspace where **every function of the game is its own crate**, the rules of
evolution know nothing about the engine, and the repository enforces that with tests.

## Layers

```
game_app            Bevy: window, menus, HUD, creator, headless CLI   (engine allowed)
   │
infra_persistence   save / load                                       (I/O, no engine)
infra_store         the store the game is sold in: today none         (I/O, no engine)
   │
domain_experiment   consecutive generations of one population         ┐
domain_simulation   one generation, tick by tick                      │
domain_selection    survivors → next generation                       │ pure:
domain_census       average and range of traits in a group            │
domain_opening      what of the game is open, step by step            │
domain_ancestry     where an Evoly comes from: note, family tree      │
domain_i18n         every text, in ten languages                      │
domain_achievements unlock rules                                      │ no engine,
domain_chronicle    records and long-run measurements                 │ no I/O,
domain_habitat      bounds, nursery, refuge, barriers                 │ deterministic
domain_genetics     alleles, genes, genomes, mutation                 │
domain_prng         seeded random stream                              │
domain_math         Vec2, Rect, numeric conversions                   ┘

arch_tests          the rules below, as tests
```

Package name = directory name, so `cargo test -p domain_genetics` works as written.

## Who may depend on whom

The single source of truth is the matrix in `crates/arch_tests/src/rules.rs`. In short:

- `domain_*` crates depend only on lower `domain_*` crates. Never on Bevy, never on `infra_*`.
- `infra_*` crates depend on `domain_*`. Never on Bevy.
- `game_app` is the only crate that may depend on Bevy.
- A new crate without a rule fails the test, as does a rule for a crate that is gone.

Why so strict: the whole value of the game is that evolution is *real and reproducible*. If
simulation code could reach for the engine's clock, a frame-rate hiccup would change history.
Keeping the rules in pure crates also makes them testable in milliseconds and usable from the
headless runner and the fast-forward worker thread without change.

## Determinism contract

Any code in a `domain_*` crate must give the same result for the same inputs on every
machine. Concretely:

- Float math: only `+ − × ÷`, comparisons, `mul_add`, `clamp`, `min`/`max`. No `sin`/`cos`/
  `ln`/`powf`/`hypot` (platform math libraries differ in the last bit).
- Randomness: only through `domain_prng::Prng`, passed in explicitly. Its output is pinned by
  a golden-value test and by the published xoshiro256++ reference vector.
- No wall clock, no environment variables, no files, no thread-dependent ordering, no
  `HashMap` or `HashSet` (their order differs from start to start). Threads are allowed where the result
  cannot depend on them: `domain_simulation` runs independent Evolies on several cores
  (`rayon`), and a test compares that with stepping on one.
- Integer ↔ float conversion goes through `domain_math::ratio` / `count` — the one place an
  `as` cast is allowed.

`clippy.toml` bans `Instant::now`, `SystemTime::now`, `chrono::Local::now` and
`std::env::var` workspace-wide. `arch_tests` reads the sources of every `domain_*` crate
for the rest (`crates/arch_tests/src/purity.rs`: no `std::fs`/`net`/`process`/`thread`/
`time`/`env`, no `HashMap`/`HashSet`, no platform math) and lets a `domain_*` crate take
only `serde` from outside the workspace - `rayon` for the simulation and `toml` for the
texts are the two named exceptions.

## Strictness

Lint levels live in `[workspace.lints]` in the root manifest; every crate inherits them.

- `unsafe_code` is forbidden.
- Clippy `pedantic` and `nursery` are **deny**, plus a measured list of restriction lints:
  no `unwrap` / `expect` / `panic` / `todo` / indexing / `as` / unchecked integer arithmetic /
  `println!` outside tests.
- `#[allow]` itself is denied. A lint that genuinely does not fit is suppressed with
  `#[expect(lint, reason = "…")]` — which becomes an error the moment it stops being needed.
- Tests must give every assertion a message.

Two deliberate departures from the sibling projects, both documented in the manifest:
`float_arithmetic` is not denied (the simulation is float math), and `redundant_pub_crate` is
off because it contradicts rustc's `unreachable_pub`.

## Testing strategy

| Kind | Where | What |
|---|---|---|
| **Unit** | `#[cfg(test)] mod tests` beside the code, in every crate | Each rule in isolation: main path, boundaries, error cases. |
| **Integration** | `crates/domain_experiment/tests/evolution.rs` | The crates together: same seed replays, survival actually rises, capacity is never exceeded, every habitat can be adapted to. |
| **Integration** | `crates/infra_persistence/tests/save_load.rs` | Real files: round trip, mid-lifespan saves, versions, the library folder, missing, corrupt, unwritable. |
| **Integration** | `crates/domain_experiment/tests/training.rs` | The corridor mazes and The Minotaur: nobody gets through untrained, a trained lineage masters them. |
| **Architecture** | `crates/arch_tests/tests/repo_rules.rs` | Dependency matrix; every crate has a skill; docs quote only paths that exist; the pure crates touch nothing outside. |
| **Visual** | `game_app --screenshot file.png` | The app captures its own window and exits — for checking rendering where screen capture is unavailable. |

Bevy systems are kept thin: each plugin file holds its systems *and* the pure helper functions
they call, and the helpers carry the tests. `crates/game_app/src/lab.rs` (playback logic) is
engine-free apart from a derive, so "windowed playback equals headless" is a plain unit test.

Coverage: `scripts/coverage.sh` measures everything except the Bevy entry point and system
bodies, and fails below 95 % lines.

## The gate

One script is the gate — `scripts/gate.sh`. The pre-push hook runs it locally, and CI
(`.github/workflows/ci.yml`, GitHub Actions) runs it on macOS and Windows for every pull
request and every push to `main`:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
3. `cargo test --workspace --all-targets`
4. `cargo machete` (unused dependencies)
5. `scripts/check-file-size.sh` (source soft 300 / hard 500 lines)

The macOS job currently gets no runner: the pre-push gate on a Mac and the Windows job are
what count.

## Platforms

- **macOS** (development) and **Windows** (built from a checkout). Nothing in the code is
  platform-specific; `.gitattributes` forces LF so formatting and hooks agree on both.
- The toolchain is pinned in `rust-toolchain.toml`; `rustup` installs it automatically.
- **Icon** [built]: the Windows `.exe` gets `packaging/icon/revolution.ico` from the build
  script of `game_app`; the running window gets `assets/icon/window.png` (Windows and Linux;
  macOS ignores a window icon). On macOS the icon belongs to the application bundle:
  `scripts/bundle-macos.sh` builds `target/bundle/rEvolution.app` with
  `packaging/icon/revolution.icns`. `cargo run` has no bundle and shows the default icon.
- Docker (`compose.yaml`) can run the gate on a machine without a local Rust toolchain. The
  game window itself needs a native build.

## Where things go

| You are adding… | It belongs in… |
|---|---|
| a rule of heredity or mutation | `domain_genetics` |
| a habitat or a movement rule | `domain_habitat` |
| anything that happens *during* a lifespan | `domain_simulation` |
| who reproduces and how much | `domain_selection` |
| something to record or measure | `domain_chronicle` |
| a summary of a group of genomes | `domain_census` |
| a part of the game that opens later | `domain_opening` |
| something to remember about descent | `domain_ancestry` |
| a text the player reads | `domain_i18n` |
| a milestone | `domain_achievements` |
| a setting, or the generation loop | `domain_experiment` |
| a file format | `infra_persistence` |
| anything drawn, clicked or timed in real time | `game_app` |
| a genuinely new function of the game | a **new crate** + its rule + its skill |
