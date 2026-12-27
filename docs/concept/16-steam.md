# 16 — Steam

rEvolution is to be sold on Steam, first for Windows. Steam is an extra layer: the game
stays complete without it and never needs a connection. This file says what the game does
with Steam, what is built, and what has to be done once the game has its place at Steam.

**State on 27 December 2026:** everything below marked [built] compiles against the Steam
SDK and is tested against a store that only pretends. **None of it has run against Steam
yet**: the account is not approved and the game has no app id. The first run against Steam
is the test that is still missing, and the list at the end is its plan.

## Two builds, one game

- **[built]** The ordinary build knows no store: `cargo build --release -p game_app`.
- **[built]** The build for Steam has the feature `steam`:
  `cargo build --release -p game_app --features steam`. Only this build contains the Steam
  SDK (through the crate `steamworks`, see `CREDITS.md`).
- **[built]** The build for Steam asks at each start whether Steam runs and knows the game.
  If not - started by hand, Steam closed - it behaves exactly like the ordinary build. So
  there are two ways the game runs, and which one is decided at the start:

| | Without a store | Started from Steam |
|---|---|---|
| Achievements | 38, kept in the game's own file | 40, and each also told to Steam |
| Sharing a habitat | "Share habitat": file and picture into `shared/`, the folder opens | "Share in the Workshop": uploaded as a Workshop item |
| Getting a habitat | its file is dropped on the window | subscribed in the Workshop, it appears by itself |
| Dropped files | taken in | not looked at |

- **[built]** All of this sits behind one seam, the crate `infra_store`: the game tells a
  store names and folders and asks it for news. Another store later is another
  implementation of the same seam.

## Achievements

- **[built]** Every achievement has a fixed name for the store (`ABIOGENESIS`,
  `MASTERED_THE_WALL`, ...). A test pins all of them: a name Steam has stored for a player
  must never change. New achievements get new names.
- **[built]** The game's own file stays the truth. At each start the game tells Steam every
  achievement the player has, and each new one in the moment it is unlocked. What was
  unlocked without Steam is therefore at Steam after the next start with it. Steam is only
  told what it does not know yet.
- **[built]** Nothing comes back: an achievement that Steam has and the game's file has not
  is not taken over. Resetting the achievements in the game does not reset them at Steam.
- **[built]** `cargo run -p game_app -- --achievement-table` prints all 40 as JSON: the fixed
  name, hidden or not (all are hidden), the two pictures, and title and description in
  the ten languages under Steam's names for them (`english`, `german`, ...).
- **Decided:** every achievement is **hidden** at Steam until it is unlocked. Steam then
  shows neither title nor description of a locked one; the game itself shows the title.
- **[built]** Two achievements exist only when the game was started from Steam, because
  only there habitats travel between players:
  - **Panspermia** - share a habitat in the Workshop. Earned when one of the player's own
    habitats carries a Workshop item.
  - **Invasive Species** - master a habitat somebody else built. Earned when a habitat
    that came from the Workshop is mastered: a full population gets home completely.
  Without Steam they are not shown and not counted, and the *Tree of Life* does not ask
  for them. With Steam it does.

## The Workshop

- **[built]** **Sharing.** The creator's button shares the habitat on its canvas as it was
  saved. The game lays it out alone in a folder under `market/` in the data folder - its
  file, saying of nobody that they mastered it - with its picture (PNG, 640 x 360) beside
  the folder, and hands both to Steam: title = the habitat's name, description = what the
  player wrote, visible to everybody. The player reads "Sending ... to the Workshop", then
  what Steam answered.
- **[built]** **The same item again.** The habitat's file keeps the number Steam gave the
  item. Sharing the habitat again - changed or not - renews that item and makes no second.
- **[built]** **The terms.** Steam may answer that the player has yet to accept the
  Workshop's terms; the game says so, and that others see the habitat only afterwards.
- **[built]** **Getting.** Subscribing happens in Steam, not in the game. The game looks at
  what Steam has put on the machine when it starts and whenever a list of habitats to
  choose from opens (the creator's, and the one of a new experiment), and takes each
  delivery in once. The files are read and checked beside the window, on a thread of
  their own: the game never waits for them. It comes in exactly like a dropped file: only a sealed habitat file of at
  most 1 MiB that the creator could have made, written anew by the game, not mastered,
  marked as somebody else's, under a free name. The very same habitat is not taken in
  twice, and the player's own shared habitat does not come back as somebody else's.
- **[built]** **A habitat its maker changes.** A habitat from the Workshop remembers the
  number of its item. When the maker shares a changed version, Steam brings the same
  item again and the habitat is renewed where it is: same place, same name, the maker's
  new description, and to be mastered again. The player reads that its maker changed it.
  A running experiment keeps the habitat it started with.
- **[built]** **Who may change what.** Which habitat an arrival is, Steam says with the
  item's number - never the file. At Steam only the owner of an item can renew it, so no
  file, whatever it contains or calls itself, can replace a habitat that came as another
  item, and nothing from the Workshop ever replaces a habitat the player built. That is
  why the file carries no id or signature of its own: an id inside a file can be copied,
  and a key to sign with would have to ship inside the game. A habitat of somebody else
  that the player changes becomes their own and is no longer that item; the maker's
  version then comes again, beside it.
- **[built]** A habitat from somebody else never counts as built by the player (*Niche
  Construction*) and is not theirs to share for *Panspermia*.

### Known gaps [open]

- **Unsubscribing at Steam** removes nothing from the game. The other way round is built
  [not yet run against Steam]: deleting a habitat the player is subscribed to - somebody
  else's, or their own shared one - asks "Delete and unsubscribe?", unsubscribes first and
  deletes once Steam has answered - until then the overlay says that the subscription is
  being ended, and asking again sends nothing twice; if Steam does not answer within 15 s,
  the habitat stays and the player is told. So a deleted habitat does not come back at the next start.
- If the item was **deleted at Steam**, renewing it is refused, and the habitat keeps the
  dead number.
- There is no browsing, rating or removing of Workshop items in the game.
- **Saved experiments** in the Workshop are not built.
- The creator opens late (a hard habitat mastered); subscribing works from the moment
  other habitats open. Whether sharing should come earlier is undecided.

## What has to be done when the game is at Steam

Steps at Steam are written from general knowledge of Steamworks; check each against
Steam's own documentation when doing it.

### At Steam (partner site)

1. Create the app; note its **app id**. It is public, no secret. Keys and logins of the
   publisher never go into the repository.
2. **Achievements:** create the 40 achievements with exactly the names of the table
   (`--achievement-table`), each marked hidden, each with its two pictures, then enter or
   upload title and description in the ten languages. Publish the change: achievements
   exist for players only after publishing.
3. **Pictures for the achievements** [built]: `packaging/steam/achievements` holds both
   pictures of all 40 at 256 px, coloured and grey, named after the achievement's name at
   the store (`TAR_PIT_ACHIEVED.png`, `TAR_PIT_UNACHIEVED.png`); the table names them and a
   test keeps the set complete. A new one is rendered from its badge with
   `scripts/steam-icons.sh`. *Red in Tooth and Claw* is there but is no achievement yet.
4. **Workshop:** switch it on for the app (Steam calls it ISteamUGC), allow every owner to
   upload, and set what a new item is visible as. Without this, sharing is refused.
5. Store page, prices, depots and a build to upload: not part of this file.

### In the repository

1. Put the app id into `steam_appid.txt` beside the game for a start by hand (the file is
   ignored by git), build with `--features steam`, start while Steam runs.
2. **Packaging** [built]: the Steam build is not one file. Steam's library has to lie
   beside the executable - `steam_api64.dll` on Windows, `libsteam_api.dylib` on macOS.
   `scripts/package-steam.sh` (`rdt package-steam`) builds with the feature and lays both
   out in `target/steam`: on macOS as an application bundle, on Windows (in Git Bash) and
   Linux as the executable with the library beside it. Run on macOS; the Windows branch
   is not yet run on a Windows machine.
3. **The first run against Steam** - nothing of this was ever seen working:
   - the build finds Steam: the creator's button reads "Share in the Workshop" and the
     achievements count to 40;
   - an achievement unlocked in the game appears at Steam, with Steam's own pop-up;
   - achievements unlocked before appear at Steam after one start;
   - a habitat is published, shows in the Workshop with name, text and picture, and
     *Panspermia* unlocks;
   - sharing it again changes the same item;
   - a second account subscribes, the habitat appears in its game when a list of
     habitats is opened,
     mastering it unlocks *Invasive Species*;
   - the first account changes the habitat and shares it again: at the second it is
     renewed in place when a list of habitats is opened, or at the next start;
   - with Steam closed the same build starts and behaves like the ordinary one.
4. Decide the gaps above.
5. Windows first. A macOS build at Steam additionally needs an Apple developer account,
   signing and notarisation.

## Where it lives

`crates/infra_store` (the seam and Steam), `crates/game_app/src/trade.rs` and
`crates/game_app/src/plugins/market.rs` (what the game does with it),
`crates/infra_persistence/src/market.rs` (the files), `crates/game_app/src/table.rs` (the
table). Rules of the achievements: [09](09-achievements.md). Habitats as files:
[06](06-experiment-and-playback.md).
