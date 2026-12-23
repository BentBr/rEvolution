---
name: crate-domain-experiment
description: Use when touching crates/domain_experiment - ExperimentConfig (seed, habitat, founders, loci, lifespan, reproduction), the Experiment loop (begin, conclude, advance), recolonisation after extinction, TICKS_PER_SECOND/STRIDE, or the evolution integration tests. Symptoms - adding a setting, windowed and headless runs diverging, a seed not replaying, changing what happens on extinction.
paths:
  - "crates/domain_experiment/**"
---

# crate-domain-experiment (`domain_experiment`)

One population evolving through consecutive generations. The top of the domain: it combines
genetics, habitat, simulation, selection and chronicle.
Concept: `docs/concept/06-experiment-and-playback.md`.

| File | Responsibility |
|---|---|
| `crates/domain_experiment/src/lib.rs` | `ExperimentConfig`, `Experiment`, constants. |
| `crates/domain_experiment/tests/evolution.rs` | Integration: the proof that evolution works. |

## The loop

```
Experiment::new(config)     founders drawn from the seed
begin()        -> Generation   population born into the nursery
(step the Generation to its end)
conclude(generation)        cull -> record -> breed (or recolonise on extinction)
advance()                   = begin + run_to_end + conclude
```

## Invariants

- **An experiment is a pure function of its `ExperimentConfig`.** Same config -> identical
  chronicle (`the_same_seed_replays_the_same_evolution`).
- **Stepping manually equals `advance()`** (`stepping_manually_matches_advance`): the window
  and the headless runner must stay interchangeable. The random stream is consumed in the
  order *begin (spawn points) -> conclude (offspring or founders)*; keep that order.
- Call `conclude` exactly once per `begin`.
- Extinction recolonises with `founders` fresh random genomes; the chronicle keeps the record.
- `STRIDE` (6) must stay below the thinnest barrier (40).

## Adding a setting

1. Add the field to `ExperimentConfig` and its `Default` - defaults are documented in the
   concept file; change both together.
2. Thread it to where it acts (usually `lifecycle()` or `Reproduction`).
3. Add the CLI flag in `crates/game_app/src/cli.rs` (usage text, parser, test).
4. Update the settings table in `docs/concept/06-experiment-and-playback.md`.

## The integration tests

They assert properties, not exact numbers: survival rises on the open plain, capacity is never
exceeded, every Evoly has exactly one fate, every built-in habitat can be adapted to by at
least one of five seeds. If a change to *any* domain crate breaks them, evolution stopped
working - that is the finding, do not loosen the test to get green.
