//! The lines of the setup form: a name, its value and the buttons that change it,
//! or a box that is ticked or not.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::menu::Clickable;
use super::theme::{ABYSS, EVOLY, Icon, LIFT, RADIUS_CONTROL, SHELL};
use super::tooltip::Hint;
use super::widgets::{Kit, Tone, VALUE_WIDTH, icon, icon_button, line, rounded, words};
use crate::shell::UiAction;

/// Something that is on or off: a box, ticked while it is on, and what it stands
/// for. A click anywhere on the line switches it over.
pub(crate) fn check(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, hint): (&str, &str),
    on: bool,
    action: UiAction,
) {
    let row = Node { min_height: Val::Px(40.0), ..line(12.0) };
    parent.spawn((row, Hint(hint.to_owned()))).with_children(|row| {
        let (rest, hover) = if on { (EVOLY, EVOLY) } else { (ABYSS, LIFT) };
        let frame = Node {
            width: Val::Px(26.0),
            height: Val::Px(26.0),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: rounded(7.0),
            // An empty box is as dark as a page: its edge shows where it is.
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        };
        let edge = BorderColor::all(if on { EVOLY } else { LIFT });
        row.spawn((Clickable::new(action, rest, hover), frame, BackgroundColor(rest), edge))
            .with_children(|frame| {
                if on {
                    frame.spawn(icon(kit, Icon::Check, 18.0, ABYSS));
                }
            });
        row.spawn(words(label, kit.fonts.text(16.0), SHELL));
    });
}

/// A labelled value with "less" and "more" to either side; the line explains itself
/// in a tooltip.
pub(crate) fn stepper(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, value, hint): (&str, &str, &str),
    (down, up): (Option<UiAction>, UiAction),
    (edit, typing): (Option<UiAction>, bool),
) {
    let row = Node { min_height: Val::Px(46.0), ..line(8.0) };
    parent.spawn((row, Hint(hint.to_owned()))).with_children(|row| {
        let name = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() };
        row.spawn(name).with_children(|name| {
            name.spawn(words(label, kit.fonts.text(16.0), SHELL));
        });
        let well = Node { flex_shrink: 0.0, border_radius: rounded(RADIUS_CONTROL), ..line(0.0) };
        row.spawn((well, BackgroundColor(ABYSS))).with_children(|well| {
            if let Some(less) = down {
                icon_button(well, kit, Icon::Minus, less, (38.0, Tone::Raised));
            }
            // A line with one button gives its value the room of the other.
            let width = if down.is_some() { VALUE_WIDTH } else { VALUE_WIDTH + 38.0 };
            let shown = Node {
                width: Val::Px(width),
                height: Val::Px(38.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(4.0)),
                column_gap: Val::Px(2.0),
                ..default()
            };
            // A value that can be typed answers a click; while it is typed it is lit
            // and a caret stands behind it.
            let rest = if typing { LIFT } else { ABYSS };
            let mut field = well.spawn((shown, BackgroundColor(rest)));
            if let Some(action) = edit {
                field.insert(Clickable::new(action, rest, LIFT));
            }
            field.with_children(|inside| {
                inside.spawn((
                    words(value, kit.fonts.strong(16.0), SHELL),
                    TextLayout { justify: Justify::Center, ..default() },
                ));
                if typing {
                    let caret = Node { width: Val::Px(2.0), height: Val::Px(20.0), ..default() };
                    inside.spawn((caret, BackgroundColor(EVOLY)));
                }
            });
            let more = if matches!(up, UiAction::Reseed) { Icon::Dice } else { Icon::Plus };
            icon_button(well, kit, more, up, (38.0, Tone::Raised));
        });
    });
}
