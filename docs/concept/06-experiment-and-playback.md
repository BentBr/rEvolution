# 06 — Experiment and playback

How an experiment is set up, and the three ways to move through its generations.
Implemented in `crates/domain_experiment/src/lib.rs` and `crates/game_app/src/lab.rs`.

## Experiment settings

An experiment is fully defined by these values. Same values → same history.

| Setting | Default | Range | Status |
|---|---|---|---|
| **Seed** | 1 | any number | [built] |
| **Habitat** | The Wall | Open Plain, The Wall, Chicane | [built] |
| **Lifespan** | 20 s | ≥ 1 s | [built] |
| **Locus count** (degrees of freedom) | 4 | 1–16 | [built] |
| **Founders** | 100 | ≥ 1 | [built] |
| **Carrying capacity K** | 1000 | ≥ 1 | [built] |
| **Fecundity cap** (max brood) | 4 | ≥ 1 | [built] (no CLI flag yet) |
| **Mutation rate** | 0.10 | 0–1 | [built] (no CLI flag yet) |
| **Mutation step** | 0.05 | 0–1 | [built] (no CLI flag yet) |
| **On extinction** | recolonise | recolonise / end | recolonise [built], end [planned M5] |
| Predation on/off, energy budget | — | — | [planned M3] |

Today the settings come from command-line flags (`game_app --help`). A setup screen in the
window is [planned M2].

## The life of an experiment [built]

```
new(settings)            founders are drawn from the seed
 └─ repeat:
     begin()             the waiting population is born into the nursery
     step() × lifespan   every Evoly lives one tick at a time
     conclude()          cull → record in the chronicle → breed the next population
```

`advance()` does begin + all steps + conclude in one call. The window uses the three-part
form so it can draw between ticks; the fast-forward uses `advance()`. A test asserts both
leave the experiment in exactly the same state.

## Three ways to play

### 1. Watch [built]

Real time and faster: **1×, 3×, 5×, 10×, 20×**. The simulation always ticks 30 times per
simulated second; the speed is how many ticks are computed per rendered step. Evolies are
drawn every frame. Pause with Space, speeds on keys 1–5.

Planned for watching [M2]: step one tick, restart the generation, click an Evoly to inspect
its genome, colour Evolies by lineage or by a trait.

### 2. Fast-forward in the background [planned M2]

"Calculate the next X generations" (100 / 1 000 / 10 000 / custom) without drawing them:

- runs on a worker thread, so the window stays responsive;
- shows **which generation is being calculated right now** and the **survivor count** of the
  latest finished one, updated live, plus a progress bar and estimated time left;
- can be cancelled at any generation boundary — the experiment is always left in a valid state;
- when done, the window shows the next generation as if it had been watched all along.

The engine for this exists and is measured: ~3 s per 1 000 generations at K = 1000 on the
development machine, single-threaded. 10 000 generations ≈ half a minute. What is missing is
the thread, the progress channel and the UI.

### 3. Headless on the command line [built]

`game_app --headless 10000` runs without any window, prints about twenty progress lines
(generation number and survivors), then the summary: total deaths, extinctions, when total
adaptation was reached, achievements earned. `--save file.json` writes the chronicle and
achievements. Useful for long runs, for comparing settings in a script, and it is how the
integration tests exercise the whole stack.

## Performance budget

| Scale | Evoly-ticks | Target |
|---|---|---|
| One generation, K = 1000, 20 s | 600 000 | far below one frame at 1× |
| 1 000 generations | 6 × 10⁸ | a few seconds |
| 10 000 generations | 6 × 10⁹ | under a minute |

Predation [M3] adds neighbour lookups. The budget stays; a spatial grid keeps contact checks
near-linear. If one thread stops being enough, generations cannot be parallelised (each needs
the previous), but *replicate experiments* with different seeds can — see
[measurement](07-measurement.md).

## Saving [partly built]

- Chronicle + achievements as JSON: [built] (`crates/infra_persistence/src/lib.rs`).
- Resuming an experiment (population genomes + random stream position): [planned M4].
- Settings presets and a list of past experiments: [planned M4].
