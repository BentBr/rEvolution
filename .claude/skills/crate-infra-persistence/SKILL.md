---
name: crate-infra-persistence
description: Use when touching crates/infra_persistence - SaveGame, SaveSummary, Library, SavedHabitat, Settings, Career, save/load, PersistenceError, the JSON formats, save versioning. Symptoms - saves not loading or not listed, adding data to a save file, where files are stored, format or version mismatch, custom habitats missing from the setup.
paths:
  - "crates/infra_persistence/**"
---

# crate-infra-persistence (`infra_persistence`)

Save and load of what outlives a session. Experiments, achievements and the career are binary
(`.revo`: `postcard`, gzip-compressed with `flate2`); custom habitats and the settings are
JSON (decided 2026-12-23: JSON for simplicity where files are small). `SaveSummary::bytes` is the size on disk.
Depends on experiment, simulation, habitat, achievements, i18n, `serde`, `serde_json`,
`postcard`, `flate2`, `thiserror`, `dirs`. No engine.

| File | Responsibility |
|---|---|
| `crates/infra_persistence/src/lib.rs` | `SaveGame`, `SaveSummary`, `Career`, `fingerprint`, `SAVE_FORMAT`, `ACHIEVEMENTS_FORMAT`, `CAREER_FORMAT`, `HABITAT_FORMAT`, `SETTINGS_FORMAT`, `GAME_VERSION`, `save`, `load`, `summary`, `PersistenceError`; JSON for habitats and settings. |
| `crates/infra_persistence/src/binary.rs` | The binary layout: header (`rEvo`, format, flags) + postcard body + seal; `encode`, `read`, `read_head`, `write`, `is_outdated` - each takes the format number of the kind of file. |
| `crates/infra_persistence/src/library.rs` | `Library` (the data folder): `save_game`, `games`, `settings`, `save_settings`, `achievements`, `save_achievements`, `career`, `save_career`, `discard_outdated`; `Unlocked` (achievement -> moment); `file_stem`. |
| `crates/infra_persistence/src/paths.rs` | `file_stem` (the file name of a name), `files` (what a folder holds, sorted), `has_extension`. |
| `crates/infra_persistence/src/habitat_file.rs` | `HabitatFile`: a custom habitat as its JSON file holds it (game version, seal, mastered), `sealed` to write, `opened` to check and read; the habitats of a `Library`: `save_habitat`, `note_mastered`, `habitats`, `delete_habitat` (only a listed habitat's file; `NotFound` otherwise). A file carries `created` and `updated` (`#[serde(default)]`, set from `Library::dated(now)`; a library without a date writes none). |
| `crates/infra_persistence/src/seal.rs` | `digest` (the checksum of every sealed file and of the settings code) and `replace`: write beside the file, read back, check, only then rename over it. |
| `crates/infra_persistence/src/settings.rs` | `Settings`, `DisplayMode`, `Volume`, `RESOLUTIONS`, `WINDOW_MIN`/`WINDOW_MAX`, `UI_SCALE_MIN`/`UI_SCALE_MAX`, `checked`. |
| `crates/infra_persistence/tests/save_load.rs` | Integration tests against real files: saves, the pinned layout, habitats, removing other formats. |
| `crates/infra_persistence/tests/player_files.rs` | The same for what belongs to the player: settings, achievements, career, fingerprint. |
| `crates/infra_persistence/tests/founders.rs` | A save keeps the chosen founders (inside the experiment) and `random_for_good`. |

## What a save holds

`SaveGame { format, game_version, name, generations, experiment, in_progress, achievements, random_for_good }`.
`random_for_good` is the player's answer "random founders, without asking again" after an
extinction of this experiment; `SaveGame::new` sets it to `false`, `game_app` fills it in.
`experiment` is the whole `Experiment` (settings, habitat, random stream, waiting population,
chronicle, survivor census, the chosen founders); `in_progress` is the generation on screen at its tick. Loading
both continues **exactly** as the unsaved experiment would have
(`a_saved_lab_loads_back_at_the_same_tick_and_evolves_identically` in `game_app`).

## Versioning

- **Every kind of binary file has its own format number**: `SAVE_FORMAT` (10) for saves,
  `ACHIEVEMENTS_FORMAT` (2) for `achievements.revo`, `CAREER_FORMAT` (3) for `career.revo`.
  Raising one does not touch the other kinds: a change to what a save holds keeps the
  unlocked achievements.
- `SAVE_FORMAT` says whether a save can be read. `load` refuses another format
  with `PersistenceError::Incompatible { found, supported }` - never a guess.
- `GAME_VERSION` is `CARGO_PKG_VERSION`: the workspace version in the root `Cargo.toml`,
  maintained by release-please (`git` skill). It is recorded for the player and for support;
  it does not decide compatibility.
- **Raise `SAVE_FORMAT` when an old file can no longer be read**: any field added, removed,
  moved or retyped inside what a save holds (see the invariants), a changed meaning, or a
  change to the random stream (the saved stream position would then continue differently).
  A raised format is a breaking-change commit (`feat!` / `fix!`).

## The library folder

`Library::in_platform_folder()`:

| System | Folder |
|---|---|
| macOS | `~/.rEvolution` |
| Windows | `Saved Games\rEvolution` in the user's folder |
| elsewhere | `dirs::data_dir()/rEvolution` |

Inside: `saves/name.revo`, `habitats/name.json` (`SavedHabitat { format, name, description,
habitat }`; the description is optional text of the player and reads as empty from files
without it, so the format number stayed), `settings.json`, `achievements.revo`
(unlocked achievements over all experiments, each with the date and time it was unlocked)
and `career.revo` (`Career { adapted }`: the `fingerprint` of every experiment that reached
total adaptation - what the achievements counting experiments read). `game_app` can override the folder with `--data-dir`. Files written to
an earlier location are not moved.
File names come from `file_stem(name)`: lower-case letters and digits, everything else a
dash - so a typed name can never leave the folder. Same stem = same file = replaced.

## Invariants

- **The binary layout has no field names and no defaults.** Adding, removing, moving or
  retyping a field anywhere inside `SaveGame` (the whole `Experiment`) changes it.
  **Then raise `SAVE_FORMAT`** (and `ACHIEVEMENTS_FORMAT` or `CAREER_FORMAT` when `Unlocked`
  or `Career` change shape). The test
  `the_binary_layout_is_pinned_to_the_save_format` fails until you do and update its value.
  `#[serde(default)]`, `flatten` and `untagged` do nothing or fail here - do not rely on them.
- **Another format is removed, not migrated.** `Library::discard_outdated` (called once at
  start by `game_app`) deletes saves, achievements and the career that are not in the
  current format of their kind. It never touches habitats, settings or files
  that are not ours. This is a decision, not an accident: see the concept.
- `SaveSummary` is read as the leading part of a save (`format`, `game_version`, `name`,
  `generations`): keep those four fields first in `SaveGame`. `binary::read_head` unpacks
  only the first 64 KiB for it (the checksum still covers the whole file), so a list of
  saves does not unpack every experiment.
- **Typed errors, never strings**: `PersistenceError::{Io, Format, Encoding, Incompatible, Damaged}`. Callers
  decide what to tell the player.
- **Loading one file never guesses.** Corrupt or foreign content is an error.
- **Listings skip what they cannot read** (`games`, `habitats`): one broken file must not
  hide the others. `habitats` also drops habitats that fail `Habitat::validate`, so a
  hand-edited file cannot bring a tunnel-thin barrier into the game.
- `settings()`, `achievements()` and `career()` fall back to the defaults on any problem: a
  broken file must not keep the game from starting.
- **An achievement is stored as its position in `AchievementId`** - appending a variant
  keeps every file readable, moving one would not
  (`an_achievement_is_stored_as_its_position_which_never_changes`).
- `fingerprint(&ExperimentConfig)` is FNV-1a over the stored form of the settings: the same
  on every machine. A release that changes what the settings hold changes the numbers, so
  an experiment adapted before and after it counts twice.
- Habitats and settings (JSON): field and variant names are the format; `HABITAT_FORMAT`
  and `SETTINGS_FORMAT` guard it.
- `Settings` (`crates/infra_persistence/src/settings.rs`: language, `language_from_system`
  - true without a file, false in a file that does not have it: there a language was chosen -, `DisplayMode`,
  window size, interface scale, three sound `Volume`s) is `#[serde(default)]`: a new
  setting needs a default and no format bump, older files keep loading. `settings()`
  returns them `checked()` - every value inside what the game offers (a window size
  between `WINDOW_MIN` and `WINDOW_MAX` - one of `RESOLUTIONS` or the size of a window
  resized by hand -, `UI_SCALE_MIN`..`UI_SCALE_MAX`, 0..100).

## Habitats to and from others
- `crates/infra_persistence/src/market.rs`, for a store: `Library::stage_habitat` lays a
  saved habitat out alone in `market/<stem>/` with its picture beside the folder (`Staged`),
  `note_shared(name, item)` keeps the store's number for it in the habitat file
  (`SavedHabitat.item`, not under the seal, kept when the habitat is changed), and
  `import_delivery(folder, item)` takes the first habitat file of a folder in through the
  checks of `import_habitat` (`exchange::foreign`, then `Library::take_in`). An imported
  habitat keeps the item it came as; the same item with other content renews it in place
  (`Imported::Renewed`, not mastered any more). Changed by the player it becomes their own
  and loses the item.

- `crates/infra_persistence/src/exchange.rs`: `Library::share_habitat(name, &Palette)` writes
  the saved habitat - as nobody has mastered it - and its picture into `shared/` (`SHARED`)
  and returns the folder. `Library::import_habitat(path)` answers `Imported::Added(name)`
  or `Imported::Known(name)` (the very habitat is there already) or `Imported::Renamed { name, wanted }` (the name was taken); a taken file name gets
  the next free number (`free_name`).
- **Import trusts nothing.** A plain file (no folder, pipe, device) of at most 1 MiB, the
  habitat format, a seal that is there and fits, everything `HabitatFile::opened` asks, no
  invisible signs in name or description (`is_invisible`), and a habitat the creator could
  have made (`creator_made`: the standard size, every zone and piece finite, with a size,
  inside the bounds - JSON can hold `1e39`, which reads as infinity). The game then writes
  its own file; nothing of the foreign one is kept. A new way in (the Workshop) goes
  through `import_habitat`, never around it.
- `SavedHabitat::imported` marks a habitat from somebody else. It is kept while the habitat
  stays as it is and dropped when it is changed and saved; it joins the seal only when
  true, so files sealed before it existed still fit.
- `crates/infra_persistence/src/preview.rs`: `pixels` and `png` draw a habitat as plain
  colours, 640 x 360 (`PREVIEW_WIDTH`, `PREVIEW_HEIGHT`), north at the top; the PNG is
  written by hand with `flate2` (no picture crate).

## Sealed, checked, written safely

- **Seal.** Every binary file ends in 8 bytes: `seal::digest` over everything before
  them; bit 1 of the flags byte says so (bit 0: gzip). A sealed file whose checksum does
  not fit, with unknown flags, or one that unpacks to more than 512 MiB is `Damaged`. A
  file without the seal bit is of an earlier build and is still read. A habitat file
  carries `game_version` and `seal` (hex, over format, version, name, description,
  habitat, mastered); a file without `seal` is read, one whose seal does not fit is not
  offered. JSON files over 1 MiB are not read.
- **The seal is a checksum, not a signature.** The game is one offline program: whatever
  it computes, anybody can. The seal catches accidents and casual edits. What makes a
  file from elsewhere harmless is the check below.
- **Everything read is checked.** `load` and `save` run `Experiment::check`
  (`domain_experiment`, `crates/domain_experiment/src/sound.rs`: every setting within
  `limits`, every habitat valid, populations and genomes no larger than the game makes
  them), `Experiment::admits` for the generation on screen, and the name (64 characters,
  no control characters): otherwise `Damaged`. `habitats()` drops files with names or
  descriptions too long, more than 256 pieces of a kind, or a habitat that fails
  `Habitat::validate`.
- **A file is replaced only by one that was read back and found good.** `binary::write`
  and `write_json` go through `seal::replace`: the bytes are written to `name.tmp` beside
  the file, synced, read back, compared, decoded and (saves) checked; only then renamed
  over the old file. If anything fails the old file stays and the draft is removed.
- **A custom habitat can be mastered.** `SavedHabitat::mastered` (JSON, default false);
  `Library::note_mastered(name, habitat)` sets it if the file still holds that very
  habitat; `save_habitat` keeps it when the habitat is saved again unchanged and drops it
  when the geometry changed.

## Known gaps

- No migration of older formats yet (`docs/concept/12-open-questions.md`).

## Tests

Each test uses its own folder under the system temp dir, named with the process id, removed
by a drop guard. Keep that pattern: tests run in parallel.

## Career format 3, settings

- `Career` holds `adapted`, `mastered` (built-in habitats), `patience`, `half_home` and
  `explained` (the steps of the opening the game has explained, by number):
  `CAREER_FORMAT = 3`. A career file of an older format counts as none, like any unreadable one.
- Settings hold nothing about extinctions: the answer to the question after one belongs
  to one experiment (see `crate-game-app`). A settings file that still has the old
  `after_extinction` line is read as it is; the line goes with the next save.
  `Library::latest_game()` is the save written last, by the time of its file, unopened.
- `Settings::everything_open` (JSON, default `false`): the switch that shows the whole game
  at once. Older settings files get the default; the settings format did not change.
- `Settings::ask_unsaved` (JSON, default `true` through `Settings::default()`): whether the
  game asks before unsaved generations are lost. An older file without it counts as on.
