---
name: crate-domain-simulation
description: Use when touching crates/domain_simulation - Generation, Evoly per-lifespan state, the tick (step), Lifecycle, the cull (conclude) and Verdict/Survivor. Symptoms - changing how Evolies move or interact during a lifespan, adding energy/predation/cooperation, survivors miscounted, a run that is not deterministic.
paths:
  - "crates/domain_simulation/**"
---

# crate-domain-simulation (`domain_simulation`)

One generation, tick by tick. Depends on genetics, habitat, math, prng. All in
`crates/domain_simulation/src/lib.rs`. Concept: `docs/concept/04-generation.md`.

| Type | Role |
|---|---|
| `Lifecycle { lifespan_ticks, stride, tar_ticks, refuge_pace }` | The fixed rules of one lifespan; `refuge_pace` is the share of its pace an Evoly keeps inside the refuge (1.0 = unchanged); `tar_ticks` is how many ticks of its life an Evoly lasts in tar pits. |
| `Evoly` | Genome + this lifespan's state (`position`, `arrival_tick`, ticks in tar, `mired_tick`; `is_mired`). `action(tick, lifecycle, habitat)` -> `Action`. |
| `Action { gene_index, thrust, pace, impeded }` | What an Evoly does this tick - the single source for both movement and the inspector. |
| `Generation` | The population in progress: `spawn`, `step`, `run_to_end`, `is_finished`, `sheltered`, `conclude`. |
| `Verdict { survivors, perished, eaten, mired }` | Outcome; survivors ranked earliest arrival first. `perished` are those alive but outside the refuge at the cull, `mired` those who died in tar before it. |

## One tick per Evoly

phase = tick / lifespan -> `genome.gene_at(phase)` -> pace = `stride * (1 - 0.5 * vigor) *
habitat.pace_factor(position)` (impediments and tar pits slow) `* refuge_pace` where
`habitat.shelters(position)` -> `habitat.travel` -> where
`habitat.harms`, one more tick in tar; with `tar_ticks` of them the Evoly is **mired** ->
inside the refuge keeps or sets `arrival_tick`, outside clears it.

A mired Evoly is dead: it never moves again, is never sheltered (a tar pit inside the refuge
kills there too) and is counted in `Verdict::mired`. Time in tar adds up over the whole
life, over all visits and all pits. The rule draws no random numbers.

## Invariants

- **Pure and deterministic.** Same genomes + habitat + `Prng` state -> identical `Verdict`
  (`same_inputs_give_the_same_verdict`). No clock, no engine types, no `HashMap` iteration.
- **The window and the headless runner call this same code.** There is no second "fast"
  implementation, and there must never be one.
- `step` is a no-op once `is_finished()`.
- `step` moves by `Evoly::action`; the inspector shows the same `Action`. Never compute the
  displayed action a second way.
- `Lifecycle`, `Evoly` and `Generation` are serialized into saves (a save can be taken
  mid-lifespan). Any change to its fields changes the binary save layout: raise `SAVE_FORMAT` (`crate-infra-persistence` skill).
- **Survival means being in the refuge at the cull**, not having touched it: leaving clears
  `arrival_tick`.
- The survivor sort is stable; ties keep birth order.
- `eaten` is always 0 today (roadmap M3). `perished + eaten + mired + survivors ==
  population` must keep holding when predation lands - the experiment integration test
  asserts it.

## Adding interaction (predation, crowding)

The plans are `docs/concept/13-predation-plan.md` and `docs/concept/14-crowding-plan.md`.

- Per-Evoly state goes on `Evoly` (private fields + getters); it is never inherited.
- Evolies currently update independently. `Generation::run_to_end` relies on that: above
  `PARALLEL_FROM` (40 000) Evoly-ticks it runs each Evoly's whole remaining lifespan on any core
  (`rayon`), below it on one. `step` (watching) is always one tick on one core. The test
  `running_to_the_end_on_all_cores_equals_stepping_tick_by_tick` pins the equality.
- Interaction makes order matter and breaks the whole-lifespan run. The decided shape is the
  two-step tick in `docs/concept/14-crowding-plan.md` ("Several cores"): everyone intends on
  all cores, then moves are resolved on one core in a fixed turn order. Keep the
  independent path for experiments without interaction.
- Contact search must stay near-linear (spatial grid); 1 000 Evolies x 600 ticks x 10 000
  generations is the budget in `docs/concept/06-experiment-and-playback.md`.
- Each rule gets a minimal test with hand-built genomes (see the `walker` helper).
