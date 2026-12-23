---
name: crate-domain-ancestry
description: Use when touching crates/domain_ancestry - Ancestry (the small note every Evoly carries about its line) or Pedigree (the optional family tree of everyone alive). Symptoms - the inspector shows a wrong founder, line length or "changed at birth", ancestors missing or wrong when stepping back, saves growing with the family tree, adding something to remember about descent.
paths:
  - "crates/domain_ancestry/**"
---

# crate-domain-ancestry (`domain_ancestry`)

Where an Evoly comes from. Reproduction is clonal: every Evoly has exactly one parent, so
every line leads back to exactly one founder. Depends on `domain_genetics`, `serde`.
Concept: `docs/concept/05-selection-and-reproduction.md`.

| File | Responsibility |
|---|---|
| `crates/domain_ancestry/src/note.rs` | `Ancestry`: founder number, births in the line, mutated births, what the own birth changed (`changed_genes`: one bit per gene, a `u128` for up to 100 genes). Small and `Copy`. `lost` counts genes a birth removed (gene deletion), like `gained` for duplication: then no locus is named. |
| `crates/domain_ancestry/src/pedigree.rs` | `Pedigree`, `Ancestor`: every ancestor of the living Evolies with its genome; dead ends dropped, runs of exact copies folded into one entry. |

Who uses it: `domain_experiment` keeps the notes and the tree in step with the population
(`Experiment::ancestry`, `Experiment::pedigree`), `game_app` shows them
(`crates/game_app/src/lineage.rs`).

## How much is recorded

`ExperimentConfig::ancestry` (`AncestryRecord`), chosen in the setup:

| Choice | Kept | Cost |
|---|---|---|
| `Off` | nothing | none |
| `Note` (default) | one `Ancestry` per living Evoly | constant: one small note each |
| `Tree` | the notes and a `Pedigree` | grows with every change that survives; not at all once the gene pool is frozen |

## Invariants

- **Recording never changes the evolution.** Nothing here draws a random number, and the
  simulation never reads a note or the tree. Tests in `domain_experiment` compare the
  chronicles with and without.
- **Nothing is made up.** An experiment saved without ancestry has no notes; they do not
  appear later. A line whose founder is unknown is `Ancestry::UNKNOWN` (founder `None`).
- **The note remembers only the latest birth in detail** (`changed_genes`,
  `changed_temperament`); of the births before it only the counts.
- **A line that dies out is forgotten at once** (`Pedigree::succeed` counts heirs and drops
  an ancestor nobody leads back to, and so on up its line). After an extinction the tree is
  empty again.
- A founder is not in the tree until it has survived and had children: the oldest ancestor
  in a line is a founder (`generation` 1).
- **Exact copies are one entry.** A survivor whose genome equals its parent's entry extends
  that entry (`until`) instead of adding one. Without this a fully adapted population of 100
  adds 100 entries per generation (measured: megabytes per 1 000 generations).
- An entry can be shared by several lines. `Pedigree::line(index)` therefore gives each line
  its own view (`Ancestor { from, until, genome }`): in a line that changed, the older entry
  ends the generation before the change, whatever other lines did with it afterwards.
- `line(index)` yields the newest entry first, for the Evoly born at `index` of the current
  generation; the spans are gapless back to generation 1 and the first `until` equals
  `Ancestry::generations` of that Evoly.
- Both are stored in saves. Any change to its fields changes the binary save layout: raise `SAVE_FORMAT` (`crate-infra-persistence` skill).

## Extending

- Something else to remember per Evoly: a field in `Ancestry` (keep it `Copy` and small - a
  test bounds its size) set in `Ancestry::child`.
- Something per ancestor: a field in `Ancestor`, set in `Pedigree::succeed`.
