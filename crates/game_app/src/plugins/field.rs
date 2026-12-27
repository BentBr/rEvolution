//! The text field: a framed box to type into, its name above it and a blinking caret.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::menu::Clickable;
use super::theme::{ABYSS, EDGE, EVOLY, HULL, MIST, SHELL};
use super::widgets::{Kit, icon, line, look, rounded, words};
use crate::shell::UiAction;

/// Seconds the caret of a text field is there, and then is not.
const BLINK: f32 = 0.53;

/// The caret of the field that is typed into.
#[derive(Debug, Component)]
pub(crate) struct Caret;

/// Whether the caret is to be seen `seconds` after the game started.
pub(crate) fn caret_shows(seconds: f32) -> bool {
    (seconds / BLINK).rem_euclid(2.0) < 1.0
}

/// Lets the caret of a text field blink.
pub(crate) fn blink(time: Res<Time>, mut carets: Query<&mut Visibility, With<Caret>>) {
    let wanted =
        if caret_shows(time.elapsed_secs()) { Visibility::Inherited } else { Visibility::Hidden };
    for mut seen in &mut carets {
        if *seen != wanted {
            *seen = wanted;
        }
    }
}

/// A framed box to type or paste into, its name above it. While nothing is typed it
/// says what it is for; a click starts the typing, and the frame and a blinking caret
/// show where the keys go.
pub(crate) fn entry(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, value): (&str, &str),
    action: UiAction,
    typing: bool,
) {
    parent.spawn(line(6.0)).with_children(|name| {
        if let Some(picture) = look(action).0 {
            name.spawn(icon(kit, picture, 18.0, MIST));
        }
        name.spawn(words(label, kit.fonts.strong(15.0), SHELL));
    });
    let node = Node {
        width: Val::Percent(100.0),
        min_height: Val::Px(46.0),
        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(9.0),
        ..line(2.0)
    };
    let frame = BorderColor::all(if typing { EVOLY } else { EDGE });
    let surface = (Clickable::new(action, ABYSS, HULL), node, BackgroundColor(ABYSS), frame);
    parent.spawn(surface).with_children(|inside| {
        let ink = if typing { SHELL } else { MIST };
        inside.spawn(words(value, kit.fonts.text(17.0), ink));
        if typing {
            let caret = Node { width: Val::Px(2.0), height: Val::Px(22.0), ..default() };
            inside.spawn((Caret, caret, BackgroundColor(EVOLY)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caret_is_there_and_gone_in_turns() {
        assert!(caret_shows(0.0), "there at first");
        assert!(caret_shows(0.5), "for about half a second");
        assert!(!caret_shows(0.6), "then gone");
        assert!(!caret_shows(1.0), "for as long");
        assert!(caret_shows(1.1), "and there again");
    }
}
