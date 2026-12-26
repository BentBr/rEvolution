---
name: crate-domain-habitat
description: Use when touching crates/domain_habitat - Habitat geometry, nursery/refuge/barriers, impediments, tar pits, spawn points, movement and sliding (travel), or the built-in presets (HabitatId - Open Plain, The Wall, Chicane). Symptoms - adding a habitat, Evolies tunnelling through or sticking to walls, refuge or nursery placement.
paths:
  - "crates/domain_habitat/**"
---

# crate-domain-habitat (`domain_habitat`)

The world one generation lives in, and the draft the habitat creator edits. Depends on
`domain_math`, `domain_prng`, `serde`.
Concept: `docs/concept/04-generation.md`.

| File | Responsibility |
|---|---|
| `crates/domain_habitat/src/lib.rs` | `Habitat`: bounds, nursery, refuge, barriers, impediments, tar pits (`with_tar_pits`); `is_passable`, `shelters`, `impedes`, `harms`, `pace_factor`, `spawn_point`, `travel`, `validate` -> `HabitatFlaw`. |
| `crates/domain_habitat/src/draft.rs` | `HabitatDraft`: `place`, `pick`, `move_by`, `remove`, `pieces`, `build`; `PieceKind`, `PieceId`; `STANDARD_WIDTH`/`HEIGHT`. |
| `crates/domain_habitat/src/presets.rs` | `HabitatId` with `ALL`, `name`, `slug`/`from_slug`, `build`. |

## Rules

- Coordinates are habitat units, 1600 x 900, `+x` east, `+y` north. Screen mapping is
  `game_app`'s business.
- `travel(from, delta)` slides: full step, else the east-west part, else the north-south part,
  else stay. Evolies never end up inside a barrier or outside the bounds.
- An **impediment** does not block: inside one, `pace_factor` is `IMPEDIMENT_PACE` (0.35),
  outside 1.0. The simulation multiplies an Evoly's pace by it, judged at where it stands.
- A **tar pit** is a second list of rectangles (`tar_pits`). It slows exactly like an
  impediment (`impedes` and `pace_factor` include it) and `harms(point)` is true inside
  one. `TAR_PIT_SECONDS` (2) is how long an Evoly lasts in tar; the counting and the death
  are `domain_simulation`'s business. Of the built-in habitats Tar Fields and The Gauntlet have them.
- The draft knows the piece as `PieceKind::TarPit`: placed, moved, erased and built like an
  impediment.
- `spawn_point` draws two `unit()` values (u then v). It is the game's *environmental
  variance*: identical genomes start in different places.

## Invariants

- **Barriers are at least 40 units thick** and the stride is 6 (`domain_experiment::STRIDE`), so
  one step can never jump a wall. `Habitat::validate` enforces the thickness
  (`MIN_BARRIER_THICKNESS`) for presets (`every_preset_passes_validation`), for drafts
  (`HabitatDraft::build`) and for habitats loaded from disk. If you raise the stride, revisit it.
- Nursery and refuge lie inside the bounds, their centres are passable, and they do not overlap.
- **Every way a habitat enters the game goes through `validate`.** A new rule for habitats
  is a new `HabitatFlaw` variant, its check, and its message in `domain_i18n`.
- `validate` does not check that the refuge is reachable - deliberately; see
  `docs/concept/12-open-questions.md`.
- `Habitat` is serialized into saves and habitat files: add fields with `#[serde(default)]` (habitat files are JSON and are kept; `tar_pits` was added that way), and raise `SAVE_FORMAT` as well: the same type is inside the binary saves.
- In the starter presets the refuge **reaches the east edge**, so "keep running east"
  ends inside it. A free-standing refuge (must stop in time) is a deliberate later difficulty
  step - do not shrink the starter refuges.

## Adding a habitat

1. Add the variant to `HabitatId` and to `ALL`; the exhaustive matches in `name`, `slug` and
   `build` then fail to compile until filled in.
2. The validation and slug tests cover it automatically via `ALL`. Give it a translated name:
   `preset_name` in `crates/game_app/src/shell/form.rs` and a `Msg` in `domain_i18n`.
3. `every_built_in_habitat_can_be_adapted_to` in `crates/domain_experiment/tests/evolution.rs`
   must still pass - a habitat nothing can adapt to is a bug, not a challenge.
4. Document it in `docs/concept/04-generation.md` and the ladder in `docs/concept/08-goals.md`.

## Levels and the built-in habitats

`crates/domain_habitat/src/presets.rs`: `HabitatId` has twelve variants (Open Plain, The Mire,
The Wall, Chicane, The Island, The Maze, Tar Fields, The Gauntlet, The Labyrinth, The Warren,
The Catacombs, The Minotaur - the Gauntlet and the Labyrinth are the habitat before them with one more obstacle at the refuge, proven only with
founders that know that habitat: `crates/domain_experiment/tests/evolution.rs`) and `HabitatId::level()` files each
under a `Level` (Easy to Deadly, seven; `Level::below()`).

`crates/domain_habitat/src/corridor.rs`: the corridor maze. `corridor(&[Turn])` builds a
narrow way east crossed by up to five walls (`Turn { gap, shelf }`: the gap alternates
south, north; a shelf of at least `Turn::THINNEST` makes a dead end). The Warren (three
walls, Ultra) and the Catacombs (four, Deadly) are built from it. They are **not** adapted
to by random founders or by Evolies of another built-in habitat: `lessons(walls)` is the
row of training grounds that is known to work (a new wall first wide open, then narrower,
then its dead end growing), proven in `crates/domain_experiment/tests/training.rs` with a
fixed seed. Changing a number in `corridor.rs` changes those proofs: rerun them. A level opens when a habitat of the level
below is mastered (`domain_opening`).

`crates/domain_habitat/src/maze.rs`: The Minotaur (Deadly), a real maze of five by four
chambers. `WALLS` are its twelve walls and one scaffold, each with the end it grows from;
`LESSONS` says which wall changes to which share of its length from ground to ground;
`minotaur_lessons()` are the 33 training grounds, `minotaur()` the maze. The order of the
lessons matters (the south-east corner is shut before the scaffold goes, or the lineage
walks out along the south edge), and so do the fine steps of the wall that forces the way
west. Proven in the same test file, seed 1 with a lifespan of 40 seconds.

- `HabitatId` is stored by position in saves, the career and the achievements: append new
  variants at the end, never reorder.
- A new built-in habitat needs: its level, name and slug here; its name and one-line text in
  `domain_i18n` (ten languages); the arms in `crates/game_app/src/shell/field.rs` and
  `crates/game_app/src/shell/rows.rs`; a badge and the arm in
  `crates/game_app/src/plugins/cards.rs`; and its proof in
  `crates/game_app/src/reachable.rs` (`mastery`): a real experiment that masters it.
- A habitat without a first survivor cannot be learnt: the cull has nothing to select. The
  Maze is the Chicane plus one wall for that reason. Measure before filing a habitat.
