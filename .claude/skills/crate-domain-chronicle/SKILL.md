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
| `GenerationRecord` | `generation`, `population`, `capacity`, `survivors`, `perished`, `eaten`. Derives `deaths`, `survival_rate`, `is_extinction`, `is_flawless`, `is_total_adaptation`. |
| `Chronicle` | Ordered records. `generations`, `total_deaths`, `extinctions`, `total_adaptation`, `current_stasis`, `latest`. |
| `Adaptation` | First total-adaptation generation + deaths before it: the game's two headline numbers. |

## Definitions that matter

- **Flawless** = nobody died. **Total adaptation** = flawless **at full capacity**
  (`population >= capacity`). The capacity condition is deliberate: four clones of one lucky
  survivor all surviving is not an adapted population. Do not relax it.
- `Adaptation::deaths` counts deaths *before* the adapted generation.

## Invariants

- **Records are a save format.** `GenerationRecord` and `Chronicle` are serialized by
  `infra_persistence`. Renaming or removing a field breaks existing saves: add fields with
  `#[serde(default)]`, and see the versioning note in `docs/concept/12-open-questions.md`.
- Records are plain counts; everything else is derived on demand. Do not store a derived value.
- Totals use `u64`, per-generation counts `u32`, all arithmetic saturating.
- 10 000 records must stay cheap: no per-Evoly data in a record. Gene-pool statistics
  (roadmap M4) are a fixed-size summary per generation, not a population dump.

## Adding a measurement

Add the method on `Chronicle` (pure, over `records()`), test it on a hand-built chronicle
including the empty one, then surface it in `crates/game_app/src/plugins/hud.rs` and/or
`crates/game_app/src/headless.rs`.
