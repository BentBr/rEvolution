---
name: crate-infra-persistence
description: Use when touching crates/infra_persistence - SaveGame, SaveSummary, Library, SavedHabitat, Settings, save/load, PersistenceError, the JSON formats, save versioning. Symptoms - saves not loading or not listed, adding data to a save file, where files are stored, format or version mismatch, custom habitats missing from the setup.
paths:
  - "crates/infra_persistence/**"
---

# crate-infra-persistence (`infra_persistence`)

Save and load of what outlives a session: experiments, custom habitats, settings. JSON;
saved experiments gzip-compressed (`.json.gz`, `flate2`). `save` compresses when the file name
ends in `.gz`; `load` and `summary` read both. `SaveSummary::bytes` is the size on disk.
JSON stays on purpose: it tolerates added fields, which the save-compatibility rule needs.
Depends on experiment, simulation, habitat, achievements, i18n, `serde`, `serde_json`,
`thiserror`, `dirs`. No engine.

| File | Responsibility |
|---|---|
| `crates/infra_persistence/src/lib.rs` | `SaveGame`, `SaveSummary`, `SAVE_FORMAT`, `GAME_VERSION`, `save`, `load`, `summary`, `PersistenceError`. |
| `crates/infra_persistence/src/library.rs` | `Library` (the data folder): `save_game`, `games`, `save_habitat`, `habitats`, `settings`, `save_settings`, `achievements`, `save_achievements`; `Unlocked` (achievement -> moment); `file_stem`. |
| `crates/infra_persistence/tests/save_load.rs` | Integration tests against real files. |

## What a save holds

`SaveGame { format, game_version, name, generations, experiment, in_progress, achievements }`.
`experiment` is the whole `Experiment` (settings, habitat, random stream, waiting population,
chronicle, survivor census); `in_progress` is the generation on screen at its tick. Loading
both continues **exactly** as the unsaved experiment would have
(`a_saved_lab_loads_back_at_the_same_tick_and_evolves_identically` in `game_app`).

## Versioning

- `SAVE_FORMAT` (a number) says whether a file can be read. `load` refuses another format
  with `PersistenceError::Incompatible { found, supported, game_version }` - never a guess.
- `GAME_VERSION` is `CARGO_PKG_VERSION`: the workspace version in the root `Cargo.toml`,
  maintained by release-please (`git` skill). It is recorded for the player and for support;
  it does not decide compatibility.
- **Raise `SAVE_FORMAT` when an old file can no longer be read**: a renamed or removed field,
  a changed meaning, or a change to the random stream (the saved stream position would then
  continue differently). Adding a field with `#[serde(default)]` does not need it.
  A raised format is a breaking-change commit (`feat!` / `fix!`).

## The library folder

`Library::in_platform_folder()`:

| System | Folder |
|---|---|
| macOS | `~/.rEvolution` |
| Windows | `Saved Games\rEvolution` in the user's folder |
| elsewhere | `dirs::data_dir()/rEvolution` |

Inside: `saves/`, `habitats/`, `settings.json`, `achievements.json` (unlocked achievements
over all experiments, each with the date and time it was unlocked; the earlier plain list is
still read, its moments are unknown). `game_app` can override the folder with `--data-dir`. Files written to
an earlier location are not moved.
File names come from `file_stem(name)`: lower-case letters and digits, everything else a
dash - so a typed name can never leave the folder. Same stem = same file = replaced.

## Invariants

- **Typed errors, never strings**: `PersistenceError::{Io, Format, Incompatible}`. Callers
  decide what to tell the player.
- **Loading one file never guesses.** Corrupt or foreign content is an error.
- **Listings skip what they cannot read** (`games`, `habitats`): one broken file must not
  hide the others. `habitats` also drops habitats that fail `Habitat::validate`, so a
  hand-edited file cannot bring a tunnel-thin barrier into the game.
- `settings()` and `achievements()` fall back to the defaults on any problem: a broken file
  must not keep the game from starting.
- The format is whatever serde derives on the domain types - their field and variant names
  are the format. See those crates' skills.

## Known gaps

- `save` is not atomic (no write-to-temp + rename). Add that before autosave lands.
- No migration of older formats yet (`docs/concept/12-open-questions.md`).

## Tests

Each test uses its own folder under the system temp dir, named with the process id, removed
by a drop guard. Keep that pattern: tests run in parallel.
