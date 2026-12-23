---
name: crate-game-app
description: Use when touching crates/game_app - the Bevy 0.20 application - window, camera, sprites, HUD, playback speed and pause, keyboard input, CLI flags, headless mode, screenshot capture. Symptoms - black or cropped window, sprites not updating, a system not running, clippy needless_pass_by_value on a system, adding UI, running or visually checking the game.
paths:
  - "crates/game_app/**"
---

# crate-game-app (`game_app`)

The only crate that knows Bevy. It shows what the domain computes and lets the player control
time. It contains **no rules of evolution**.

| File | Responsibility |
|---|---|
| `crates/game_app/src/main.rs` | CLI dispatch, window setup, plugin assembly. |
| `crates/game_app/src/cli.rs` | Pure argument parsing -> `Options`. |
| `crates/game_app/src/headless.rs` | `--headless N`: fast-forward, print chronicle, optional `--save`. |
| `crates/game_app/src/lab.rs` | `Lab` (experiment + generation on screen), `Playback`, `Speed`. Engine-free apart from `Resource`. |
| `crates/game_app/src/plugins/playback.rs` | Fixed-rate ticking, keys (Space, 1-5). |
| `crates/game_app/src/plugins/view.rs` | Camera, habitat sprites, one sprite per Evoly. |
| `crates/game_app/src/plugins/hud.rs` | The text overlay. |
| `crates/game_app/src/plugins/screenshot.rs` | `--screenshot FILE`: capture the window, then exit. |

## Running it

```bash
cargo run -p game_app                                   # window (runs until closed)
cargo run -p game_app -- --help                         # all flags
cargo run -p game_app --release -- --headless 1000      # no window, prints the chronicle
cargo run -p game_app -- --screenshot /tmp/shot.png     # capture after ~5 s, then exit
```

The window never exits by itself. To check rendering non-interactively use `--screenshot` and
read the PNG - OS-level screen capture is usually blocked for agents.

## Structure rules

- **Thin systems, tested helpers.** Each plugin file holds its systems and the pure functions
  they call (`hud_text`, `to_screen`, `speed_for`, `step_for`); the helpers carry the tests.
  New logic goes into a helper or into `lab.rs`, not into a system body.
- **Simulation runs in `FixedUpdate`** at `TICKS_PER_SECOND`; speed = ticks per fixed step
  (`Lab::advance`). Never tie simulation to frame time.
- A plugin is a plain `fn plugin(app: &mut App)` (or a function returning such a closure when
  it needs a parameter).
- Everything is `pub(crate)` at most: this is a binary, `unreachable_pub` is denied.

## Bevy 0.20 notes (verified against this code)

- Events are **messages**: `MessageWriter<AppExit>`, `MessageReader<T>` - not `EventWriter`.
- Spawn component tuples: `Camera2d`, `Sprite::from_color(color, size)`, `Text::new(..)` +
  `Node`. No `*Bundle` types.
- `ScalingMode` lives in `bevy::camera`; the camera uses `ScalingMode::AutoMin` so the whole
  habitat fits any window. The camera stays at z = 0, sprites at z <= 0.
- Screenshots: `bevy::render::view::window::screenshot::{Screenshot, save_to_disk}`; needs the
  `png` feature.
- **Rendering is split from types**: `bevy_sprite` + `bevy_sprite_render`, `bevy_ui` +
  `bevy_ui_render` must all be in the feature list (root `Cargo.toml`), or the window is black.
- `bevy_log` is not enabled: the app prints nothing. Enable the feature if you need engine logs.
- System parameters trip `clippy::needless_pass_by_value`; each plugin file carries one
  module-level `#![expect(...)]` with the reason. Add it to a new plugin file only if it fires.

When unsure about a 0.20 API, read the crate source under `~/.cargo/registry/src/` or the
docs - do not trust examples written for older versions.

## Coverage

`scripts/coverage.sh` ignores `main.rs` and `plugins/` (system bodies cannot run headless).
`cli.rs`, `headless.rs` and `lab.rs` are measured - which is another reason logic belongs there.
