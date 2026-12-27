---
name: crate-infra-store
description: Use when touching crates/infra_store or anything about the store the game is sold in - Steam, Steam achievements, the Workshop, the Storefront trait, the achievement table for the store, store-only features behind a build feature. Symptoms - "tell Steam about an achievement", adding the Steam SDK, an achievement that exists only with a store, publishing or downloading habitats.
paths:
  - "crates/infra_store/**"
---

# crate-infra-store (`infra_store`)

The store the game is sold in, as the game sees it. No dependency, inside the workspace or
outside: the game tells the store names, the store knows nothing of the game.

| File | Responsibility |
|---|---|
| `crates/infra_store/src/lib.rs` | `Storefront` (what the game tells a store: `unlock(name)`), `Offline` (no store: nothing happens), `connect()` (the store of this build - today always `Offline`). |

## How the game uses it

- `game_app` holds the store as the resource `Shop` (`crates/game_app/src/plugins/awards.rs`).
  `awards::greet` tells it every unlocked achievement at each start, `awards::record` each
  new one; both go through `session::told`, which names an achievement by
  `AchievementId::api_name()`.
- `AchievementId::api_name` (`crates/domain_achievements/src/id.rs`) is what a store keeps
  for a player. A test pins all of them: a new achievement gets a new name, an existing
  name never changes.
- `cargo run -p game_app -- --achievement-table` prints every achievement as a store lists
  it (JSON: `api_name`, `hidden`, `icon`, `icon_locked`, and name and description under
  Steam's name of each language) - `crates/game_app/src/table.rs`.

## Invariants

- **The game runs without a store.** Nothing waits for a store's answer, and telling it the
  same achievement twice changes nothing.
- **A store is an extra, behind a build feature of this crate.** Without the feature the
  game has no store-only achievements and no Workshop.
- **What comes from a store is a file from anywhere.** A downloaded habitat enters through
  `Library::import_habitat` (see the `crate-infra-persistence` skill), never around it.

## Not built yet

Steam itself: the SDK, a `Steam` implementation of `Storefront` behind a feature, the
Workshop (publish what `Library::share_habitat` writes, import what was subscribed) and the
store-only achievements (*Panspermia*). Verify the SDK crate against its current source
before writing against it; add it with the `credits` skill.
