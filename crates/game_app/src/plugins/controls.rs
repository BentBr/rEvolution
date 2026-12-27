//! The controls of the settings screen: a choice of one among a few, and a slider that
//! is dragged with the mouse.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use domain_i18n::Locale;

use super::hit;
use super::menu::{Clickable, Pending};
use super::theme::{EVOLY, EVOLY_BRIGHT, HULL, INK, Icon, KeepFont, LIFT, MIST, SHELL};
use super::widgets::{Kit, Shape, Tone, button, icon, icon_button, line, look, rounded, words};
use crate::shell::{Dial, Shell, UiAction};

/// The width of a settings line, of its label and of a slider's track.
const ROW: f32 = 760.0;
const LABEL: f32 = 200.0;
/// The names of an experiment's settings are longer than those of the window's.
const FACT_LABEL: f32 = 340.0;
/// How wide a language with its flag is: five fit in a line below the label.
const LANGUAGE: f32 = 176.0;
const TRACK: f32 = 300.0;
const KNOB: f32 = 20.0;

/// The track of a slider: the part the pointer drags on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub(crate) struct Slider(Dial);

fn labelled(parent: &mut ChildSpawnerCommands, kit: &Kit, label: &str) {
    let node = Node { width: Val::Px(LABEL), flex_shrink: 0.0, ..default() };
    parent.spawn(node).with_children(|node| {
        node.spawn(words(label, kit.fonts.text(16.0), SHELL));
    });
}

/// A box to type or paste into, under its name. While nothing is typed it says what
/// it is for; a click starts the typing.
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
        name.spawn(words(label, kit.fonts.strong(14.0), SHELL));
    });
    let rest = if typing { LIFT } else { HULL };
    let node = Node {
        width: Val::Percent(100.0),
        min_height: Val::Px(40.0),
        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
        border_radius: rounded(9.0),
        ..line(2.0)
    };
    parent.spawn((Clickable::new(action, rest, LIFT), node, BackgroundColor(rest))).with_children(
        |inside| {
            let ink = if typing { SHELL } else { MIST };
            inside.spawn(words(value, kit.fonts.text(14.0), ink));
            if typing {
                let caret = Node { width: Val::Px(2.0), height: Val::Px(18.0), ..default() };
                inside.spawn((caret, BackgroundColor(EVOLY)));
            }
        },
    );
}

/// Names and what they stand at, to read: two beside each other in a line.
pub(crate) fn facts(parent: &mut ChildSpawnerCommands, kit: &Kit, pairs: &[(String, String)]) {
    let block = Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(4.0),
        ..default()
    };
    parent.spawn(block).with_children(|block| {
        for (label, value) in pairs {
            let row = Node { width: Val::Percent(50.0), min_height: Val::Px(26.0), ..line(12.0) };
            block.spawn(row).with_children(|row| {
                let name = Node { width: Val::Px(FACT_LABEL), flex_shrink: 0.0, ..default() };
                row.spawn(name).with_children(|name| {
                    name.spawn(words(label, kit.fonts.text(16.0), MIST));
                });
                row.spawn(words(value, kit.fonts.strong(16.0), SHELL));
            });
        }
    });
}

/// A flag and the language's own name for itself. The names are always written in
/// the font that has every alphabet, whatever language the rest is shown in.
fn language(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (locale, system): (Locale, Option<&str>),
    action: UiAction,
    (chosen, width): (bool, Val),
) {
    let (rest, hover, ink) = if chosen { (EVOLY, EVOLY_BRIGHT, INK) } else { (HULL, LIFT, SHELL) };
    let node = Node {
        width,
        height: Val::Px(40.0),
        padding: UiRect::horizontal(Val::Px(12.0)),
        border_radius: rounded(9.0),
        ..line(10.0)
    };
    parent.spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest))).with_children(
        |inside| {
            let flag = Node { width: Val::Px(30.0), height: Val::Px(20.0), ..default() };
            let picture = format!("flags/{}.png", locale.code());
            inside.spawn((flag, ImageNode::new(kit.server.load(picture))));
            let name = system.map_or_else(
                || locale.name().to_owned(),
                |system| format!("{} {system}", locale.name()),
            );
            inside.spawn((words(&name, kit.fonts.names(15.0), ink), KeepFont));
        },
    );
}

/// The language in use as a button; a click opens every language below it.
pub(crate) fn languages(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    label: &str,
    (chosen, open): (Locale, bool),
    (follow, system): &(String, Option<String>),
) {
    let system = system.as_deref();
    let row = Node { width: Val::Px(ROW), min_height: Val::Px(48.0), ..line(12.0) };
    parent.spawn(row).with_children(|row| {
        labelled(row, kit, label);
        // Behind the name of a language nobody chose: that it is the system's.
        let width = if system.is_some() { Val::Auto } else { Val::Px(LANGUAGE) };
        language(row, kit, (chosen, system), UiAction::Languages, (false, width));
    });
    if !open {
        return;
    }
    let list = Node {
        width: Val::Percent(100.0),
        padding: UiRect::left(Val::Px(LABEL + 12.0)),
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(6.0),
        row_gap: Val::Px(6.0),
        ..default()
    };
    parent.spawn(list).with_children(|list| {
        let tone = if system.is_some() { Tone::Active } else { Tone::Panel };
        button(list, kit, follow, UiAction::LocaleOfSystem, Shape::new(40.0, 15.0, tone));
        for locale in Locale::ALL {
            let marked = (locale == chosen && system.is_none(), Val::Px(LANGUAGE));
            language(list, kit, (locale, None), UiAction::Locale(locale), marked);
        }
    });
}

/// A line with a label and its options side by side; the chosen one is amber.
pub(crate) fn choice(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    label: &str,
    options: &[(String, UiAction)],
    chosen: Option<usize>,
) {
    let row = Node { width: Val::Px(ROW), min_height: Val::Px(48.0), ..line(12.0) };
    parent.spawn(row).with_children(|row| {
        labelled(row, kit, label);
        let well =
            Node { padding: UiRect::all(Val::Px(3.0)), border_radius: rounded(11.0), ..line(3.0) };
        row.spawn((well, BackgroundColor(HULL))).with_children(|well| {
            for (index, (name, action)) in options.iter().enumerate() {
                let (rest, hover, ink) = if chosen == Some(index) {
                    (EVOLY, EVOLY_BRIGHT, INK)
                } else {
                    (HULL, LIFT, SHELL)
                };
                let node = Node {
                    height: Val::Px(36.0),
                    padding: UiRect::horizontal(Val::Px(14.0)),
                    justify_content: JustifyContent::Center,
                    border_radius: rounded(9.0),
                    ..line(0.0)
                };
                well.spawn((Clickable::new(*action, rest, hover), node, BackgroundColor(rest)))
                    .with_children(|inside| {
                        inside.spawn(words(name, kit.fonts.display(15.0), ink));
                    });
            }
        });
    });
}

/// A line with a label, a track with its knob, the value, and the button that
/// silences it when it is a sound.
pub(crate) fn slider(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, value): (&str, &str),
    (dial, share): (Dial, f32),
    muted: Option<bool>,
) {
    let row = Node { width: Val::Px(ROW), min_height: Val::Px(44.0), ..line(12.0) };
    parent.spawn(row).with_children(|row| {
        labelled(row, kit, label);
        let percent = share.clamp(0.0, 1.0) * 100.0;
        let color = if muted == Some(true) { MIST } else { EVOLY };
        let track =
            Node { width: Val::Px(TRACK), height: Val::Px(28.0), flex_shrink: 0.0, ..line(0.0) };
        row.spawn((Slider(dial), track)).with_children(|track| {
            let rail = Node {
                width: Val::Percent(100.0),
                height: Val::Px(6.0),
                border_radius: rounded(3.0),
                ..default()
            };
            track.spawn((rail, BackgroundColor(HULL))).with_children(|rail| {
                let done = Node {
                    width: Val::Percent(percent),
                    height: Val::Percent(100.0),
                    border_radius: rounded(3.0),
                    ..default()
                };
                rail.spawn((done, BackgroundColor(color)));
            });
            let knob = Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(percent),
                top: Val::Px(4.0),
                margin: UiRect::left(Val::Px(-KNOB / 2.0)),
                width: Val::Px(KNOB),
                height: Val::Px(KNOB),
                border_radius: rounded(KNOB / 2.0),
                ..default()
            };
            track.spawn((knob, BackgroundColor(color)));
        });
        let shown =
            Node { width: Val::Px(64.0), justify_content: JustifyContent::FlexEnd, ..line(0.0) };
        row.spawn(shown).with_children(|shown| {
            shown.spawn(words(value, kit.fonts.strong(16.0), SHELL));
        });
        if let Some(muted) = muted {
            let picture = if muted { Icon::Muted } else { Icon::Sound };
            icon_button(row, kit, picture, UiAction::Mute(dial), (36.0, Tone::Raised));
        }
    });
}

/// Where along a track the pointer is, from 0 to 1: `local` is its distance from the
/// middle of a track `width` wide. A track without a size has no places.
pub(crate) fn along(local: f32, width: f32) -> Option<f32> {
    (width > 0.0).then(|| (local / width + 0.5).clamp(0.0, 1.0))
}

/// Drags a slider: a press on a track takes hold of it, and until the button is let go
/// the knob follows the pointer, also beyond the ends of the track.
pub(crate) fn drag(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    tracks: Query<(&Slider, &ComputedNode, &UiGlobalTransform, Option<&CalculatedClip>)>,
    mut shell: ResMut<Shell>,
    mut pending: ResMut<Pending>,
    mut held: Local<Option<Dial>>,
) {
    if !mouse.pressed(MouseButton::Left) {
        *held = None;
        return;
    }
    let Some(cursor) = windows.single().ok().and_then(Window::physical_cursor_position) else {
        return;
    };
    if mouse.just_pressed(MouseButton::Left) {
        *held = tracks
            .iter()
            .find(|(_, node, transform, clip)| hit::under(node, transform, *clip, cursor))
            .map(|(slider, ..)| slider.0);
    }
    let Some(dial) = *held else { return };
    let place =
        tracks.iter().find(|(slider, ..)| slider.0 == dial).and_then(|(_, node, transform, _)| {
            let local = transform.try_inverse()?.transform_point2(cursor);
            along(local.x, node.size().x)
        });
    if let Some(share) = place {
        let effects = shell.apply(UiAction::Dial(dial, dial.at(share)));
        pending.0.extend(effects);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_is_placed_along_the_track_and_held_at_its_ends() {
        let at = |local: f32| along(local, 300.0).unwrap_or(f32::NAN);
        assert!((at(0.0) - 0.5).abs() < 1e-6, "the middle of the track");
        assert!(at(-150.0).abs() < 1e-6, "its west end");
        assert!((at(75.0) - 0.75).abs() < 1e-6, "three quarters along");
        assert!(at(-900.0).abs() < 1e-6, "far to the west: still the west end");
        assert!((at(900.0) - 1.0).abs() < 1e-6, "far to the east: the east end");
        assert_eq!(along(10.0, 0.0), None, "a track that is not laid out yet has no places");
    }
}
