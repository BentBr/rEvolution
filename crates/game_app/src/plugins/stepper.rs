//! The lines of the setup form: a name, its value and the buttons that change it,
//! or a box that is ticked or not.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::menu::Clickable;
use super::theme::{ABYSS, EMBER, EVOLY, Icon, LIFT, RADIUS_CONTROL, SHELL};
use super::tooltip::Hint;
use super::widgets::{Kit, Tone, VALUE_WIDTH, icon, icon_button, line, rounded, words};
use crate::shell::UiAction;

/// The box of something that is on or off: ticked while it is on. A click switches
/// it over.
pub(crate) fn tick(parent: &mut ChildSpawnerCommands, kit: &Kit, on: bool, action: UiAction) {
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
    parent
        .spawn((Clickable::new(action, rest, hover), frame, BackgroundColor(rest), edge))
        .with_children(|frame| {
            if on {
                frame.spawn(icon(kit, Icon::Check, 18.0, ABYSS));
            }
        });
}

/// Something that is on or off: a box, ticked while it is on, and what it stands
/// for. A click on the box switches it over.
pub(crate) fn check(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, hint): (&str, &str),
    on: bool,
    action: UiAction,
) {
    let row = Node { min_height: Val::Px(40.0), ..line(12.0) };
    parent.spawn((row, Hint(hint.to_owned()))).with_children(|row| {
        tick(row, kit, on, action);
        row.spawn(words(label, kit.fonts.text(16.0), SHELL));
    });
}

/// How large the well of a value is: its buttons, the room of the value, and whether
/// it is marked as changed.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Well {
    pub(crate) button: f32,
    pub(crate) value: f32,
    pub(crate) changed: bool,
    /// What was typed into it was not taken.
    pub(crate) wrong: bool,
}

/// The ring around a value and the colour of its digits: wrong comes before changed.
const fn marks(size: Well) -> (Color, Color) {
    if size.wrong {
        (EMBER, EMBER)
    } else if size.changed {
        (EVOLY, SHELL)
    } else {
        (Color::NONE, SHELL)
    }
}

/// A value with "less" and "more" to either side, on a dark well. A changed one has
/// a ring around it.
pub(crate) fn well(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    value: &str,
    (down, up): (Option<UiAction>, UiAction),
    (edit, typing): (Option<UiAction>, bool),
    size: Well,
) {
    let node = Node { flex_shrink: 0.0, border_radius: rounded(RADIUS_CONTROL), ..line(0.0) };
    let (ring, ink) = marks(size);
    let marked = Outline::new(Val::Px(3.0), Val::ZERO, ring);
    parent.spawn((node, BackgroundColor(ABYSS), marked)).with_children(|well| {
        if let Some(less) = down {
            icon_button(well, kit, Icon::Minus, less, (size.button, Tone::Raised));
        }
        // A line with one button gives its value the room of the other.
        let width = if down.is_some() { size.value } else { size.value + size.button };
        let shown = Node {
            width: Val::Px(width),
            height: Val::Px(size.button),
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
                words(value, kit.fonts.strong(16.0), ink),
                TextLayout { justify: Justify::Center, ..default() },
            ));
            if typing {
                let caret = Node { width: Val::Px(2.0), height: Val::Px(20.0), ..default() };
                inside.spawn((caret, BackgroundColor(EVOLY)));
            }
        });
        let more = if matches!(up, UiAction::Reseed) { Icon::Dice } else { Icon::Plus };
        icon_button(well, kit, more, up, (size.button, Tone::Raised));
    });
}

/// A labelled value with "less" and "more" to either side; the line explains itself
/// in a tooltip.
pub(crate) fn stepper(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, value, hint): (&str, &str, &str),
    steps: (Option<UiAction>, UiAction),
    typed: (Option<UiAction>, bool),
    wrong: bool,
) {
    let row = Node { min_height: Val::Px(46.0), ..line(8.0) };
    parent.spawn((row, Hint(hint.to_owned()))).with_children(|row| {
        let name = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() };
        row.spawn(name).with_children(|name| {
            name.spawn(words(label, kit.fonts.text(16.0), SHELL));
        });
        let size = Well { button: 38.0, value: VALUE_WIDTH, changed: false, wrong };
        well(row, kit, value, steps, typed, size);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_value_is_red_and_that_comes_before_changed() {
        let plain = Well { button: 40.0, value: 104.0, changed: false, wrong: false };
        assert_eq!(marks(plain), (Color::NONE, SHELL), "nothing to mark");
        let changed = Well { changed: true, ..plain };
        assert_eq!(marks(changed), (EVOLY, SHELL), "changed: a ring, the digits as they are");
        let wrong = Well { wrong: true, ..changed };
        assert_eq!(marks(wrong), (EMBER, EMBER), "wrong: ring and digits in the warning colour");
    }
}
