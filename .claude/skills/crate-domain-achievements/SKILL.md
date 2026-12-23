---
name: crate-domain-achievements
description: Use when touching crates/domain_achievements - AchievementId, titles, or unlock rules (earned). Symptoms - adding an achievement, one that unlocks too early or never, save files failing to load after an achievement change.
paths:
  - "crates/domain_achievements/**"
---

# crate-domain-achievements (`domain_achievements`)

Milestones and when they unlock. Depends on `domain_chronicle` and `serde`. All in
`crates/domain_achievements/src/lib.rs`. Full list, built and planned:
`docs/concept/09-achievements.md`.

`earned(&Chronicle) -> BTreeSet<AchievementId>` returns everything the chronicle has earned.

## Design rule

**Every achievement is a pure function of recorded data.** Nothing depends on wall-clock time,
input, or session state. Consequences: unlocking is deterministic and unit-testable, and
loading an old chronicle awards everything it earned - nothing can be missed.

If an idea needs data the chronicle does not have (gene frequencies, kills, settings), the
data goes into `crate-domain-chronicle` first. Do not add side channels.

## Invariants

- **Variant names are save-file keys.** `AchievementId` is serialized by name. Never rename or
  remove a variant; an unknown name makes a save fail to load (there is a test for that in
  `crates/infra_persistence/tests/save_load.rs`).
- `AchievementId::ALL` lists every variant exactly once (tested). The `match` in `is_earned`
  and `title` is exhaustive - no `_` arm, so a new variant cannot be forgotten.
- Titles are unique (tested).
- Thresholds are named constants at the top of the file.

## Adding one

1. Add the variant to the enum **and** to `ALL` (bump the array length).
2. Fill in `title` and `is_earned`; the compiler points at both.
3. Test **both sides of the threshold** with the `has(&[(population, survivors), ..], id)` helper.
4. Move its row from *Planned* to *Built* in `docs/concept/09-achievements.md`.
