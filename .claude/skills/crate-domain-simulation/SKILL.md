---
name: crate-domain-simulation
description: Use when touching crates/domain_simulation - Generation, Evoly per-lifespan state, the tick (step), Lifecycle, the cull (conclude) and Verdict/Survivor. Symptoms - changing how Evolies move or interact during a lifespan, adding energy/predation/cooperation, survivors miscounted, a run that is not deterministic.
paths:
  - "crates/domain_simulation/**"
---

# crate-domain-simulation (`domain_simulation`)

One generation, tick by tick. Depends on genetics, habitat, math, prng.
Concept: `docs/concept/04-generation.md` (rules, constants and what was measured).

| File | Responsibility |
|---|---|
| `crates/domain_simulation/src/lib.rs` | `Lifecycle`, `Generation`, `Verdict`, `Survivor`. |
| `crates/domain_simulation/src/evoly.rs` | `Evoly`, `Action`, one Evoly's tick: course, pace, energy, tar, shelter. |
| `crates/domain_simulation/src/fight.rs` | Attacks between Evolies that touch (`settle`, `is_on`). No random draws. Siblings (`Evoly::is_sibling_of`: the same `brood`, set by `Generation::related(parents)`) spare each other. |

| Type | Role |
|---|---|
| `Lifecycle { lifespan_ticks, stride, tar_ticks, refuge_pace, traits }` | The fixed rules of one lifespan; `traits` is the `TraitImpact` (weight of each trait, 0..1); `refuge_pace` is the share of its pace an Evoly keeps inside the refuge (1.0 = unchanged); `tar_ticks` is how many ticks of its life an Evoly lasts in tar pits. |
| `Evoly` | Genome + this lifespan's state (`position`, `arrival_tick`, ticks in tar, `mired_tick`, `energy`, `slain_tick`, `urge`, `dazed`, `wary`, `kills`; `is_mired`, `is_slain`, `is_dead`). `action(tick, lifecycle, habitat)` -> `Action`. |
| `Action { gene_index, thrust, pace, impeded }` | What an Evoly does this tick - the single source for both movement and the inspector. |
| `Generation` | The population in progress: `spawn`, `step`, `run_to_end`, `is_finished`, `sheltered`, `conclude`; `taken` hands it over and leaves an empty one (the lab concludes without a copy). |
| `Verdict { survivors, perished, eaten, mired }` | Outcome; survivors ranked earliest arrival first. `perished` are those alive but outside the refuge at the cull, `mired` those who died in tar before it, `eaten` those killed by another Evoly (slain). |

## One tick per Evoly

phase = tick / lifespan -> `genome.gene_index_at(phase)` -> thrust = `genome.course_at(index,
turn)` with `turn = 2 * (1 - w_erraticism * (1 - erraticism))`, at least 0.1 (zero thrust
while out of energy or dazed) -> pace = `stride * factor * habitat.pace_factor(position)`
(impediments and tar pits slow) `* refuge_pace` where `habitat.shelters(position)`, with
`factor = 1 + w_vitality * (vitality - 0.5)` -> energy -> `habitat.travel` -> where
`habitat.harms`, one more tick in tar; with `tar_ticks * factor` of them the Evoly is
**mired** -> inside the refuge keeps or sets `arrival_tick`, outside clears it. Then, for
the whole population, `fight::settle`.

**Energy** (`BURN` 0.6, `REST` 0.5 in `evoly.rs`): starts at 1.0, never more. Per tick
`w_vitality * (effort * factor^2 * BURN - (1 - effort) * REST) / lifespan_ticks`, effort =
the larger thrust. At 0 the Evoly cannot move and does not recover; it is not dead and
survives if it lies in the refuge. With `w_vitality == 0` moving costs nothing and nobody
is stopped.

**Fights** (`fight.rs`; constants `CONTACT` 10, `HELP` 30, `URGE_PER_TICK` 0.1, `GRACE` 30,
`WARY` 15, `DAZED` 10, `MEAL` 0.4, `REPELLED_COST` 0.15, `HELP_COST` 0.05, `HELP_SHARE`
0.5): Evolies outside the refuge within `CONTACT` raise their `urge` once per tick by
`URGE_PER_TICK * aggression * w_aggression * (1 - community * w_community)`; at 1.0 they
attack. Power = `vitality * w_vitality * (0.5 + 0.5 * energy)`; defence = the victim's
strength + its bond x the sum of `bond * strength * HELP_SHARE` of the community-minded
within `HELP`. Stronger attacker: the victim is slain, the attacker gets `MEAL` and a kill.
Otherwise the attacker pays `REPELLED_COST` and is dazed, each helper pays `HELP_COST`. Both
are wary afterwards. Nothing in the refuge, nothing before tick `GRACE`, nothing by an Evoly
that cannot move, nothing at all with `w_aggression == 0` (`fight::is_on`).

A mired Evoly is dead: it never moves again, is never sheltered (a tar pit inside the refuge
kills there too) and is counted in `Verdict::mired`. A slain one likewise, in
`Verdict::eaten`. Time in tar adds up over the whole
life, over all visits and all pits. Neither rule draws random numbers: after the births a lifespan draws nothing.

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
- `perished + eaten + mired + survivors == population` always - the experiment integration
  test asserts it. `eaten` is 0 where aggression has no weight.
- **Fights depend on positions only**, never on birth order: pairs are visited from west to
  east (`the_outcome_does_not_depend_on_the_order_of_birth`). Do not add a random draw to
  them without saying that every seed's history changes.
- The longest step is `stride * 1.5` (the most vital); it must stay below the thinnest
  barrier.

## Interaction (attacks built, crowding planned)

What was planned for attacks and how the built version differs:
`docs/concept/13-predation-plan.md`. Crowding: `docs/concept/14-crowding-plan.md`.

- Per-Evoly state goes on `Evoly` (private fields + getters); it is never inherited.
- `Generation::run_to_end` has two paths. With attacks (`fight::is_on`, the default) it
  calls `step` until the end: one core, tick by tick. Without (aggression weight 0) Evolies
  do not affect each other: above `PARALLEL_FROM` (40 000) Evoly-ticks it runs each Evoly's
  whole remaining lifespan on any core (`rayon`), below it on one. `step` (watching) is
  always one tick on one core. The test
  `running_to_the_end_on_all_cores_equals_stepping_tick_by_tick` pins the equality.
- For crowding the decided shape is the two-step tick in
  `docs/concept/14-crowding-plan.md` ("Several cores"): everyone intends on all cores, then
  moves are resolved on one core in a fixed turn order. Keep the independent path for
  experiments without interaction.
- Contact search today: `settle` reads every position once into a row sorted by x (`Spot`),
  compares neighbours within `CONTACT` on that row, passes over pairs of which neither can
  attack in this tick (`idle`), and finds helpers on the same row (`near`) instead of
  scanning everybody. None of it may change who attacks whom: the test
  `the_shortcuts_change_nothing_about_who_attacks_whom` holds it against the plain sweep.
  A spatial grid is planned with crowding; 1 000 Evolies x 600 ticks x 10 000
  generations is the budget in `docs/concept/06-experiment-and-playback.md`.
- An Evoly lays its genes out once (`Plan`, a `domain_genetics::Schedule` behind a
  `OnceLock`): `action` no longer walks the genome at every tick. The plan is neither
  stored (`#[serde(skip)]`) nor compared; asked with another turn than it was laid out
  for, the genome answers itself.
- Each rule gets a minimal test with hand-built genomes (see the `walker` helper).
