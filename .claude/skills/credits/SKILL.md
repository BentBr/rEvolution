---
name: credits
description: Use whenever something made by someone else enters rEvolution - a new crate in Cargo.toml, a font, a picture, an icon set, a sound or piece of music, a tool that produced content (Claude, Claude Design) - or when the licence, CREDITS.md or the in-game credits screen are touched. Symptoms - adding a dependency, dropping files into assets/, a failing test in shell/credits.rs, "who do we have to credit", licence questions.
---

# Credits

Everything the game uses is credited **twice**: in `CREDITS.md` (with link and licence) and
on the screen Settings -> Credits (`crates/game_app/src/shell/credits.rs`). Both are updated
in the same commit as the thing they credit.

## What needs a credit

| Added | In `CREDITS.md` | In `CREDITS` of `shell/credits.rs` |
|---|---|---|
| A crate in `[workspace.dependencies]` | a row under "Built with": `` `name` ``, licence, link | its name in the "Built with" list |
| A font | "Fonts": name, author, licence; the licence file goes beside the font in `assets/fonts/` | "Fonts" |
| A flag for a new language (`assets/flags`) | already covered by the "Flags of the languages" line; drawn for the game, simplified | - |
| Pictures, icons, a new folder under `assets/` | "Design and graphics": `` `assets/<folder>` ``, who made it, licence | "Graphics", if it is a new maker |
| Pictures outside `assets/` (`packaging/icon`, `packaging/steam`) | the same table, with their folder | "Graphics", if it is a new maker |
| A build-time crate (`winresource` in `crates/game_app/build.rs`) | "Built with", like any crate, saying it is build time only | "Built with" |
| Music or sound | "Music and sound": title, author, licence, source | a new group with its own `Msg` heading |
| A tool that wrote code or made content | "Made by" | "Made by" |

## Rules

- **Check the licence before adding.** Look it up (`cargo metadata` shows a crate's licence;
  an asset needs its source page). Never guess, never write a licence from memory.
  The game is under the Business Source License 1.1 (`LICENSE`): a dependency or asset must
  allow use in such a work. Copyleft (GPL, CC BY-SA) and "non-commercial" assets do not fit;
  ask before adding one.
- Names of people, projects and licences are not translated: they are plain strings in
  `CREDITS`. The **headings** and sentences are `Msg`s in `domain_i18n` (area `menu`).
- Something removed from the game is removed from both places.
- The licence text in `LICENSE` is fixed by its author: only the parameters at the top may
  change, and only the owner decides them.

## What enforces it

`cargo test -p game_app credits`:

- every crate of `[workspace.dependencies]` (not the workspace's own) is named on the screen
  and as `` `name` `` in `CREDITS.md`;
- every folder in `assets/` is named as `` `assets/<folder>` `` in `CREDITS.md`.

A red test here means a credit is missing: add the credit, never an exception.
