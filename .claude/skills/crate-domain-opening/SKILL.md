---
name: crate-domain-opening
description: Use when touching crates/domain_opening - Step, Feature, Feats, Deed, is_open, FIRST_SEED, PATIENCE - or anything about the game opening step by step. Symptoms - a menu entry, setting, speed or habitat that is missing or shows too early, a new feature that needs a step, a locked habitat, the "everything open" switch, the first experiment's seed, the Ontogeny achievement.
paths:
  - "crates/domain_opening/**"
---

# crate-domain-opening (`domain_opening`)

The game starts with one habitat and one button and opens step by step. This crate says
what is open; it stores nothing and draws nothing. Depends on `domain_habitat` only. All in
`crates/domain_opening/src/lib.rs`. Concept: `docs/concept/15-the-game.md`; the designer's
side (callouts, screens): `docs/design/the-game.md`.

| Item | Role |
|---|---|
| `Deed` | Something done once in any experiment: `Generation`, `Refuge`, `Patience`, `HalfHome`. |
| `Feats` | What the player has done: `deeds`, `mastered` (built-in habitats), `everything` (the switch). |
| `Step` | `Start`, `Achievements`, `Genes`, `Time`, `Saves`, `Habitats`, `Mutation`, `Lineage`, `Traits` - numbers 0 to 8. |
| `Step::earned(feats)` | The last of an unbroken row of steps whose conditions are met. Ignores the switch. |
| `Step::of(feats)` | What the game shows: the earned step, or `Step::LAST` with the switch. |
| `Feature` | A part of the game that is not there from the start; `Feature::step()` says which step opens it. |
| `is_open(habitat, feats)` | The Open Plain always; from `Step::Habitats` on every level of which the level below has a mastered habitat. |
| `FIRST_SEED` | `TIDEPOOL74`: the seed of every experiment before the seed line opens. |
| `PATIENCE` | 10 generations: the deed behind `Step::Time`. |

## Who uses it

- `crates/game_app/src/shell/steps.rs` builds the `Feats` from the achievements and the
  career (`infra_persistence::Career`), filters screens, lines of the setup and habitats, and
  stages the experiment that is started (`Shell::staged`: seed, habitat, traits at 0 %).
- `crates/game_app/src/plugins/playback.rs` and `crates/game_app/src/plugins/press.rs`
  hide the keys and buttons of the run that are not open yet.
- `crates/game_app/src/session.rs` (`note_progress`) writes the facts into the career.
- `domain_achievements` knows nothing of this crate: `Player::opened` is filled by the shell
  with `Step::earned(..) == Step::LAST`.

## Invariants

- **A pure function of what was done.** No stored step: remove an achievement or the career
  and the game closes again. The switch never earns anything (`Step::earned`).
- **A step keeps what the steps before it opened**, and a step needs every step before it.
- **Every step after the first opens something** and every `Feature` has exactly one step
  (a `match` without a catch-all).
- **Every level can be opened**: `domain_habitat` tests that a level in use has a habitat on
  the level below.
- What is not open is not shown - never greyed out. The one exception is a locked habitat in
  the picker, which shows its level and what opens it.
- The table of the first experiment (`FIRST_SEED`) is pinned by a test in
  `crates/game_app/src/session.rs`. A change to the random stream moves it: then the
  concept's table and the designer's callouts have to move too.

## Adding something that opens later

Add a `Feature`, give it its step in `Feature::step` and in `Feature::ALL`, and ask
`Shell::shows(feature)` where it is drawn and where its action is handled - both, or a key
still does what its hidden button would. Changing which step opens what is a change to
`docs/concept/15-the-game.md` in the same commit.
