# Building the design in Bevy

## 1. What is built

- `assets/` holds every picture and font. The build compiles the folder into the binary (`bevy_embedded_assets`, set up in `crates/game_app/src/main.rs`): the game is one file and needs no folder beside it. A changed picture shows after the next build.
- `crates/game_app/src/plugins/art.rs` and `crates/game_app/src/plugins/view.rs` draw textured habitats and animated Evolies that turn to their heading, hatch, and turn green in the refuge. The selected one has a ring.
- `crates/game_app/src/plugins/theme.rs` holds the colours, radii, fonts and icons, and scales the interface from the designed 1280 x 720 to the window.
- Every menu is drawn from the design: main menu over a pool with drifting Evolies, setup with the habitat picture and grouped settings, habitat picker and habitat list as picture cards, achievements as badge cards with a progress bar, load, settings, credits, the dialogs (a question has its answers in a row, a text field its frame and caret: `crates/game_app/src/plugins/dialog.rs`, `crates/game_app/src/plugins/field.rs`) (`crates/game_app/src/plugins/screens.rs`, `crates/game_app/src/plugins/opening.rs`, `crates/game_app/src/plugins/cards.rs`, `crates/game_app/src/plugins/widgets.rs`).
- A running experiment has opaque panels around the habitat: top bar with counters and the lifespan bar, sidebar, bottom bar with the run controls and the survival chart of all generations; the camera fits the habitat into what is left (`crates/game_app/src/plugins/bars.rs`, `crates/game_app/src/plugins/stage.rs`).
- The habitat creator as designed in `docs/design/habitat-creator.md`: top bar, tool rail and bottom bar around the canvas, undo and redo (`crates/game_app/src/plugins/workbench.rs`, `crates/game_app/src/plugins/rail.rs`); the list of habitats with the player's own first and a delete button on their cards (`crates/game_app/src/plugins/shelf.rs`).
- The overlay that tells what happened to a habitat, with its film (`crates/game_app/src/plugins/overlay.rs`), and a dropped file: shade, plate, flight and ring (`crates/game_app/src/plugins/dropping.rs`, `crates/game_app/src/plugins/dropscene.rs`).
- Tooltip and achievement pop-up (with the badge) use the design's colours and fonts.
- Run controls to click: pause, the seven speeds, "until all survive", "skip generations" (`crates/game_app/src/plugins/press.rs`).
- The sidebar as designed: population or selected Evoly, gene arrows as pictures, the active gene in amber, family line with buttons (`crates/game_app/src/plugins/sidepanel.rs`).
- The fast-forward screen with its large counter, the results and the chart.
- Settings for display mode, window size, interface scale (70 to 120 %) and three sound levels with mute (`crates/game_app/src/shell/prefs.rs`, `crates/game_app/src/plugins/controls.rs`, `crates/game_app/src/plugins/display.rs`).

## 2. What is open

- Habitat pictures in the load list (a save's summary does not carry its habitat yet).
- "Keep this resolution?" after a change. Highlighting in the creator (the outlines in `assets/editor` are not used).
- A setting "without motion" for the overlay and the drop.
- Sounds for what happens in an experiment (the cull, total adaptation): music and the sounds of the buttons are built, see `docs/design/music.md`.

## 3. How rotation works

Pictures face east. `Evoly::action(..)` already returns the net thrust, so the angle is one line:

```rust
let angle = thrust.y.atan2(thrust.x);            // counter-clockwise from east
transform.rotation = Quat::from_rotation_z(angle); // world: +y is north
UiTransform::from_rotation(Rot2::radians(-angle)); // UI: +y is down, so the sign flips
```

Below a thrust of 0.1 an Evoly rests: keep its last heading. `atan2` is fine in `game_app`, because the result only reaches the screen. It must not enter a `domain_*` crate.

## 4. The sheets

Every form has its own folder, `evoly/form_01` to `evoly/form_10`.

| File | Cells of 128 px | Shows |
|---|---|---|
| `swim.png` | 8 × 3 | swimming; rows are slim, medium, stout by vitality |
| `sheltered.png` | 8 × 3 | in the refuge |
| `hatch.png` | 6 × 1 | the first 18 ticks of a life |
| `perish.png` | 6 × 1 | outside the refuge at the cull |
| `states.png` | 5 × 3 | exhausted, dazed, attacking, slain, stuck in tar |

A cell is drawn 66 habitat units wide. The body fills about 40% of it. The simulated Evoly stays a point at the centre of its body.

## 5. Habitat pieces of any size

Each piece is two sprites of the same size: a repeating `_tile.png` and a nine-slice `_frame.png` on top. Both have two pixels per habitat unit, hence the `0.5`.

```rust
SpriteImageMode::Tiled { tile_x: true, tile_y: true, stretch_value: 0.5 }
SpriteImageMode::Sliced(TextureSlicer {
    border: BorderRect::all(20.0),
    max_corner_scale: 0.5,
    ..default()
})
```

`editor/outline_move.png` and `editor/outline_erase.png` work the same way with a border of 24 px. Spawn one over the piece that `HabitatDraft::pick` finds under the pointer.

## 6. Fonts

```rust
#[derive(Debug, Resource)]
struct Fonts {
    display: Handle<Font>,
    text: Handle<Font>,
    strong: Handle<Font>,
}

fn load_fonts(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        display: server.load("fonts/Fredoka-SemiBold.ttf"),
        text: server.load("fonts/AtkinsonHyperlegibleNext-Regular.ttf"),
        strong: server.load("fonts/AtkinsonHyperlegibleNext-Bold.ttf"),
    });
}

fn sized(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont { font: FontSource::Handle(font.clone()), ..TextFont::from_font_size(size) }
}
```

The game loads these through `theme::Fonts`, and Nunito beside them for the languages the two have no letters for. None of them has arrow characters: a direction is always a picture.

## 7. Gene arrows and the active gene

```rust
#[derive(Debug, Resource)]
struct GeneArt {
    rest: Handle<Image>,
    weak: Handle<Image>,
    medium: Handle<Image>,
    strong: Handle<Image>,
}

/// The arrow for one motor gene, turned to where it pushes.
fn gene_arrow(art: &GeneArt, thrust: Point, ink: Color) -> impl Bundle {
    let strength = thrust.x.hypot(thrust.y);
    let angle = facing(thrust);
    let image = match angle {
        None => &art.rest,
        Some(_) if strength < 0.35 => &art.weak,
        Some(_) if strength < 0.75 => &art.medium,
        Some(_) => &art.strong,
    };
    (
        Node { width: Val::Px(26.0), height: Val::Px(26.0), ..default() },
        ImageNode::new(image.clone()).with_color(ink),
        // The UI's y axis points down, so the angle changes its sign.
        UiTransform::from_rotation(Rot2::radians(-angle.unwrap_or(0.0))),
    )
}
/// A gene row; the active one is the only filled one.
fn gene_row(active: bool) -> impl Bundle {
    let fill = if active { Color::srgb_u8(0xff, 0xc2, 0x4d) } else { Color::srgb_u8(0x12, 0x38, 0x40) };
    (
        Node {
            height: Val::Px(48.0),
            padding: UiRect::horizontal(Val::Px(9.0)),
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(11.0)),
            ..default()
        },
        BackgroundColor(fill),
    )
}
```

`Action::gene_index` says which gene is active. Compare it with the row's index and rebuild the row only when it changes.

## 8. Habitat pictures

`stage::miniature` works out a habitat small from its own rectangles and `cards::habitat_picture` draws it: on the cards of the picker and of the creator's load screen, in the delete dialog and as the picture that flies in after a drop. For the textured look give its nodes an `ImageNode` with `NodeImageMode::Tiled` and the tiles from `assets/habitat`.

## 9. Tooltips

They are built. The design puts them on `shell` with `ink` text, 330 px wide, under the row instead of beside the pointer, with default and range in bold.

## 10. Settings

```rust
#[derive(Debug, Clone, Copy, PartialEq, Resource)]
struct Preferences {
    mode: WindowMode,
    resolution: (f32, f32),
    ui_scale: f32,
    overall: f32,
    music: f32,
}

#[derive(Debug, Component)]
struct Music;

/// Runs whenever the preferences change: `apply.run_if(resource_changed::<Preferences>)`.
fn apply(
    wanted: Res<Preferences>,
    mut scale: ResMut<UiScale>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut music: Query<&mut AudioSink, With<Music>>,
) {
    scale.0 = wanted.ui_scale;
    for mut window in &mut windows {
        window.mode = wanted.mode;
        if wanted.mode == WindowMode::Windowed {
            window.resolution.set(wanted.resolution.0, wanted.resolution.1);
        }
    }
    for mut sink in &mut music {
        sink.set_volume(Volume::Linear(wanted.overall * wanted.music));
    }
}

const BORDERLESS: WindowMode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
```

Add the new values to `Settings` in `infra_persistence` with `#[serde(default)]`, so existing `settings.json` files still load. After a resolution change ask "Keep this resolution?" and go back after ten seconds without an answer.

## 11. Sound

Bevy is built with `"bevy_audio"` and `"vorbis"` (its features in the workspace `Cargo.toml`); every track and sound is Ogg Vorbis, so `"mp3"` is not needed. Which track plays where is `crates/game_app/src/soundtrack.rs`, carried out by `crates/game_app/src/plugins/music.rs`. `GlobalVolume` does not reach music that is already playing, so set the volume on the `AudioSink` as in section 10.

```rust
fn play(commands: &mut Commands, server: &AssetServer, track: &'static str, volume: f32) {
    commands.spawn((
        Music,
        AudioPlayer::new(server.load(track)),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(volume)),
    ));
}
```

## 12. Still to build in the game

- **A pause at the cull.** `Lab::tick` starts the next generation at once, so `perish.png` has no moment to play. Hold the finished generation for 1.6 seconds in the view and keep `roll_over` unchanged. This is already in milestone M1.
- **Smooth movement at 1×.** The simulation moves 30 times a second. Draw between the last two positions with `Time<Fixed>::overstep_fraction()`.
- The panels and the survival chart are built (section 1).
