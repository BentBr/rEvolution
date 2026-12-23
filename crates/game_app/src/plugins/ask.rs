//! The question in front of a running experiment: how many generations to skip.
//! What it says comes from `texts::question`; its keys are handled by `playback`.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::press::{Control, Press};
use super::theme::{ABYSS, EVOLY, EVOLY_BRIGHT, Fonts, HULL, INK, Icon, LIFT, MIST, SHELL, VEIL};
use super::widgets::{Kit, icon, rounded};
use crate::lab::Playback;
use crate::shell::Shell;
use crate::texts::{Question, question};

/// The veil over the window with the question on it.
#[derive(Debug, Component)]
pub(crate) struct AskPanel;

/// One text of the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub(crate) enum Line {
    Title,
    Ask,
    Typed,
    Hint,
    Start,
    Cancel,
}

impl Line {
    fn of(self, asked: &Question) -> &str {
        match self {
            Self::Title => &asked.title,
            Self::Ask => &asked.ask,
            Self::Typed => &asked.typed,
            Self::Hint => &asked.hint,
            Self::Start => &asked.start,
            Self::Cancel => &asked.cancel,
        }
    }
}

fn line(line: Line, font: TextFont, color: Color) -> impl Bundle {
    (line, Text::new(""), font, TextColor(color))
}

/// A button of the question: it does what its key does.
fn button(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (key, picture, caption): (KeyCode, Icon, Line),
    (rest, hover, ink): (Color, Color, Color),
) {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        height: Val::Px(46.0),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(12.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: Val::Px(8.0),
        ..default()
    };
    let press = Press { control: Control::Key(key), rest, hover };
    parent.spawn((press, node, BackgroundColor(rest), BorderColor::all(rest))).with_children(
        |inside| {
            inside.spawn(icon(kit, picture, 18.0, ink));
            inside.spawn(line(caption, kit.fonts.display(16.0), ink));
        },
    );
}

pub(crate) fn setup(mut commands: Commands, fonts: Res<Fonts>, server: Res<AssetServer>) {
    let kit = Kit { fonts: &fonts, server: &server, current: None };
    let zero = Val::Px(0.0);
    let cover = Node {
        position_type: PositionType::Absolute,
        top: zero,
        left: zero,
        right: zero,
        bottom: zero,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    // Above the bars and the sidebar, below the pop-up and the tooltip.
    let root = (AskPanel, cover, BackgroundColor(VEIL), GlobalZIndex(80), Visibility::Hidden);
    commands.spawn(root).with_children(|veil| {
        let card = Node {
            width: Val::Px(460.0),
            padding: UiRect::all(Val::Px(28.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(14.0),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: rounded(18.0),
            ..default()
        };
        veil.spawn((card, BackgroundColor(ABYSS), BorderColor::all(HULL))).with_children(|card| {
            card.spawn(line(Line::Title, kit.fonts.display(26.0), SHELL));
            card.spawn(line(Line::Ask, kit.fonts.text(16.0), MIST));
            let field = Node {
                height: Val::Px(64.0),
                padding: UiRect::horizontal(Val::Px(18.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: rounded(12.0),
                align_items: AlignItems::Center,
                ..default()
            };
            card.spawn((field, BackgroundColor(HULL), BorderColor::all(EVOLY))).with_children(
                |field| {
                    field.spawn(line(Line::Typed, kit.fonts.display(34.0), EVOLY));
                },
            );
            card.spawn(line(Line::Hint, kit.fonts.text(13.0), MIST));
            let buttons = Node { column_gap: Val::Px(12.0), ..default() };
            card.spawn(buttons).with_children(|buttons| {
                let cancel = (KeyCode::Escape, Icon::Close, Line::Cancel);
                button(buttons, &kit, cancel, (HULL, LIFT, SHELL));
                let start = (KeyCode::Enter, Icon::Next, Line::Start);
                button(buttons, &kit, start, (EVOLY, EVOLY_BRIGHT, INK));
            });
        });
    });
}

/// Shows the question while a number is being asked for, with what was typed so far.
pub(crate) fn show(
    shell: Res<Shell>,
    playback: Res<Playback>,
    mut panels: Query<&mut Visibility, With<AskPanel>>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    let asked = playback.entry.map(|typed| question(typed, shell.locale));
    let wanted = if asked.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    for mut visibility in &mut panels {
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
    let Some(asked) = asked else { return };
    for (line, mut text) in &mut lines {
        let said = line.of(&asked);
        if **text != said {
            said.clone_into(&mut text);
        }
    }
}
