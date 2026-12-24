---
name: crate-domain-census
description: Use when touching crates/domain_census - Census, Spread, LocusSpread, the average and range of traits in a group of genomes. Symptoms - the overall state or survivor range in the HUD looks wrong, adding a statistic over genomes, gene-pool measurements, diversity.
paths:
  - "crates/domain_census/**"
---

# crate-domain-census (`domain_census`)

What a group of genomes looks like as a whole: for every heritable trait the lowest, average
and highest value. Depends on `domain_math`, `domain_genetics`, `serde`. All in
`crates/domain_census/src/lib.rs`. Concept: `docs/concept/07-measurement.md`.

| Type | Role |
|---|---|
| `Spread` | `min`, `mean`, `max` of one trait. |
| `LocusSpread` | Per motor gene position: net `east` thrust, net `north` thrust, `share` of the lifespan. |
| `Census` | `count`, `vitality`, `aggression`, `community`, `erraticism`, `loci`. `Census::of(genomes)` -> `None` for an empty group. |

## Who uses it

- `domain_experiment` stores the census of each generation's **survivors**
  (`Experiment::survivor_census`): the range of genomes that made it.
- `crates/game_app/src/lab.rs` computes the census of the **living population** once per
  generation (genomes do not change within a lifespan).
- `crates/game_app/src/texts.rs` turns both into the HUD's overview.

## Invariants

- **Describe, never decide.** Nothing in the simulation or in selection may read a census.
  The moment a rule depends on "how close to the average", it is a hidden fitness score - see
  "No faked evolution" in `CLAUDE.md`.
- An empty group has no census (`None`), not a census of zeros.
- The mean uses `domain_math::ratio`; no `as` casts here.
- Genomes of one group can differ in length: there is one `LocusSpread` per locus up to the
  longest genome, and its `carriers` says how many genomes have a gene there; the spreads
  describe those only.
- `Census` is serialized inside the experiment's save. Any change to its fields changes the binary save layout: raise `SAVE_FORMAT` (`crate-infra-persistence` skill).

## Adding a statistic

Add the field, fill it in `Census::of` through `Tally`, test it on a hand-built group where
the answer is obvious, and add its line in `crates/game_app/src/texts.rs` together with the
translated label (`crate-domain-i18n` skill).
