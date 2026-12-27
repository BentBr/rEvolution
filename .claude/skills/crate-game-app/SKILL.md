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
| `crates/game_app/src/cli.rs` | Argument parsing -> `Options`. `--seed <SEED>` is text (`seed_from_text`) and sets `seed_given`. `--traits V,E,C,A` takes four percentages (vitality, erraticism, community, aggression) and sets `config.traits` and `config.reproduction.erraticism`. |
| `crates/game_app/src/headless.rs` | `--headless N`: fast-forward, print chronicle, optional `--until-adapted` (stop when all survive) and `--save`. A progress line: survivors of how many, `killed N, tar N`, and the survivors' average vitality, aggression, community, erraticism; the summary totals the deaths and names those killed by others and those in tar. |
| `crates/game_app/src/lab.rs` | `Lab` (experiment + generation on screen + census + selection), `Playback`, `Speed`; `tick`, `advance` (holds still while the question for a number is open), `skip`, `restore`, `select_at`. Speeds: 1x 3x 5x 10x 20x (keys 1-5), 50x and 100x (keys 8, 9; 6 and 7 fast-forward). |
| `crates/game_app/src/shell/mod.rs` | `Shell`: its state and `Shell::apply` (`UiAction` in, `Effect`s out). |
| `crates/game_app/src/shell/action.rs` | `Screen`, `UiAction`, `Copied`, `Effect`. |
| `crates/game_app/src/shell/moves.rs` | Moving between screens: `open`, `cancel`, `confirm`, and the keys that are text (`text_action`). |
| `crates/game_app/src/shell/form.rs` | `SetupForm`: the new-experiment settings in whole steps (`adjust`; the seed is not stepped), `config()`, `Refused`. Percentages (`growth`, `rate`, `step`, `loss`, `speed`, `slow`) are kept in hundredths of a percent; `loss_on`/`slow_on` are the two switches - a value counts only while its switch is on. |
| `crates/game_app/src/shell/entry.rs` | What the form takes when typed: limits (`range`), `enter` takes a value or refuses it, `reseed`. `is_share`, `written`, `written_in` (with the decimal sign of the language: what the form shows), `hundredths`: percentages take a whole number or two decimals (point or comma). `is_on`, `toggle`, `settle`: the switches. |
| `crates/game_app/src/shell/typing.rs` | Typing into the setup form: `Editing` (`field: None` is the settings code), `Shell::edit`, `edit_code`, `type_value`, `erase_value`, `commit` (refused: a `Notice`, the value stays open and `Editing::refused` marks it until it is typed on: `Row::Stepper::refused`, red through `stepper::marks`); `type_value` writes a percentage's sign as the language does and puts a nought before a sign typed first; `setup_action` (adjust, edit, `Reseed`, `Copy`, start, pick habitat) and the code box `code_entry` (`Row::Entry`). |
| `crates/game_app/src/shell/code.rs` | The settings code: `code(config)` writes every setting as one base64 string (own base64), `form(code, customs)` reads it back through `SetupForm::enter` or says why not (`BadCode`). A custom habitat travels by name and must be saved locally. The code is `4.<checksum>.<game version>.<lines>` (`VERSION` = `4`) - the checksum (`infra_persistence::digest`, 16 hex digits) covers everything after it; a code that does not fit, or one with another prefix (the earlier kinds `1`, `2`, `3`), is `Unreadable`. 17 typed lines (`TYPED`), the four trait weights last, then burst, ancestry and habitat; decimals with a comma because the point parts the lines. |
| `crates/game_app/src/shell/overview.rs` | `value`: one setting of a running experiment as text. |
| `crates/game_app/src/shell/paused.rs` | The pause menu: the game's buttons and a `Row::Link` per thing of the experiment that can change. |
| `crates/game_app/src/shell/tuning.rs` | `Screen::ExperimentSettings`: what is fixed, every value with what it was, the history, the bar at the foot; `unapplied`. |
| `crates/game_app/src/shell/staged.rs` | Leaving that page: `retune` applies, `unstage` discards, `held_back` and `Screen::Staged` ask in between; `Tuning`. |
| `crates/game_app/src/shell/losing.rs` | `Progress` and the question before unsaved generations are lost (`Screen::Lose`), "Never ask again". |
| `crates/game_app/src/shell/field.rs` | `Field` (one line of the form), its label and tooltip text, `Step`, names of the built-in habitats. `Switch` (`Deletion`, `RefugeSlow`) and `Field::switch`: a line that is shown only while its switch is on (`Row::Check`, `UiAction::Toggle`). The group "Traits" has four lines (`ImpactVitality`, `ImpactErraticism`, `ImpactCommunity`, `ImpactAggression`): 0-100 % with two decimals, in steps of 5. |
| `crates/game_app/src/shell/panel.rs` | What a screen is made of: `Panel`, `Layout`, `Row`, `Card`, `Picture`. |
| `crates/game_app/src/shell/credits.rs` | The credits screen; its tests keep it and `CREDITS.md` complete (`credits` skill). Four lines are buttons that open an address (`Link` in `shell/action.rs`: repository, `LICENSE`, `CREDITS.md`, the maker's website): `UiAction::OpenLink(link)` -> `Effect::OpenLink`, opened with the system's browser command in `plugins/effects.rs`. Claude is listed under "Built with". |
| `crates/game_app/src/shell/rows.rs` | `Shell::panel()`: what each screen shows as `Row`s (title, text, group heading, button, stepper with its tooltip `hint`, card, progress) and in which `Layout`. The main menu's achievements button carries the count ("3/23"). |
| `crates/game_app/src/shell/creator.rs` | `Creator`: draft, `Tool` (nursery, refuge, barrier, impediment, tar pit, move, erase), the name and the description (optional text of the player, typed in the name dialog after `UiAction::Describe`) being edited, press / drag / release, `load`. |
| `crates/game_app/src/shell/notice.rs` | `Notice` (one-line messages; a failed save or load carries a `Fault`, never the words of an error), `flaw_text`, the reserved built-in habitat names. |
| `crates/game_app/src/shell/awards.rs` | The achievements screen as badge cards with dates and a progress bar, the reset question; achievement -> title and text. |
| `crates/game_app/src/texts.rs` | Small formats shared by the run screen: seconds, counts, percent, compass heading, the question for a number. |
| `crates/game_app/src/reachable.rs` | Tests only: `route(id)` says for every achievement which experiment earns it, and the test runs every one for real, side by side (see the `crate-domain-achievements` skill). A new achievement does not compile without its arm. |
| `crates/game_app/src/readout.rs` | The run screen's bars as data: the five counters (`tiles`), time and pace, result lines, the survival chart over the whole history (`chart`: every generation in one of at most `COLUMNS` columns, each with its worst generation), the fast-forward `Summary` the worker reports. |
| `crates/game_app/src/sidebar.rs` | The sidebar as data (`Sidebar`): the population's averages or the selected Evoly or one of its ancestors - gene rows with W E N S pushes, the four traits, family line. Every gene row and every trait carries a `hint` for its tooltip (what it does, and whether the bar is one Evoly's value or the population's average with the green line of the last survivors). A selected Evoly shows "Energy x%, kills: n"; a dead one its state ("Killed by another Evoly" for a slain one) and since when. |
| `crates/game_app/src/soundtrack.rs` | Which music plays where (pure): `Track` and its file, `track(screen, mood)`, `loudness(settings)` = overall x music, `faded` (five seconds in or out); `Cue` and `cue(action)` for the short sounds of buttons, `cue_loudness` = overall x effects. Click sites call `Cues::answer(action)` (`plugins/menu.rs`) or `Cues::push` (`plugins/press.rs`). `crates/game_app/src/plugins/music.rs` is the one system that carries it out: one entity per playing track, volume set on its `AudioSink`, silent tracks despawned. A new track needs its file in `assets/music`, a line in `CREDITS.md` and in `shell/credits.rs` (tests insist on all three). |
| `crates/game_app/src/lineage.rs` | The sidebar's lines about descent: the note, one ancestor of the family tree with its genome. |
| `crates/game_app/src/worker.rs` | `Worker`: fast-forward on its own thread towards a `Goal`; `status`, `is_done`, `finish`. `Goal::Adapted` stops at the next total adaptation after a generation that was not one (an adapted population runs on), `Goal::Generations(n)` after n. The summary for the screen is made only when the window has read the previous one, and less often the longer the history is (`pace`). No Bevy. |
| `crates/game_app/src/session.rs` | Save / load of the lab and of habitats through the library. Achievements: `Watch::follow` (the `Progress` of the experiment on screen, kept up to date), `note_adapted` (the career), `earned_now` (experiment + player), `unlock` (stamped with a passed-in moment). |

## Bevy side (thin)

| File | Responsibility |
|---|---|
| `crates/game_app/src/main.rs` | CLI dispatch, library folder, window, resources. A run that fails (headless: a save that cannot be read or written) says why on stderr (`told`) and exits with failure. |
| `crates/game_app/build.rs` | For Windows targets only: embeds `packaging/icon/revolution.ico` in the `.exe` (`winresource`). |
| `crates/game_app/src/plugins/mod.rs` | The one place that orders all systems; `font`. |
| `crates/game_app/src/plugins/pointer.rs` | Pointer position in habitat coordinates. |
| `crates/game_app/src/plugins/menu.rs` | Redraws the panel when it changed; hit-tests `Clickable`s and colours them on hover; keys -> `UiAction`; Cmd/Ctrl+V while typing pastes the clipboard (`arboard`) as `UiAction::Type` per character. |
| `crates/game_app/src/plugins/theme.rs` | Colours, radii, `Fonts` (a `latin` and a `wide` set; `follow_language` switches every text when `is_wide(locale)` changes, except those marked `KeepFont`), `Icon`, `UiScale` for the window size. |
| `crates/game_app/src/plugins/widgets.rs` | Buttons, progress bars; `look`: icon and main action of a `UiAction`. |
| `crates/game_app/src/plugins/stepper.rs` | The stepper widget of the setup form; the seed's has one button, the die (`UiAction::Reseed`). `check`: the checkbox of a `Row::Check`. |
| `crates/game_app/src/plugins/cards.rs` | Habitat, badge and list cards. |
| `crates/game_app/src/plugins/paused.rs` | `Layout::Pause`: the two-sided pause menu, `link` (also on the settings page), `sign_icon`. |
| `crates/game_app/src/plugins/tuning.rs` | `Layout::Tuning`: top bar with the two tabs, west side, the panels in `columns`, bottom bar; `forget` takes "Copied" away. |
| `crates/game_app/src/plugins/tuned.rs` | The parts of that page: the fixed box, a value with its ring and what it was, the history. |
| `crates/game_app/src/plugins/screens.rs` | One layout per `Layout`: page, top bar; the dialog is in `plugins/dialog.rs`, the creator in `plugins/workbench.rs`. |
| `crates/game_app/src/plugins/opening.rs` | Main menu and setup screen. |
| `crates/game_app/src/plugins/backdrop.rs` | The Evolies drifting behind the main menu. |
| `crates/game_app/src/plugins/effects.rs` | Carries out `Effect`s: start, load, save, settings, quit; `Effect::NewSeed` draws the seed of a new experiment from the clock (`entropy`, the one allowed use); `Effect::Copy` puts a text on the clipboard (`arboard`) and takes the "copied" notice back if that fails. |
| `crates/game_app/src/language.rs` | Pure but for one call: the language of the operating system (`sys-locale`), the first the game has (`spoken`), and the settings a start goes by (`settled`: the system's language while `Settings::language_from_system`). Picking a language (`UiAction::Locale`) ends that; the first entry of the list (`UiAction::LocaleOfSystem`, `Shell::system`) brings it back. |
| `crates/game_app/src/shell/habitats.rs` | The habitat cards of picker, creator list and habitat change; `next_habitat`; `takes_files` (a dropped file is looked at only in the creator and its list), `built` (habitats of one's own: imported ones do not count for *Niche Construction*). Sharing: `UiAction::ShareHabitat` in the creator -> `Effect::ShareHabitat(name)` -> `session::share_habitat` and the folder is shown; `dropping::watch` reads `FileDragAndDrop` -> `session::import_habitat`. The picture's colours: `stage::palette`. |
| `crates/game_app/src/shell/fault.rs` | `Fault`: why a file could not be written or read (`Missing`, `Denied`, `Full`, `Outdated`, `Damaged`, `Other`), from a `PersistenceError` or `io::Error`, told with its own `Msg`. |
| `crates/game_app/src/shell/prefs.rs` | The settings screen as rows (`Row::Choice`, `Row::Slider`), the `Dial`s with their ranges and steps, and what each control changes (`changed`). `Shell::settings` holds everything but the language. |
| `crates/game_app/src/plugins/controls.rs` | Draws choices, sliders, the language button with its list of flags (`languages`, `assets/flags`) and `facts`; `drag` lets a slider follow the pointer while the button is held. |
| `crates/game_app/src/plugins/display.rs` | Applies display mode and window size when the settings change (`window_mode`); `follow` goes the other way: a window resized by hand, once it has stood still (`Steady`), becomes the stored size (`UiAction::Sized`), and the size of the screen is noted for borderless and full screen (`Shell::screen_size`). The interface scale is applied in `theme::scale` (`chosen_scale`). |
| `crates/game_app/src/plugins/playback.rs` | Fixed-rate ticking, keys (Space, 1-5, 6, 7 + typed number), fast-forward until all survive or for a count (`forward`). |
| `crates/game_app/src/plugins/ask.rs` | The small window over the habitat that asks how many generations to skip (key 7): what was typed, Start (Enter) and Cancel (Esc) as `Press` buttons. While it is open the keys belong to it (`menu::key_actions`) and the simulation holds still. |
| `crates/game_app/src/plugins/icon.rs` | Sets the icon of the running window from `assets/icon/window.png` (`WINIT_WINDOWS`, main thread; macOS ignores it). |
| `crates/game_app/src/plugins/creator.rs` | Mouse press / drag / release for the creator. |
| `crates/game_app/src/plugins/awards.rs` | `record` checks what was earned once per finished generation, per saved habitat and when the hour is full, and announces unlocks; `clock` adds up the frame time while the simulation runs without a pause (`Unpaused`, `simulating`, `counted`). The only place that reads the wall clock (`now`). |
| `crates/game_app/src/plugins/market.rs` | `trade` lets the store work every frame (`Shop`) and tells what it answered to an offer; at the start and when a list of habitats opens (`looks`) it takes in what the store brought on a thread of its own (`Fetch`). The logic is `told`, `offer_habitat`, `heard`, `take_in`, `looks`, `Fetch` in `crates/game_app/src/trade.rs`. `Shell::carrier` (`Carrier::Files` or `Store`) decides whether habitats travel as files or through the store, and with it which achievements exist (`Shell::lists`, `achieved`). |
| `crates/game_app/src/plugins/view.rs` | The systems of the habitat view: camera (`frame`), stage sprites, one turning sprite per Evoly. |
| `crates/game_app/src/plugins/selection.rs` | The selected Evoly: `select` by click, the ring (`mark_selected`), the arrow keys along its line (`trace`). |
| `crates/game_app/src/plugins/stage.rs` | Pure: what is drawn of a habitat (`Layer`, `Patch`, `stage`) and `framing` - the habitat fitted into what the panels leave free. `SLAIN`: the colour of an Evoly killed by another, pale red and half see-through (`TAR` for a mired one). |
| `crates/game_app/src/plugins/hit.rs` | `under(node, transform, clip, cursor)`: the one hit test of every hand-made button, tooltip row and slider - inside the node's rectangle and inside everything that clips it, so what a page scrolled out of sight takes no click. |
| `crates/game_app/src/turning.rs` | Pure, measured by coverage: `facing` (where a thrust points), `turned` (the short way round), `turn_in(seconds)` (15 rad/s: by time, not by frame). |
| `crates/game_app/src/plugins/art.rs` | `Art`: every picture of the habitat view. Pure helpers: `Pose`, frame and body build (slim, medium, stout by vitality), `depth` (a depth of its own per Evoly). |
| `crates/game_app/src/plugins/form.rs` | Pure: the form of an Evoly - which of the ten (`FORMS`) it has grown into, a new one every ten motor genes, and the spots on its back (`form`, `spots`, `build`). |
| `crates/game_app/src/plugins/hud.rs` | What the bars around an experiment say (`Slot`, `Shown`, from `readout.rs`), which panel is visible, the lifespan bar; `insets` for the camera. |
| `crates/game_app/src/plugins/bars.rs` | Their layout: counters and lifespan bar on top; below the habitat the pause button, speeds, "until all survive", "skip generations", "all settings" and the chart; the full-window fast-forward screen. |
| `crates/game_app/src/plugins/chart.rs` | The survival chart: redrawn when a generation was added; a column is as high as its average and solid up to its worst generation. |
| `crates/game_app/src/plugins/sidepanel.rs` | Draws `sidebar::Sidebar`: rebuilt only when the model changes; gene arrows are rotated pictures (`arrow_picture`). |
| `crates/game_app/src/plugins/scroll.rs` | The mouse wheel scrolls the open page of the menu (`PageBody`, `PageScroll`: the title stays, another screen starts at its top) or, while no page is open, the gene list of the sidebar (`GeneList`, `GeneScroll`). Positions are resources because both are rebuilt; `scrolled` is the tested rule. |
| `crates/game_app/src/plugins/press.rs` | The run screen's own buttons (`Press`, `Control`): each does what its key does (`playback::after_keys`), plus close and older/younger in the sidebar, and `Control::Settings`, which opens `Screen::ExperimentSettings`. Runs right after `menu::clicks`. |
| `crates/game_app/src/plugins/toast.rs` | The achievement pop-up: `Toasts` queue, slide in / hold / slide out, fed by `awards::record`. Where habitats are made and kept (`stands_aside`) it comes in below the top bar at the east edge, at most 300 px wide: the middle belongs to the overlay. |
| `crates/game_app/src/shell/workbench.rs`, `crates/game_app/src/plugins/workbench.rs`, `crates/game_app/src/plugins/rail.rs` | The creator's rows and their layout (`Layout::Workbench`): top bar 66, rail 120, bottom bar 60 (`TOP`, `RAIL`, `BOTTOM`); the rail of tools, undo, redo and reset is `rail.rs`; `habitat_saved` (what a save came to). |
| `crates/game_app/src/shell/history.rs` | Undo and redo of the creator's drawing. |
| `crates/game_app/src/shell/leaving.rs` | `Screen::Unsaved(Leaving)`: the question before unsaved changes are left (`Back`, `Load`, `Drop`); `leave_saving` - a dropped habitat takes the canvas only once the drawing is saved. |
| `crates/game_app/src/shell/shelf.rs`, `crates/game_app/src/plugins/shelf.rs` | The lists of habitats (`shelved`: the player's own first, newest first, then built-in; `Shelf::Home` cards carry a delete button), `Screen::DeleteHabitat` (`ask_delete`, `delete` -> `Effect::DeleteHabitat` or `Effect::Unsubscribe`), `habitat_gone`. Drawing: section titles with the dashed hint box (`dashed`, a nine-slice of `ui/drop_frame.png`), the button on a card, the portrait in the dialog. |
| `crates/game_app/src/shell/overlay.rs`, `crates/game_app/src/plugins/overlay.rs` | What happened to a habitat, as an overlay instead of the notice line: `Shell::overlay()` turns a habitat `Notice` into `Overlay { film, still, outcome, title, more, stays }`; the plugin slides it in, plays the film (12 pictures) and takes good news away after 5 s. Its window is `menu::Solid`: buttons below are not pressed through it, only a button marked `menu::OnTop` (its close button) is. |
| `crates/game_app/src/shell/arrival.rs`, `crates/game_app/src/plugins/dropping.rs` | A file over and on the window: `dropping::watch` reads `FileDragAndDrop` and imports (`session::import_habitat`), `dropping::stage` runs the timeline (`phase`: 1.2 s plate, 0.45 s flight) and has `crates/game_app/src/plugins/dropscene.rs` draw shade, frame, plate, film and the flying habitat (`draw`, `landing`), then `Shell::dropped` marks the card (`marked`) or opens the habitat in the creator. |
| `crates/game_app/src/plugins/dialog.rs` | `Layout::Dialog`: a question (up to three buttons) has its answers in one line at the east end - step back first, the main or the losing one last (`answers`, `tone`) - and is 520 to 660 wide (`width`); more buttons are a menu, one below the other, 440 wide. Text 18 px in lines of 26. |
| `crates/game_app/src/trade.rs`, `crates/game_app/src/plugins/market.rs` | Talking to the store about habitats: arrivals, publishing, and `Farewell`/`Parting` - an unsubscribe that waits up to 15 s (`PATIENCE`) for the store's answer before the habitat is deleted; `trade::part` refuses a second request for the same item, and `Notice::HabitatParting` is said meanwhile. A save on the way out of the creator sets `Shell::bound`: `Shell::habitat_saved` moves on only when the save succeeded, and only then is the drawing called by its new name. |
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
read the PNG; `--start menu|setup|picker|load|lab|creator|habitats|achievements|settings|credits` (and `pause|overview|founders`, over a running experiment; `lose|staged`, the two questions of a paused experiment; `extinct`, the question after an extinction, needs a save; `unsaved`, the creator's question before unsaved changes are left), `--locale <code>` (ten languages) and `--data-dir DIR`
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
  the same chronicle (`skipping_matches_ticking_and_headless`, the worker tests).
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
  `hit::under` (`ComputedNode::contains_point` and the node's `CalculatedClip`, at the
  `physical_cursor_position`). The run screen's buttons answer only on `Screen::Lab`
  (`press::answers`): under a dialog they are seen, not pressed.
- Typed text: `KeyboardInput::logical_key` (`Key::Character`), not `KeyCode`, so the keyboard
  layout is respected.
- `ScalingMode` lives in `bevy::camera`; the camera uses `ScalingMode::AutoMin` so the whole
  habitat fits any window. Evolies at z = 0, stage layers below (`Layer::depth`).
- **Two overlapping sprites at the same depth flicker**: their order changes from frame to
  frame. Every Evoly, in the habitat and behind the main menu, gets its own depth from
  `art::depth(base, index)`.
- The window icon: `bevy::winit::WINIT_WINDOWS` (a thread-local, so the system takes
  `NonSendMarker`), `get_window(entity)`, `set_window_icon` with a `winit::window::Icon`.
  On macOS the icon belongs to the bundle: `scripts/bundle-macos.sh` builds
  `target/bundle/rEvolution.app` with `packaging/macos/Info.plist` (`rdt app`); `cargo run` and
  the bare binary have none, and the bare binary opens a terminal.
- Window size: `window.resolution.width()` is in logical pixels (what the settings store),
  `physical_width()` in physical ones (what the whole-screen modes show).
- Pointer -> habitat: `Camera::viewport_to_world_2d`, then `view::to_habitat`.
- Screenshots: `bevy::render::view::window::screenshot::{Screenshot, save_to_disk}`; needs the
  `png` feature.
- **Rendering is split from types**: `bevy_sprite` + `bevy_sprite_render`, `bevy_ui` +
  `bevy_ui_render` must all be in the feature list (root `Cargo.toml`), or the window is black.
- **Fonts**: the default font is ASCII only. Menus and panels use the design fonts
  (`theme::Fonts`, see the `game-graphics` skill). They have **no arrow characters**: a
  direction is a rotated picture (`art::arrow_picture`, `UiTransform::from_rotation`).
  Check a new symbol in a screenshot.
- UI nodes: `Node.border_radius` (`BorderRadius::px`), `BorderColor::all`, `ImageNode` with
  `NodeImageMode::Tiled`, `UiScale` scales every node; `ComputedNode::inverse_scale_factor`
  undoes window factor **and** `UiScale`.
- A bar over the canvas: do not use a camera viewport (the UI is laid out in it too). Widen
  the projection and move the camera instead (`view::framing`).
- `bevy_log` is not enabled: the app prints nothing. Enable the feature if you need engine logs.
- System parameters trip `clippy::needless_pass_by_value`; plugin files carry one module-level
  `#![expect(...)]` with the reason. Add it to a new file only if the lint fires there. More
  than seven parameters trip `too_many_arguments`: split the system.

When unsure about a 0.20 API, read the crate source under `~/.cargo/registry/src/` or the
docs - do not trust examples written for older versions.

## Pictures

- They live in `assets/` in the repository root and are compiled into the binary by
  `bevy_embedded_assets` (`EmbeddedAssetPlugin`, added before `DefaultPlugins` in `main.rs`):
  the game is one file. Its build script finds the folder beside `target/`; a changed
  picture needs a rebuild.
- **Every sprite faces east.** The world rotates counter-clockwise (`Quat::from_rotation_z`), the
  UI clockwise (`UiTransform`): the same angle needs the opposite sign there.
- A habitat piece is a tiled surface plus a nine-slice frame, both two pixels per habitat unit.
- `Layer::color` is still used by the small habitat pictures: keep it close to the surfaces.
- The design and what is still to build: `docs/design/bevy-guide.md`; colours, fonts, widgets
  and layouts: the `game-graphics` skill.

## Coverage

`scripts/coverage.sh` ignores `main.rs` and `plugins/` (system bodies cannot run headless).
Everything else is measured - which is another reason logic belongs there.

## The opening

- `crates/game_app/src/shell/steps.rs`: `Shell::feats`, `step`, `shows(feature)`,
  `reaches(screen)`, `habitat_open(index)`, `staged(config)` (what a started experiment
  really is: seed `TIDEPOOL74` before the seed line opens, traits at 0 % before their step,
  an open habitat) and `standing()` for the achievements.
- `Shell::new` is a new player's shell; tests that are not about the opening use
  `Shell::unlocked`. On the command line: `--unlocked`.
- Rows are filtered where they are built (`rows.rs`: main menu, setup groups, pause menu,
  `standing_card` for the picker); screens are refused in `moves.rs` (`open`).
- The run: `playback::answers_at` (keys), `press::stage` (buttons hidden with
  `Display::None`), `selection::select` (the inspector), `sidebar::opened` (genes, traits).
- `session::note_progress` writes mastered habitats, ten generations and half-home into the
  career; its test pins the first experiment's table.
- Headless: `--from <FILE>` (founders of a save), `--mutation <R,S>`.
- Founders in the window: `crates/game_app/src/shell/founders.rs` (the line "Founders are"
  under Population, `Screen::FoundersPicker`, `UiAction::Founders`); starting then gives
  `Effect::Found(config, path)` and `session::found_lab` reads the save's population.
- Next habitat: `Shell::next_habitat` (the built-in habitat on screen is mastered and another
  is open and not mastered) shows `Control::NextHabitat` below the preserve switch and a line in
  the pause menu; `UiAction::NextHabitat` leaves the lab for the setup of that habitat.
- Preserve: `Control::Preserve { on }` at the foot of the sidebar (`crates/game_app/src/keep.rs`,
  `crates/game_app/src/plugins/keep.rs`, `Lab::preserve`). Sprites are respawned by `Lab::births`, not by the generation's
  number, because a preserved generation is born again under the same number.
- Changing the habitat: `Screen::HabitatChange` behind the pause menu
  (`crates/game_app/src/shell/habitats.rs`: `habitat_change`, `move_to`),
  `Effect::MoveTo` -> `Lab::move_to`. `session::note_progress` masters a habitat only by
  `Experiment::adapted_here`: the sticky `Progress::is_adapted` would credit the new habitat
  with what was reached in the old one.
- After an extinction: `Lab::died_out` is set by a recorded extinction - not for a preserved
  generation, not where the experiment has chosen founders (they come back by themselves)
  and not after `Lab::ask_no_more` (random founders for good, `Effect::AskNoMore`);
  `crates/game_app/src/plugins/extinct.rs` looks at it once (not during a tour; a
  fast-forward is told at its start what to do, `extinct::takeover` -> `worker::Takeover`:
  stop so that the window can ask, or run on) and `crates/game_app/src/shell/extinct.rs` decides: nothing before
  `ASK_FROM` (10) extinctions, without a save or before step 7; else `Screen::Extinct`. The
  answer holds for that experiment only and is saved with it (`Lab::quiet` ->
  `SaveGame::random_for_good`, carried through `session::save_lab` and `load_lab`;
  `Lab::unfound` takes it back) - never store it in the settings: it once
  turned the next experiment into one founded from a save. `Effect::Refound` -> `session::refound_lab` -> `Lab::refound`.
- The pause menu (`crates/game_app/src/shell/paused.rs`, drawn by
  `crates/game_app/src/plugins/paused.rs`, `Layout::Pause`): buttons for the game, then
  `Row::Group` and a `Row::Link` per thing of the experiment that can change, each with how
  it is now. Without a link the dialog is narrow. The same links stand on the settings page.
- The settings of a running experiment (`crates/game_app/src/shell/tuning.rs`, drawn by
  `crates/game_app/src/plugins/tuning.rs`, `Layout::Tuning`): `Screen::ExperimentSettings`
  is one page for reading and changing. The setup form is filled from the running settings
  when it opens; `Shell::unapplied` counts what differs (compared as written, through
  `overview::value`), a changed `Row::Stepper` carries `was`, `UiAction::Retune` applies
  (`Effect::Retune` -> `Lab::retune`) and goes back to where the page was opened from,
  `UiAction::Unstage` discards. Leaving with changes asks on `Screen::Staged(Onward)`.
  `UiAction::History(bool)` shows `Shell::changes` (`Row::Change`, from `Shell::history`,
  copied from the experiment by `extinct::history`). `Shell::tunes` says whether the player
  may change anything: otherwise the page shows `Row::Facts` and no foot. A notice on this
  page is the `Row::Status` of its foot; `tuning::forget` takes "Copied" away after 3 s.
  In this layout a `Row::Stepper` right after a `Row::Check` is that box's value.
- Before generations are lost (`crates/game_app/src/shell/losing.rs`): `Shell::progress`
  knows how far the experiment is (`extinct::history` tells it, only while a menu is open)
  and how far it was when last saved, loaded or started. `UiAction::Restart` and leaving
  for the main menu go to `Screen::Lose(Going)` when `Shell::loses` says so.
  `UiAction::SaveAnd` there emits `Effect::Save` under the experiment's name (or opens the
  save dialog) and remembers where to go; `effects::perform` hands the outcome to
  `Shell::saved`, which goes on only after a save that worked. `Settings::ask_unsaved`
  switches the question off ("Never ask again") and on again (settings screen).
- Other founders (`crates/game_app/src/shell/retune.rs`): `Screen::Refound` lists "Random"
  (`Effect::Unfound` -> `Lab::unfound`) and the saves (`Effect::Resettle` ->
  `session::resettle_lab`), the one in use marked (`Shell::founded`, kept in step by
  `extinct::history`).
- Dates on habitat cards: `Card::dates` (`Shell::dates` in
  `crates/game_app/src/shell/shelf.rs`), the day only through `DateTime::day` and the
  pattern `date` of each language.

## Callouts

- `crates/game_app/src/shell/tour.rs`: `stops(step)` (no catch-all: a new step needs its
  callouts), `Shell::untold`, `tour_due`, `begin_tour(generation)`, `callout()`,
  `UiAction::CalloutNext`. The tour of `Step::Habitats` ends at the sidebar: there the
  button "Next habitat" stands for the first time. The end of a tour puts the step into `career.explained` and asks
  for `Effect::SaveCareer`.
- `crates/game_app/src/plugins/bubble.rs`: `place` and `shades`, pure and tested.
  `crates/game_app/src/plugins/callout.rs`: `draw`
  finds the target - a part of the habitat through the camera, or every node marked
  `Explained(target)` - and rebuilds the overlay only when callout or place changed.
- While `shell.tour` is set, `callout::quiet` stops the simulation, the run's keys, its
  buttons and the click on an Evoly; `menu::clicks` lets only the callout's button through.
- A fresh data folder with `--start lab --screenshot` therefore shows the first callout.
  Use `--unlocked` to screenshot a run without one.
- The texts are the area `opening` of `domain_i18n`; it also holds the words for the
  founders line, changing the habitat, preserving and the question after an extinction.

## The last generation on screen, mastered habitats of one's own

- `Lab::last()` is how the generation culled last on screen went - also a preserved one,
  which the chronicle does not record. The sidebar and the chart caption read it
  (`crates/game_app/src/readout.rs`), not `chronicle().latest()`.
- `session::note_own` marks the custom habitat an experiment lives in as mastered once it
  `adapted_here()`: in its file (`Library::note_mastered`) and in `Shell::customs`. The
  habitat cards give a custom habitat a standing without a level
  (`Card::standing: Option<(Option<Level>, Access)>`), so a mastered one shows the medal.
- The CLI refuses settings outside `domain_experiment::limits` (`ExperimentConfig::check`).

