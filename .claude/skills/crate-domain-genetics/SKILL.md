---
name: crate-domain-genetics
description: Use when touching crates/domain_genetics - Allele, MotorGene, Temperament, Genome, LocusCount, MutationConfig, gene expression (gene_at) or mutation. Symptoms - adding a trait or gene, changing how behaviour is inherited, mutation too strong or too weak, structural mutation (duplication/deletion).
paths:
  - "crates/domain_genetics/**"
---

# crate-domain-genetics (`domain_genetics`)

Heredity: what an Evoly inherits and how copies differ. Depends on `domain_math` and
`domain_prng`. Concept: `docs/concept/03-evoly.md`, `docs/concept/05-selection-and-reproduction.md`.

| File | Responsibility |
|---|---|
| `crates/domain_genetics/src/allele.rs` | `Allele`: a value clamped to `0..=1`; `NaN` becomes `0.5`. |
| `crates/domain_genetics/src/genome.rs` | `MotorGene` (4 drives + span), `Temperament` (vitality, aggression, community, erraticism; `Temperament::CALM`), `Genome` (`course_at(index, turn)`: the thrust a gene leaves an Evoly with when its course may turn by `turn` per gene and axis), `LocusCount` (1..=100, `LocusCount::MAX`). |
| `crates/domain_genetics/src/impact.rs` | `TraitImpact { vitality, erraticism, community, aggression }`: the weight of each trait in an experiment, `0.0..=1.0`; `NONE`, `FULL` (the default), `clamped`. At 0 a trait is inherited but does nothing. |
| `crates/domain_genetics/src/mutation.rs` | `MutationConfig { rate, step }`, `of_parent(erraticism, impact)` (the step scaled by `1 + impact * (erraticism - 0.5)`: 0.5x for a calm parent to 1.5x for an erratic one at full impact) and the per-allele copy operator. |
| `crates/domain_genetics/src/schedule.rs` | `Schedule` (`Genome::schedule(turn)`): which gene plays when and where each steers, worked out once; answers `gene_index_at` and `course_at` bit for bit as the genome does (a test pins it). Change the genome's two functions and this file together. |
| `crates/domain_genetics/src/lib.rs` | Re-exports. |

## Deletion

`crates/domain_genetics/src/deletion.rs`: `Genome::pruned(chance, prng)` drops one random
motor gene with `chance`; never the last one. It draws nothing when the chance is 0 or the
genome has one gene - that keeps experiments without deletion replaying identically (tested).
The setting is `Reproduction::deletion` in `domain_selection`, applied after `mutated` and
`grown`.

## Growth (gene duplication)

`crates/domain_genetics/src/growth.rs`: `Growth { chance, limit, burst }`, `Burst`
(`One` / `Several(n)` / `UpTo(n)`), `Genome::grown`. A mutating child may gain motor genes by
splitting its own: the gene and a copy behind it each get half the original's time
(`MotorGene::halved`), so the child moves exactly as before - a test compares the thrust over
the whole lifespan. Never past `limit`. `Growth::NONE` (the
default, also for older saves) and a genome at its limit draw **no** random number - that is
what keeps experiments without growth replaying identically; a test asserts the untouched
stream. Applied in `domain_selection::offspring` after `mutated`, never to the heir. Genomes
in one population can therefore differ in length: anything that walks loci must not assume
one length (`domain_census` counts `carriers` per locus).

## Model

- **Everything heritable is an `Allele`.** One mutation operator covers the whole genome. A new
  trait is a new `Allele` field, never a raw `f32` or an enum.
- **Motor gene:** thrust = `(east - west, north - south)`. Opposed drives cancel, so standing
  still is easy to evolve and direction never flips on a tiny mutation.
- **Motor programme:** genes play in order, once. `Genome::gene_at(phase)` picks the gene for
  `phase` in `0..=1`; each gene lasts `weight / sum(weights)` with `weight = 0.05 + span`. The
  floor means a programme can never have zero duration - keep it.
- **Mutation:** `Genome::mutated(config, prng)` copies every allele; each shifts with
  probability `rate` by `bell() * step`, clamped. `MutationConfig::NONE` gives an exact clone.

## Invariants

- A `Genome` always has at least one motor gene (`Genome::new` substitutes a resting gene).
- `mutated` preserves the locus count. Structural mutation (roadmap M6) will be a separate,
  explicit operation - do not sneak length changes into `mutated`.
- Mutation draws from the `Prng` in a fixed order (motor genes in order: west, east, north,
  south, span; then vitality, aggression, community, erraticism). Reordering changes every seed's history.

## Adding a trait

1. Add the `Allele` field to `Temperament` (or a new chromosome struct).
2. Extend `random` and `copied` - the struct literal makes the compiler point at both.
3. Test: random is in range, `NONE` clones it, rate 1 changes it.
4. Give it an *effect* in `crate-domain-simulation`, and a weight in `TraitImpact` so an
   experiment can switch it off; an allele without effect is noise.
5. Update `docs/concept/03-evoly.md` and the glossary.
