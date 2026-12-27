---
name: crate-infra-store
description: Use when touching crates/infra_store or anything about the store the game is sold in - Steam, Steam achievements, the Workshop, the Storefront trait, the steam feature, the achievement table for the store, store-only achievements. Symptoms - "tell Steam about an achievement", publishing or downloading habitats, libsteam_api not found, steam_appid.txt, an achievement that exists only with a store.
paths:
  - "crates/infra_store/**"
---

# crate-infra-store (`infra_store`)

The design, the state and the steps at Steam: `docs/concept/16-steam.md`. Keep it current.

The store the game is sold in, as the game sees it. It depends on no crate of the
workspace: the game tells the store names and folders, the store knows nothing of the game.

| File | Responsibility |
|---|---|
| `crates/infra_store/src/lib.rs` | `Storefront` (`unlock`, `shares_habitats`, `publish(Offer)`, `news() -> Vec<News>`, `arrivals() -> Vec<Arrival>`, `subscribed() -> Vec<u64>`, `unsubscribe(item)` answered by `News::Unsubscribed { item, done }`), `Offline` (no store: nothing happens), `connect()`. |
| `crates/infra_store/src/steam.rs` | Only with the feature `steam`: `Steam` over the `steamworks` crate. Answers of Steam land in an inbox that `news` empties after `run_callbacks`. |

## Building for Steam

```bash
cargo build --release -p game_app --features steam
```

- `scripts/package-steam.sh` (`rdt package-steam`) builds it and lays it out in `target/steam`
  with the library; `scripts/steam-icons.sh NAME=badge` renders the two Steam pictures of an
  achievement into `packaging/steam/achievements` (a test in `crates/game_app/src/table.rs`
  wants both for every achievement).
- The executable then needs Valve's library **beside it**: `libsteam_api.dylib` (macOS),
  `steam_api64.dll` (Windows), `libsteam_api.so` (Linux). The build puts it under
  `target/<profile>/build/steamworks-sys/<hash>/out/`; packaging has to copy it.
- `connect()` gives `Steam` only when Steam runs and knows the game: started from Steam, or
  with a `steam_appid.txt` (one line, the app id; never committed) in the working folder.
  Otherwise it gives `Offline` and the build behaves like the one without the feature.
- The gate's clippy runs with `--all-features`, so the Steam code is always linted; the
  tests run without the feature.

## How the game uses it

- `game_app` holds the store as the resource `Shop` (`crates/game_app/src/plugins/awards.rs`).
  `awards::greet` tells it every unlocked achievement at each start, `awards::record` each
  new one (`told` in `crates/game_app/src/trade.rs`), by `AchievementId::api_name()` (pinned by a test: never change one).
- `shares_habitats()` switches the game to `Carrier::Store`: the creator shares through the
  Workshop, subscribed habitats come in by themselves (`crates/game_app/src/plugins/market.rs`),
  dropped files are ignored, and the two store-only achievements exist.
- `cargo run -p game_app -- --achievement-table` prints every achievement as a store lists
  it (`crates/game_app/src/table.rs`).

## Invariants

- **The game runs without a store.** Nothing waits for an answer; `news` and `arrivals`
  are polled.
- **Hearing an achievement twice changes nothing** (`Steam::unlock` sets only what is not set).
- **The store says which habitat an arrival is** (`Arrival.item`), never the file: a changed
  item renews the habitat that came as it (`Imported::Renewed`), and only that one.
- **What comes from a store is a file from anywhere.** An arrival enters through
  `Library::import_delivery` and so through `import_habitat` (`crate-infra-persistence`).
- **No secret here.** An app id is public; a publisher key or a login never belongs in the
  repository.

## Not verified, not built

Nothing of `steam.rs` has run against Steam yet: it compiles against `steamworks` 0.13.1 and
falls back cleanly without Steam, no more. Check on the first run: achievements arrive, an
item is created and updated, a subscribed item is found installed. Not built: saved
experiments in the Workshop, removing an item, a habitat whose Workshop item was deleted at
Steam (its update is refused; the number stays in the file).
