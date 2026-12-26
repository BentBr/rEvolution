---
name: crate-domain-experiment
description: Use when touching crates/domain_experiment - ExperimentConfig (seed, habitat, founders, loci, lifespan, reproduction), the Experiment loop (begin, conclude, advance), recolonisation after extinction, TICKS_PER_SECOND/STRIDE, or the evolution integration tests. Symptoms - adding a setting, windowed and headless runs diverging, a seed not replaying, changing what happens on extinction.
paths:
  - "crates/domain_experiment/**"
---

# crate-domain-experiment (`domain_experiment`)

One population evolving through consecutive generations. The top of the domain: it combines
genetics, habitat, simulation, selection, chronicle and census.
Concept: `docs/concept/06-experiment-and-playback.md`.

| File | Responsibility |
|---|---|
| `crates/domain_experiment/src/lib.rs` | `Experiment`, constants. |
| `crates/domain_experiment/src/config.rs` | `ExperimentConfig`, `HabitatChoice` (`Preset` / `Custom`), `AncestryRecord` (`Off` / `Note` / `Tree`), `Motion { speed, refuge_pace }` (top speed as a multiple of `STRIDE`, clamped to `SLOWEST`..`FASTEST` = 0.25..4 so a step stays shorter than the thinnest barrier; the share of the pace kept in the refuge). `traits: TraitImpact` (how much vitality, erraticism, community and aggression count, default all 1.0; what erraticism does to mutation is `reproduction.erraticism` - set both together, as `crates/game_app/src/cli.rs` does for `--traits`). `lifecycle()` turns motion and traits into the `Lifecycle`. |
| `crates/domain_experiment/src/seed.rs` | The seed as text: `seed_text` (10 characters, base 36, zero padded), `seed_from_text` (1-10 letters and digits, any case), `SEED_LENGTH`, `SEED_SPAN` (36^10). The seed itself stays a `u64`. |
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
- Extinction recolonises with `founders` fresh random genomes - or with the chosen founders,
  see below; the chronicle keeps the record.
  `lineage_generation()` then starts again at 1, `upcoming_generation()` keeps counting.
- `ancestry(index)` and `pedigree()` say where the Evoly born at `index` of the current
  generation comes from (`crate-domain-ancestry` skill). They are kept in the order of the
  population and never influence it: tests compare the chronicles with and without.
- `survivor_census()` describes the latest survivors (`None` before the first cull and after
  an extinction). It is for display only.
- Defaults: 100 founders, carrying capacity 100. The population starts at its ceiling.
- **`Experiment` is the save format** (`infra_persistence` serializes it whole, random stream
  included). Any change to its fields changes the binary save layout: raise `SAVE_FORMAT` (`crate-infra-persistence` skill).
- The longest step must stay below the thinnest barrier (40): `STRIDE` (6) x `FASTEST` (4)
  x 1.5 for the most vital Evoly = 36.
- With the default traits a generation has attacks, so `advance()` steps it tick by tick on
  one core; only with `traits.aggression == 0.0` does it run on all cores
  (`crate-domain-simulation` skill).
- `ExperimentConfig::lifecycle()` sets `tar_ticks` from `domain_habitat::TAR_PIT_SECONDS`
  (2 s = 60 ticks). `conclude` writes `mired` and `longest_genome` (the most motor genes
  among the survivors) into the record.

## Adding a setting

1. Add the field to `ExperimentConfig` and its `Default` - defaults are documented in the
   concept file; change both together.
2. Thread it to where it acts (usually `lifecycle()` or `Reproduction`).
3. Add it to the setup form in `crates/game_app/src/shell/form.rs` (field, limits, label in
   `domain_i18n`) and, if useful for scripts, as a CLI flag in `crates/game_app/src/cli.rs`.
4. Update the settings table in `docs/concept/06-experiment-and-playback.md`.

## The integration tests

They assert properties, not exact numbers: survival rises on the open plain, capacity is never
exceeded, every Evoly has exactly one fate (survived, perished, eaten or mired), every built-in habitat can be adapted to by at
least one of five seeds. If a change to *any* domain crate breaks them, evolution stopped
working - that is the finding, do not loosen the test to get green.

## Founders from another experiment

`Experiment::founded_by(config, founders)` starts with the given genomes instead of random
ones (more than the habitat carries are left out; none at all is `Experiment::new`).
`Experiment::genomes()` is the population waiting to be born. Chosen founders stay the
founders (`crates/domain_experiment/src/founding.rs`, `Founders { from, evolies }`,
`Experiment::founders()`): after every extinction their children found the habitat again -
`offspring` of the founders as they were chosen (no more than the habitat carries by then),
never of the generation that failed; children of one founder are siblings. The field
`founding` is `#[serde(skip)]` - the layout of `Experiment` is unchanged; a save keeps the
founders beside the experiment and gives them back with `Experiment::found_again_by`. `tests/evolution.rs` founds The Maze with Evolies raised on the Chicane.

## Preserving a generation

`Experiment::preserve(on)` / `is_preserved()`. The experiment keeps what the generation
begun last (`born`) and the one culled last (`culled`) were born from - random stream,
genomes, ancestry, family tree, parents. Preserving copies the culled one (or the born one,
or the waiting population) into `kept`; while that is set `begin` restores it before
spawning, and `conclude` of such a generation returns its record without recording it or
breeding. A generation begun before the switch still counts. These fields are stored.

## Moving to another habitat

`Experiment::move_to(choice)` notes the habitat in `moving`; the next `begin` builds it, puts
it into the config and remembers in `settled` how many generations were recorded before.
The running generation finishes where it is. `adapted_here()` looks only at the generations
recorded since - use it, not the chronicle as a whole, to say that a habitat is mastered.
Both fields are stored.

## Settling anew

`Experiment::resettle(from, founders)` lets the Evolies of a saved experiment (named `from`)
take over at the next birth - whenever the player wants - and makes them the founders of the
experiment from then on; `Experiment::unfound()` goes back to random founders (`Deed::Unfounded`). It waits in
`settling` (and on while a generation is preserved). No random number is drawn; ancestry
and family tree start afresh.

## Other settings

`Experiment::retune(&config)` notes new settings in `retuning`; `tuned()` is what will hold
from the next birth on. Seed, habitat, founders, loci and ancestry are taken from the
running config whatever is passed: they are what the experiment is.

## What happens at a birth, and the history

`begin` calls `arrange()` first: it applies `moving`, `retuning` and `settling`, and notes
each as a `Change { generation, deed }` in `history()` (`crates/domain_experiment/src/history.rs`:
`Deed::Moved`, `Retuned { before, after }`, `Refounded { from }`, `Preserved(bool)`; `Place`
names a habitat without its geometry). `preserve` notes itself, only on a real change. All of
it is stored (`SAVE_FORMAT` 8). `move_to`, `adapted_here`, `retune`, `resettle` and `arrange`
live in `crates/domain_experiment/src/moves.rs`, preserving in
`crates/domain_experiment/src/preserve.rs`.

## Sound experiments, the last full house

- `crates/domain_experiment/src/sound.rs`: `limits` (the smallest and largest value of
  every numeric setting - the setup form in `game_app` reads them from here),
  `ExperimentConfig::check`, `Experiment::check` and `Experiment::admits`, with
  `Unsound::{Habitat, Setting, Population, History}`. Everything that comes from a file or
  a flag passes them (`infra_persistence::load`/`save`, the CLI). A new numeric setting
  gets its bounds here.
- Preserving (`crates/domain_experiment/src/preserve.rs`) keeps `full`: what the last
  generation everyone survived was born from. `arrange` forgets it when the habitat, the
  settings or the founders change. Without one, preserving keeps the generation culled
  last. `has_full_house()` says which.
- `crates/domain_experiment/tests/training.rs`: the proof for the corridor mazes. Random
  founders bring nobody home in the Catacombs; a lineage trained along
  `domain_habitat::lessons` (moves, the saved Evolies after an extinction, calm mutation at
  the end - only what a player can do) masters the Warren after 507 and the Catacombs after
  669 generations, seed 7. The numbers are pinned: a change to the random stream, to
  movement or to the corridor moves them - then find the seed again, do not loosen the test.
  The Minotaur (`domain_habitat::minotaur_lessons`, seed 1, lifespan 40 s, the maze learnt
  before the mutation is lowered) is mastered after 1815 generations. The file takes
  about 20 s in the test build, because the crates a tick runs through are optimized there
  too (`[profile.test.package.domain_simulation]` and its neighbours in `Cargo.toml`);
  without that it took three minutes.

