//! The layout of the bars around a running experiment: the counters on top, the controls
//! below, and the screen shown while fast-forwarding. What they say comes from `hud`.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::callout::Explained;
use super::chart::chart_block;
use super::hud::{BOTTOM, SIDE, SPEEDS, Slot, TILES, TOP};
use super::press::{Control, Press};
use super::theme::{ABYSS, EVOLY, EVOLY_BRIGHT, Fonts, HULL, INK, Icon, LIFT, MIST, SHELL};
use super::widgets::{Kit, icon, rounded, words};
use crate::shell::Target;

const CHART_HEIGHT: f32 = 50.0;
/// The tile that counts the Evolies in the refuge.
const IN_REFUGE: usize = 2;

/// A panel of the run; shown only while an experiment is on screen.
#[derive(Debug, Component)]
pub(crate) struct RunPanel;

/// The panel that takes the whole window while fast-forwarding.
#[derive(Debug, Component)]
pub(crate) struct FastPanel;

/// The filled part of the lifespan bar.
#[derive(Debug, Component)]
pub(crate) struct LifeBar;

/// The picture on the pause button: what a press would do.
#[derive(Debug, Component)]
pub(crate) struct PauseIcon;

fn panel(place: Node) -> Node {
    Node { position_type: PositionType::Absolute, ..place }
}

pub(crate) fn text(slot: Slot, font: TextFont, color: Color) -> impl Bundle {
    (slot, Text::new(""), font, TextColor(color))
}

/// A button of the run: an icon, a text that follows the language, or a fixed text.
fn control(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    control: Control,
    (picture, caption, fixed): (Option<Icon>, Option<Slot>, &str),
    (width, height): (Val, f32),
) {
    let node = Node {
        width,
        height: Val::Px(height),
        padding: UiRect::horizontal(Val::Px(12.0)),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(10.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: Val::Px(8.0),
        flex_shrink: 0.0,
        ..default()
    };
    let press = Press { control, rest: HULL, hover: LIFT };
    parent.spawn((press, node, BackgroundColor(HULL), BorderColor::all(HULL))).with_children(
        |inside| {
            if let Some(picture) = picture {
                inside.spawn(icon(kit, picture, 16.0, SHELL));
            }
            if let Some(slot) = caption {
                inside.spawn(text(slot, kit.fonts.display(14.0), SHELL));
            } else if !fixed.is_empty() {
                inside.spawn(words(fixed, kit.fonts.display(14.0), SHELL));
            }
        },
    );
}

fn top_bar(commands: &mut Commands, kit: &Kit) {
    let (zero, side) = (Val::Px(0.0), Val::Px(SIDE));
    let top = Node {
        top: zero,
        left: zero,
        right: side,
        height: Val::Px(TOP),
        padding: UiRect::horizontal(Val::Px(16.0)),
        align_items: AlignItems::Center,
        column_gap: Val::Px(22.0),
        ..default()
    };
    let tile = |parent: &mut ChildSpawnerCommands, index: usize| {
        let column = Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, ..default() };
        let mut counter = parent.spawn(column);
        if index == IN_REFUGE {
            counter.insert(Explained(Target::Counter));
        }
        counter.with_children(|lines| {
            lines.spawn(text(Slot::TileValue(index), kit.fonts.display(15.0), SHELL));
            lines.spawn(text(Slot::TileLabel(index), kit.fonts.text(11.0), MIST));
        });
    };
    commands
        .spawn((RunPanel, panel(top), BackgroundColor(ABYSS), Visibility::Hidden))
        .with_children(|top| {
            tile(top, 0);
            tile(top, 1);
            let life = Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                align_items: AlignItems::FlexEnd,
                ..default()
            };
            top.spawn((life, Explained(Target::Lifespan))).with_children(|life| {
                life.spawn(text(Slot::Life, kit.fonts.strong(12.0), SHELL));
                let track = Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(8.0),
                    border_radius: rounded(4.0),
                    overflow: Overflow::clip(),
                    ..default()
                };
                life.spawn((track, BackgroundColor(HULL))).with_children(|track| {
                    let done = Node { height: Val::Percent(100.0), ..default() };
                    track.spawn((LifeBar, done, BackgroundColor(EVOLY)));
                });
            });
            for index in 2..TILES {
                tile(top, index);
            }
        });
}

fn bottom_bar(commands: &mut Commands, kit: &Kit) {
    let zero = Val::Px(0.0);
    let bottom = Node {
        left: zero,
        right: Val::Px(SIDE),
        bottom: zero,
        height: Val::Px(BOTTOM),
        padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
        column_gap: Val::Px(16.0),
        align_items: AlignItems::Center,
        ..default()
    };
    commands
        .spawn((RunPanel, panel(bottom), BackgroundColor(ABYSS), Visibility::Hidden))
        .with_children(|bottom| {
            let round = Node {
                width: Val::Px(56.0),
                height: Val::Px(56.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: rounded(28.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            };
            let pause =
                Press { control: Control::Key(KeyCode::Space), rest: EVOLY, hover: EVOLY_BRIGHT };
            bottom
                .spawn((pause, round, BackgroundColor(EVOLY), BorderColor::all(EVOLY)))
                .with_children(|round| {
                    round.spawn((PauseIcon, icon(kit, Icon::Pause, 24.0, INK)));
                });
            let buttons = Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                flex_shrink: 0.0,
                ..default()
            };
            bottom.spawn((buttons, Explained(Target::Controls))).with_children(|buttons| {
                let row = || Node { column_gap: Val::Px(6.0), ..default() };
                buttons.spawn(row()).with_children(|speeds| {
                    for (speed, key) in SPEEDS {
                        let caption = format!("{}x", speed.ticks());
                        let size = (Val::Px(58.0), 32.0);
                        control(speeds, kit, Control::Key(key), (None, None, &caption), size);
                    }
                });
                buttons.spawn(row()).with_children(|forward| {
                    let size = (Val::Auto, 34.0);
                    let until = (Some(Icon::Until), Some(Slot::Until), "");
                    control(forward, kit, Control::Key(KeyCode::Digit6), until, size);
                    let skip = (Some(Icon::Next), Some(Slot::Skip), "");
                    control(forward, kit, Control::Key(KeyCode::Digit7), skip, size);
                    let settings = (Some(Icon::Settings), Some(Slot::Settings), "");
                    control(forward, kit, Control::Settings, settings, size);
                });
            });
            chart_block(bottom, kit, CHART_HEIGHT);
        });
}

fn fast_panel(commands: &mut Commands, kit: &Kit) {
    let zero = Val::Px(0.0);
    let fast = Node {
        top: zero,
        left: zero,
        right: zero,
        bottom: zero,
        padding: UiRect::axes(Val::Px(64.0), Val::Px(40.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(14.0),
        ..default()
    };
    commands
        .spawn((RunPanel, FastPanel, panel(fast), BackgroundColor(ABYSS), Visibility::Hidden))
        .with_children(|fast| {
            fast.spawn(text(Slot::FastTitle, kit.fonts.text(16.0), MIST));
            fast.spawn(text(Slot::FastGeneration, kit.fonts.display(68.0), EVOLY));
            fast.spawn(text(Slot::FastLines, kit.fonts.medium(19.0), SHELL));
            let rest = Node { flex_grow: 1.0, ..default() };
            fast.spawn(rest);
            let chart = Node { width: Val::Percent(100.0), ..default() };
            fast.spawn(chart).with_children(|chart| chart_block(chart, kit, 170.0));
            let stop = (Some(Icon::Pause), Some(Slot::Stop), "");
            control(fast, kit, Control::Key(KeyCode::Space), stop, (Val::Px(180.0), 46.0));
        });
}

pub(crate) fn setup(mut commands: Commands, fonts: Res<Fonts>, server: Res<AssetServer>) {
    let kit = Kit { fonts: &fonts, server: &server, current: None };
    top_bar(&mut commands, &kit);
    bottom_bar(&mut commands, &kit);
    fast_panel(&mut commands, &kit);
}
