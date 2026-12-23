---
name: crate-domain-habitat
description: Use when touching crates/domain_habitat - Habitat geometry, nursery/refuge/barriers, spawn points, movement and sliding (travel), or the built-in presets (HabitatId - Open Plain, The Wall, Chicane). Symptoms - adding a habitat, Evolies tunnelling through or sticking to walls, refuge or nursery placement.
paths:
  - "crates/domain_habitat/**"
---

# crate-domain-habitat (`domain_habitat`)

The world one generation lives in. Depends on `domain_math` and `domain_prng`.
Concept: `docs/concept/04-generation.md`.

| File | Responsibility |
|---|---|
| `crates/domain_habitat/src/lib.rs` | `Habitat`: bounds, nursery, refuge, barriers; `is_passable`, `shelters`, `spawn_point`, `travel`. |
| `crates/domain_habitat/src/presets.rs` | `HabitatId` with `ALL`, `name`, `slug`/`from_slug`, `build`. |

## Rules

- Coordinates are habitat units, 1600 x 900, `+x` east, `+y` north. Screen mapping is
  `game_app`'s business.
- `travel(from, delta)` slides: full step, else the east-west part, else the north-south part,
  else stay. Evolies never end up inside a barrier or outside the bounds.
- `spawn_point` draws two `unit()` values (u then v). It is the game's *environmental
  variance*: identical genomes start in different places.

## Invariants

- **Barriers are at least 40 units thick** and the stride is 6 (`domain_experiment::STRIDE`), so
  one step can never jump a wall. The preset test `every_preset_is_well_formed` enforces the
  thickness; if you raise the stride, revisit it.
- Nursery and refuge lie inside the bounds, their centres are passable, and they do not overlap.
- In the three starter presets the refuge **reaches the east edge**, so "keep running east"
  ends inside it. A free-standing refuge (must stop in time) is a deliberate later difficulty
  step - do not shrink the starter refuges.

## Adding a habitat

1. Add the variant to `HabitatId` and to `ALL`; the exhaustive matches in `name`, `slug` and
   `build` then fail to compile until filled in.
2. The well-formedness and slug tests cover it automatically via `ALL`.
3. `every_built_in_habitat_can_be_adapted_to` in `crates/domain_experiment/tests/evolution.rs`
   must still pass - a habitat nothing can adapt to is a bug, not a challenge.
4. Document it in `docs/concept/04-generation.md` and the ladder in `docs/concept/08-goals.md`.
