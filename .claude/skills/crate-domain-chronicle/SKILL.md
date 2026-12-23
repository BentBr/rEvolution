---
name: crate-domain-chronicle
description: Use when touching crates/domain_chronicle - GenerationRecord, Chronicle, Adaptation, or any long-run measurement (total deaths, extinctions, total adaptation, stasis, survival rate). Symptoms - adding a statistic, a headline number that looks wrong, changing what counts as total adaptation, save-file compatibility of records.
paths:
  - "crates/domain_chronicle/**"
---

# crate-domain-chronicle (`domain_chronicle`)

What happened in every generation, and the measurements derived from it. Depends on
`domain_math` and `serde`. All in `crates/domain_chronicle/src/lib.rs`.
Concept: `docs/concept/07-measurement.md`.

| Type | Role |
|---|---|
| `GenerationRecord` | `generation`, `population`, `capacity`, `survivors`, `perished`, `eaten`, `mired` (died in a tar pit), `longest_genome` (most motor genes among the survivors, 0 without any). Derives `deaths` (perished + eaten + mired), `survival_rate`, `is_extinction`, `is_flawless`, `is_total_adaptation`. |
| `Chronicle` | Ordered records. `generations`, `lineage_generations`, `total_deaths`, `extinctions`, `total_adaptation`, `current_stasis`, `latest`, `best`. |
| `Adaptation` | First total-adaptation generation + deaths before it: the game's two headline numbers. |

## Definitions that matter

- **Flawless** = nobody died. **Total adaptation** = flawless **at full capacity**
  (`population >= capacity`). The capacity condition is deliberate: four clones of one lucky
  survivor all surviving is not an adapted population. Do not relax it.
- `Adaptation::deaths` counts deaths *before* the adapted generation.
- `GenerationRecord::generation` counts over the whole experiment. A **lineage** is the run
  of generations since the last extinction; `lineage_generations` counts those. The window
  shows the lineage count and the overall count side by side.
- `best` is the earliest generation with the most survivors.

## Invariants

- **Records are a save format.** `GenerationRecord` and `Chronicle` are serialized by
  `infra_persistence` in a binary layout without field names: any field added, removed,
  moved or retyped changes it. Raise `SAVE_FORMAT` (`crate-infra-persistence` skill).
- Records are plain counts. Do not store a derived value: the chronicle keeps running
  totals (`Totals`: deaths, extinctions, best, first total adaptation, stasis, lineage) that
  `record` updates, so every query is O(1) however long the history is - but only the
  records are serialized (`Stored`), and the totals are rebuilt from them on loading. The
  test `the_totals_are_the_same_whether_recorded_or_read_from_the_records` pins that.
- Totals use `u64`, per-generation counts `u32`, all arithmetic saturating.
- 10 000 records must stay cheap: no per-Evoly data in a record. Gene-pool statistics
  (roadmap M4) are a fixed-size summary per generation, not a population dump.

## Adding a measurement

Add the method on `Chronicle` (pure; if it would walk all `records()`, keep it as a running
total in `Totals` instead), test it on a hand-built chronicle
including the empty one, then surface it in `crates/game_app/src/texts.rs` (with its text in `domain_i18n`) and/or
`crates/game_app/src/headless.rs`.
