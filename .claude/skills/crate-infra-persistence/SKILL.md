---
name: crate-infra-persistence
description: Use when touching crates/infra_persistence - SaveGame, save/load, PersistenceError, the JSON save format. Symptoms - saves not loading, adding data to the save file, resuming experiments, format versioning.
paths:
  - "crates/infra_persistence/**"
---

# crate-infra-persistence (`infra_persistence`)

Save and load of what outlives a session. Depends on chronicle, achievements, `serde`,
`serde_json`, `thiserror`. No engine.

| File | Responsibility |
|---|---|
| `crates/infra_persistence/src/lib.rs` | `SaveGame { chronicle, achievements }`, `save`, `load`, `PersistenceError`. |
| `crates/infra_persistence/tests/save_load.rs` | Integration tests against real files. |

## Behaviour

- `save(path, &game)` writes compact JSON, replacing an existing file.
- `load(path)` -> `Ok(Some(game))`, `Ok(None)` when the file does not exist (a first start is
  not an error), `Err(Format)` for invalid content, `Err(Io)` for anything else.

## Invariants

- **Typed errors, never strings**: `PersistenceError::{Io, Format}` via `thiserror`. Callers
  decide what to tell the player.
- **A corrupt or unknown save is an error, never silently reset.** Losing 10 000 generations
  of chronicle to a "helpful" default would be the worst possible bug here.
- The format is whatever serde derives on the domain types - so field and variant names in
  `domain_chronicle` and `domain_achievements` are the format. See those crates' skills.
- No paths are chosen here; the caller passes them. (Where the save lives per platform is
  `game_app`'s decision, roadmap M2.)

## Known gaps (planned)

- No format version field yet - required before saves must survive an update.
- `save` is not atomic (no write-to-temp + rename). Add that before autosave lands.
- Resuming an experiment needs genomes + the random stream position: roadmap M4.

## Tests

Each test uses its own file under the system temp dir, named with the process id, removed by
a drop guard. Keep that pattern: tests run in parallel.
