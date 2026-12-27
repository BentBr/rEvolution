---
name: crate-domain-achievements
description: Use when touching crates/domain_achievements - AchievementId, titles, or unlock rules (earned). Symptoms - adding an achievement, one that unlocks too early or never, save files failing to load after an achievement change.
paths:
  - "crates/domain_achievements/**"
---

# crate-domain-achievements (`domain_achievements`)

Milestones and when they unlock. Depends on `domain_chronicle`, `domain_habitat` and `serde`. The rules are
in `crates/domain_achievements/src/lib.rs`, `AchievementId` with its titles in
`crates/domain_achievements/src/id.rs` (re-exported from the crate root). Full list, built and planned:
`docs/concept/09-achievements.md`.

40 achievements, two of them only at a store that carries habitats
(`AchievementId::needs_store`: *Panspermia*, *Invasive Species*; `Player.store` is `None`
without one, and then they are not earned and the *Tree of Life* does not ask for them),
of two kinds (`AchievementId::is_of_the_player` tells them apart):

- **Of an experiment**: `earned(&Chronicle) -> BTreeSet<AchievementId>` returns everything the
  chronicle has earned. `Progress` is the same, kept up to date: `Progress::of(chronicle)`,
  then `observe(record)` for every further generation and `earned()` - so a long experiment
  is not read again from the start after each generation. `is_adapted()` says whether a
  total adaptation was seen.
- **Of the player**: `earned_by_player(&Player, &unlocked)`. `Player { mastered, opened, habitats, adapted,
  unpaused_seconds }` is what the window knows beyond one experiment: the built-in habitats
  mastered, whether the whole game is open, saved custom habitats,
  experiments that reached total adaptation, seconds of simulating without a pause.
  *Tree of Life* is earned when every other variant of `ALL` is unlocked or earned now.

**Every achievement proves that it can be earned.** A new variant needs an arm in two
`match`es without a catch-all - the tests do not compile without them:
`witness(id)` in `crates/domain_achievements/src/witness.rs` (the shortest history under the
rules; the test also checks that one step less does not earn it) and `route(id)` in
`crates/game_app/src/reachable.rs` (a real experiment, simulated until it earns it - even 100 000
generations; the two largest read a tenth of their number ten times, `Route::TenTimes`).

Not built, so without a variant: *Red in Tooth and Claw* (planned M3; the record's `eaten` it needs is now filled) and
*Panspermia* (waits for Steam).

## Design rule

**An achievement of an experiment is a pure function of its chronicle.** Nothing depends on
wall-clock time, input, or session state. Consequences: unlocking is deterministic and
unit-testable, and loading an old chronicle awards everything it earned - nothing can be missed.
An achievement of the player is a pure function of `Player` and the unlocked set; this crate
never reads a clock - `unpaused_seconds` is handed in by `game_app`.

If an idea needs data the chronicle does not have (gene frequencies, kills, settings), the
data goes into `crate-domain-chronicle` first. Do not add side channels.

## Invariants

- `AchievementId::api_name` is the name a store keeps for a player (`MASTERED_THE_WALL`): pinned
  by a test, never changed; a new achievement gets a new one (see `crate-infra-store`).

- **The position of a variant is the file format.** `achievements.revo` and the saves are
  binary and store which variant it is as its position in the enum. **Append new variants at
  the end; never reorder, rename or remove one** - a moved variant would turn one unlocked
  achievement into another (`an_achievement_is_stored_as_its_position_which_never_changes`
  in `crates/infra_persistence/tests/player_files.rs`). Appending changes neither format.
- `AchievementId::ALL` lists every variant exactly once (tested); its order is the order on
  the screen and is free. The `match` in `Progress::has` and `title` is exhaustive - no `_`
  arm, so a new variant cannot be forgotten.
- Titles are unique (tested).
- Thresholds are named constants at the top of the file.

## Adding one

1. Append the variant to the enum, and add it to `ALL` (bump the array length).
2. Fill in `title` and `Progress::has`; the compiler points at both. If the rule needs more
   than the latest record, `Progress::observe` collects it. An achievement of the player
   is `false` in `has`, listed in `is_of_the_player`, and gets its rule in `earned_by_player`.
3. Test **both sides of the threshold** with the `has(&[(population, survivors), ..], id)`
   helper, or `with(record, id)` for one hand-built record.
4. Its title and text in `domain_i18n`, its badge in `assets/badges` and its card in
   `crates/game_app/src/shell/awards.rs`.
5. Move its row from *Planned* to *Built* in `docs/concept/09-achievements.md`.

## Habitats, Cosmopolitan, Ontogeny

- `AchievementId::Mastered(HabitatId)`: one per built-in habitat, stored as its position
  (23) followed by the habitat's. `Cosmopolitan` (24), `Ontogeny` (25), `Extremophile` (26: a habitat of `Level::Deadly` mastered, `Mastered::has_any_of`). 38 in all.
- All three are of the player: `Player::mastered` (`Mastered::of(habitats)`) and
  `Player::opened`. The crate depends on `domain_habitat` for this - a deliberate rule in
  `crates/arch_tests/src/rules.rs`.
- `Progress::generations()` and `Progress::half_home()` (half of a full population survived
  a generation) feed the opening, not an achievement.
- The route of a habitat achievement is `Route::Master` in
  `crates/game_app/src/reachable.rs`: experiments one after the other, each founded by the
  Evolies of the one before, each run until total adaptation.
