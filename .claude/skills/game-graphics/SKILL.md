---
name: game-graphics
description: Use when changing how rEvolution looks - colours, fonts, icons, buttons, cards, menus and their layout, panels around the habitat, the pop-up, the tooltip, habitat pictures, badges, sprites, the main menu's drifting Evolies - or when adding pictures to assets/. Symptoms - a screen without text or pictures, text over the habitat, a menu that does not fit the window, a wrong colour, a missing icon, the habitat hidden behind a panel, things too small or large on another window size.
paths:
  - "crates/game_app/src/plugins/**"
  - "assets/**"
  - "docs/design/**"
---

# Graphics and interface

The look is designed in `docs/design/README.md` ("tide pool at night"); `docs/design/tokens.json`
holds its numbers and `docs/design/bevy-guide.md` says what is built and what is open.
Bevy facts are in the `crate-game-app` skill.

## Where things are

| File | Holds |
|---|---|
| `crates/game_app/src/plugins/theme.rs` | Colours, radii, `Fonts`, `Icon`, the interface scale. **The only place with colour values** - except the two colours of an Evoly's spots in `form.rs`. |
| `crates/game_app/src/plugins/widgets.rs` | `Kit`, `Tone`, `look` (icon and main action of a `UiAction`), button, icon button, progress bar. |
| `crates/game_app/src/plugins/stepper.rs` | The stepper of the setup form: name, value (clickable where it can be typed, with a caret), "less" and "more" - or, for the seed, one button with `Icon::Dice`. |
| `crates/game_app/src/plugins/cards.rs` | Cards: habitat with picture, achievement with the badge above its centred texts, list line. `badge_path`. |
| `crates/game_app/src/plugins/screens.rs` | One layout function per `Layout`: page, top bar. `card_width`: badges six abreast, habitats four, list lines two. |
| `crates/game_app/src/plugins/dialog.rs` | Dialogs: a question's answers in one line at the east end, a menu's buttons below each other; radius 20, title 26, text 18 in lines of 26, buttons 46 high. |
| `crates/game_app/src/plugins/field.rs` | `entry`, the text field: its name above it, a 2 px frame (`edge`, `evoly` while typed into) and a blinking caret (`Caret`, `blink`). |
| `crates/game_app/src/plugins/looks.rs` | `look(action)`: the icon of an action and whether it is what its screen is for (exhaustive: a new `UiAction` must be placed here); `head`. |
| `crates/game_app/src/plugins/opening.rs` | The main menu and the setup screen. |
| `crates/game_app/src/plugins/bars.rs` | The bars around a running experiment: counters, controls, the fast-forward screen (texts: `crates/game_app/src/plugins/hud.rs`, chart: `crates/game_app/src/plugins/chart.rs`). |
| `crates/game_app/src/plugins/sidepanel.rs` | The sidebar: population or one Evoly, gene rows with arrow pictures and W E N S meters. |
| `crates/game_app/src/plugins/press.rs` | Buttons of the run screen (pause, speeds, fast-forward, close). |
| `crates/game_app/src/plugins/controls.rs` | Segmented choice and slider (settings screen). On the page (`ABYSS`) a track or well is `HULL`, or it cannot be seen. |
| `crates/game_app/src/plugins/stage.rs` | What is drawn of a habitat (`Layer`, `Patch`) and how the camera frames it (`framing`). |
| `crates/game_app/src/plugins/backdrop.rs` | The Evolies drifting behind the main menu. Decoration, not simulation. |
| `crates/game_app/src/plugins/art.rs` | Sprite sheets of the habitat view. |
| `crates/game_app/src/shell/panel.rs` | The model: `Panel`, `Layout`, `Row`, `Card`, `Picture`. No Bevy. |

## Rules

- **Model first.** A screen is a `Panel` of `Row`s built in `shell/rows.rs` and tested
  there. The plugins only draw it. A new kind of content is a new `Row` or `Picture`, not a
  special case in a layout function.
- **Colours by meaning** (`theme.rs`): amber `EVOLY` is life and the one main action of a
  screen; green `KELP` is survival; `EMBER` is loss or danger; `SHELL` text, `MIST` secondary
  text; `ABYSS` < `WATER` < `HULL` < `LIFT` from deep to raised. One amber button per
  screen (`look` decides; a test checks it).
- **Fonts**: `Fonts::display` (Fredoka) for titles, buttons, numbers; `Fonts::text`
  (Atkinson Hyperlegible Next) for reading. Ukrainian and Polish are set in Nunito instead
  (`theme::is_wide`, the `wide` set; `follow_language` swaps the fonts of every text), and
  the names of the languages always are (`Fonts::names`, `KeepFont`). Check a new screen
  with `--locale uk` too. No font has arrows: a direction is a
  rotated picture from `assets/genes` (`art::arrow_picture`), never a character.
- **Designed for 1280 x 720.** All node sizes are in those pixels; `theme::scale` sets
  `UiScale` so the interface fills any window. A pointer position from the window must be
  divided by `UiScale` before it is compared with node sizes (`tooltip::designed`); a
  `ComputedNode` size times its `inverse_scale_factor` is in designed pixels too.
- **Never text over the habitat.** Panels are opaque and sit around it; `hud::insets` tells
  `view::frame` how much room they take, and `stage::framing` fits the habitat into the rest.
  A new panel means a new inset, not a transparent overlay.
- **Icons** are white PNGs in `assets/icons/`, tinted through `ImageNode::color`. A new one:
  the file, a variant of `Icon` in `crates/game_app/src/plugins/icons.rs`, its `path()`. A test
  checks every file exists.
- **`assets/` is compiled into the binary** (`bevy_embedded_assets` in `main.rs`,
  `PluginMode::ReplaceDefault`): the game is one file. A changed or new picture shows only
  after a rebuild. A path that does not exist shows nothing and prints no error: the tests
  in `theme.rs` and `cards.rs` check that every icon, font and badge file exists.
- Every sprite faces east; habitat surfaces tile at two pixels per habitat unit (`Layer::tile`).
- **The achievements page scrolls**: 38 cards (40 at a store) in two groups (the built-in habitats, the
  milestones), six badges abreast. Check a longer text or a larger badge with every
  achievement unlocked and German two-line texts.
- **A tar pit** has its own tile and frame (`assets/habitat/tar_pit_tile.png`), drawn just
  above the impediments (`Layer::TarPit`).
- **An Evoly's picture follows its motor genes** (`crates/game_app/src/plugins/form.rs`,
  loaded in `crates/game_app/src/plugins/art.rs`):
  `form(genes)` picks one of ten folders `assets/evoly/form_01` to `form_10` (swim,
  sheltered, hatch, states, portraits - the same cells in each), `spots(genes)` a column of
  `assets/evoly/marks.png`, drawn as a child sprite on the back and tinted (amber or, in
  the refuge, green). A dead Evoly is the cell "slain" or "stuck in tar" of its form's
  `states.png`; nothing is tinted any more. The main menu's drifters stay form 1. The
  sheets directly in `assets/evoly/` are the old form 1 and no longer loaded; the cells for
  exhausted, dazed and attacking, `assets/evoly/effects/` and `sibling_ring.png` are not
  used yet. Check a form with `--unlocked --loci 47 --start lab --screenshot`.
- `assets/icon/window.png` is the icon of the running window (`plugins/icon.rs`); the icons
  of the `.exe` and the macOS bundle are in `packaging/icon` and are not loaded by the game.
- New pictures, fonts or sounds need a credit: the `credits` skill.

## Checking a change

There is no way to click in a test. Capture each screen you touched and look at it:

```bash
cargo build --release -p game_app
./target/release/game_app --start setup --screenshot /tmp/setup.png
```

`--start menu|setup|picker|load|lab|creator|habitats|achievements|settings|credits`
(`pause|overview|founders` over a running experiment, `lose|staged` for its two questions, `extinct` for the
question after an extinction - it needs a save), `--locale de` for the longer German texts, `--lifespan 1` on `lab` to see the pop-up.

## Reading sizes

No text below 15 px at 100 % interface scale. Reading text 17, dialogs 18 in lines of 26,
cards 16 in lines of 20 under a title of 19, section titles 22, dialog titles 26. All sizes are
design pixels: `theme::scale` multiplies them by the window's fit and the player's setting, so
never size anything in screen pixels. Four kinds of buttons (`Tone`): `Primary` (amber, what the
screen is for, one per screen), `Raised`/`Panel` (everything else), `Outline` (step back),
`Danger` (`ember`, something is lost); at least 44 high. What is chosen is `shell` with `ink`
(`Tone::Active`, the chosen option of a choice, the frame of the chosen speed) - amber is not
for "chosen".
