---
name: crate-game-app
description: Use when touching crates/game_app - the Bevy 0.20 application - window, main menu, setup screen, pause and save dialogs, habitat creator, HUD, Evoly inspector, playback speed, fast-forward, keyboard and mouse input, CLI flags, headless mode, screenshot capture. Symptoms - black or cropped window, a button not reacting, sprites not updating, a system not running, clippy needless_pass_by_value on a system, adding UI, running or visually checking the game.
paths:
  - "crates/game_app/**"
---

# crate-game-app (`game_app`)

The only crate that knows Bevy. It shows what the domain computes and lets the player control
it. It contains **no rules of evolution**.

## Pure modules (tested, measured by coverage)

| File | Responsibility |
|---|---|
| `crates/game_app/src/cli.rs` | Argument parsing -> `Options`. |
| `crates/game_app/src/headless.rs` | `--headless N`: fast-forward, print chronicle, optional `--until-adapted` (stop when all survive) and `--save`. |
| `crates/game_app/src/lab.rs` | `Lab` (experiment + generation on screen + census + selection), `Playback`, `Speed`; `tick`, `fast_forward`, `restore`, `select_at`. |
| `crates/game_app/src/shell/mod.rs` | `Shell`: which `Screen` is open. `UiAction` in, `Effect`s out (`Shell::apply`). `Notice`. |
| `crates/game_app/src/shell/form.rs` | `SetupForm`: the new-experiment settings in whole steps, limits, `config()`. |
| `crates/game_app/src/shell/rows.rs` | `Shell::panel()`: what each screen shows as `Row`s (title, text, button, stepper with its tooltip `hint`, habitat `Preview` picture). |
| `crates/game_app/src/shell/creator.rs` | `Creator`: draft, `Tool`, the name being edited, press / drag / release, `load`. |
| `crates/game_app/src/shell/notice.rs` | `Notice` (one-line messages), `flaw_text`, the reserved built-in habitat names. |
| `crates/game_app/src/shell/awards.rs` | The achievements screen with dates, the reset question; achievement -> title and text. |
| `crates/game_app/src/texts.rs` | HUD texts: counters, census, inspector, fast-forward, compass heading. |
| `crates/game_app/src/lineage.rs` | The inspector's lines about descent: the note, the genome lines, one ancestor of the family tree. |
| `crates/game_app/src/worker.rs` | `Worker`: fast-forward on its own thread towards a `Goal` (all survive / n generations); `status`, `is_done`, `finish`. No Bevy. |
| `crates/game_app/src/session.rs` | Save / load of the lab and of habitats through the library; `unlock` for achievements (stamped with a passed-in moment). |

## Bevy side (thin)

| File | Responsibility |
|---|---|
| `crates/game_app/src/main.rs` | CLI dispatch, library folder, window, resources. |
| `crates/game_app/src/plugins/mod.rs` | The one place that orders all systems; `font`. |
| `crates/game_app/src/plugins/pointer.rs` | Pointer position in habitat coordinates. |
| `crates/game_app/src/plugins/menu.rs` | Draws the panel; hit-tests buttons; keys -> `UiAction`. |
| `crates/game_app/src/plugins/effects.rs` | Carries out `Effect`s: start, load, save, settings, quit. |
| `crates/game_app/src/plugins/playback.rs` | Fixed-rate ticking, keys (Space, 1-5, 6, 7 + typed number), fast-forward until all survive or for a count (`forward`). |
| `crates/game_app/src/plugins/creator.rs` | Mouse press / drag / release for the creator. |
| `crates/game_app/src/plugins/awards.rs` | Checks the chronicle once per generation, announces unlocks; the only place that reads the wall clock (`now`). |
| `crates/game_app/src/plugins/view.rs` | Camera and its `framing` (the creator canvas sits below the tool bar), the stage (habitat or draft), one turning sprite per Evoly, the selection ring, selection by click. |
| `crates/game_app/src/plugins/art.rs` | `Art`: every picture of the habitat view. Pure helpers: `facing`, `turned`, `Pose`, frame and body build. |
| `crates/game_app/src/plugins/hud.rs` | Four text blocks (`Slot`) fed by `texts.rs`. |
| `crates/game_app/src/plugins/toast.rs` | The achievement pop-up: `Toasts` queue, slide in / hold / slide out, fed by `awards::record`. |
| `crates/game_app/src/plugins/tooltip.rs` | The tooltip next to the pointer: shows the `Hint` of the menu row under it. |
| `crates/game_app/src/plugins/screenshot.rs` | `--screenshot FILE`: capture the window, then exit. |

## How a click travels

`menu::clicks` finds the button under the pointer -> `Shell::apply(UiAction)` changes the
state and returns `Effect`s -> `Pending` -> `effects::perform` does the I/O and inserts or
removes the `Lab` resource -> `menu::render` redraws when `Shell::panel()` changed.
To add a menu entry: a `UiAction` (and `Effect` if it needs the outside world), its handling
in `Shell::apply`, its `Row` in `rows.rs`, its text in `domain_i18n`. All testable without Bevy.

## Running it

```bash
cargo run -p game_app                                   # window, opens on the main menu
cargo run -p game_app -- --help                         # all flags
cargo run -p game_app --release -- --headless 1000      # no window, prints the chronicle
cargo run -p game_app -- --start lab --screenshot /tmp/shot.png   # capture after ~5 s, exit
```

The window never exits by itself. To check rendering non-interactively use `--screenshot` and
read the PNG; `--start menu|setup|load|lab|creator|habitats|achievements`, `--locale en|de` and `--data-dir DIR`
select what is captured. OS-level screen capture is usually blocked for agents. Clicks and
drags cannot be scripted yet: the systems feeding them are checked by hand.

## Structure rules

- **Thin systems, tested logic.** A system moves data between ECS and a pure function. New
  behaviour goes into `lab.rs`, `shell/`, `texts.rs` or a helper beside the system.
- **Every text comes from `domain_i18n`** (`crate-domain-i18n` skill). No literals for the
  player here.
- **The `Lab` resource exists only while an experiment is loaded.** Systems take
  `Option<Res<Lab>>` or run under `playback::playing`.
- **Simulation runs in `FixedUpdate`** at `TICKS_PER_SECOND`; speed = ticks per fixed step.
  Fast-forward runs on its own thread (`worker.rs`): `playback::fast_forward` (an exclusive
  system, every frame, also outside the lab screen) takes the `Lab` out of the world, shows
  the worker's counters from the `Forward` resource and puts the `Lab` back when the worker
  is done, stopped, or the screen is left. Ticking, fast-forward and headless must produce
  the same chronicle (`fast_forward_matches_ticking_and_headless`, the worker tests).
- **While `Forward` exists there is no `Lab`.** `playback::playing` is still true then: a
  system in that group takes `Option<ResMut<Lab>>`, never `ResMut<Lab>`.
- **Mutate `Shell` only when something happened.** `menu::render` skips work by comparing
  panels, but every `ResMut<Shell>` write still costs a panel rebuild.
- Everything is `pub(crate)` at most: this is a binary, `unreachable_pub` is denied.

## Bevy 0.20 notes (verified against this code)

- Events are **messages**: `MessageWriter<AppExit>`, `MessageReader<KeyboardInput>`.
- Spawn component tuples: `Camera2d`, `Sprite::from_color(color, size)`, `Text::new(..)` +
  `Node`. No `*Bundle` types.
- **`Button` and `Interaction` are deprecated in 0.20** (warnings are errors here). Buttons
  are plain nodes with a `Clickable` component, hit-tested in `menu::clicks` with
  `ComputedNode::contains_point(UiGlobalTransform, physical_cursor_position)`.
- Typed text: `KeyboardInput::logical_key` (`Key::Character`), not `KeyCode`, so the keyboard
  layout is respected.
- `ScalingMode` lives in `bevy::camera`; the camera uses `ScalingMode::AutoMin` so the whole
  habitat fits any window. Evolies at z = 0, stage layers below (`Layer::depth`).
- Pointer -> habitat: `Camera::viewport_to_world_2d`, then `view::to_habitat`.
- Screenshots: `bevy::render::view::window::screenshot::{Screenshot, save_to_disk}`; needs the
  `png` feature.
- **Rendering is split from types**: `bevy_sprite` + `bevy_sprite_render`, `bevy_ui` +
  `bevy_ui_render` must all be in the feature list (root `Cargo.toml`), or the window is black.
- **Fonts**: the default font is ASCII only. `plugins::font` selects the system monospace font
  (`system_font_discovery` feature); use it for every `Text`. That font has the four straight
  arrows but **no diagonal ones** - they fall back to a colour emoji. `texts::arrow` therefore
  builds diagonals from two straight arrows. Check a new symbol in a screenshot.
- A bar over the canvas: do not use a camera viewport (the UI is laid out in it too). Widen
  the projection and move the camera instead (`view::framing`).
- `bevy_log` is not enabled: the app prints nothing. Enable the feature if you need engine logs.
- System parameters trip `clippy::needless_pass_by_value`; plugin files carry one module-level
  `#![expect(...)]` with the reason. Add it to a new file only if the lint fires there. More
  than seven parameters trip `too_many_arguments`: split the system.

When unsure about a 0.20 API, read the crate source under `~/.cargo/registry/src/` or the
docs - do not trust examples written for older versions.

## Pictures

- They live in `assets/` in the repository root. `.cargo/config.toml` sets `BEVY_ASSET_ROOT`, so
  `cargo run` finds them; without it Bevy looks beside the manifest of `game_app`. A shipped
  game needs `assets/` next to its executable.
- **Every sprite faces east.** The world rotates counter-clockwise (`Quat::from_rotation_z`), the
  UI clockwise (`UiTransform`): the same angle needs the opposite sign there.
- A habitat piece is a tiled surface plus a nine-slice frame, both two pixels per habitat unit.
- `Layer::color` is still used by the small habitat pictures: keep it close to the surfaces.
- The design and what is still to build: `docs/design/bevy-guide.md`.

## Coverage

`scripts/coverage.sh` ignores `main.rs` and `plugins/` (system bodies cannot run headless).
Everything else is measured - which is another reason logic belongs there.
