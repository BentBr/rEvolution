//! The switch at the foot of the sidebar that preserves a generation.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::press::{Control, Press};
use super::theme::{ABYSS, EVOLY, EVOLY_BRIGHT, INK, Icon, KELP, LIFT, SHELL};
use super::tooltip::Hint;
use super::widgets::{Kit, icon, rounded, words};
use crate::keep::Keep;

/// The foot of the sidebar: the switch that preserves, and the way on from a mastered
/// habitat.
pub(crate) fn foot(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    keep: Option<&Keep>,
    next: Option<&String>,
) {
    if let Some(keep) = keep {
        keep_switch(parent, kit, keep);
    }
    if let Some(next) = next {
        next_habitat(parent, kit, next);
    }
}

/// The switch at the foot of the sidebar: preserve the generation seen last, or give
/// it back to nature. It is as wide as the sidebar, so that the words fit in every
/// language, and says what it does when the pointer rests on it.
fn keep_switch(parent: &mut ChildSpawnerCommands, kit: &Kit, keep: &Keep) {
    let node = Node {
        min_height: Val::Px(44.0),
        padding: UiRect::horizontal(Val::Px(14.0)),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(10.0),
        align_items: AlignItems::Center,
        column_gap: Val::Px(10.0),
        flex_shrink: 0.0,
        ..default()
    };
    let press = Press { control: Control::Preserve { on: keep.on }, rest: ABYSS, hover: LIFT };
    let picture = if keep.on { Icon::Preserve } else { Icon::Nature };
    // A preserved generation shows: a line that says so (the edge is lit by the press system).
    if let Some(state) = &keep.state {
        parent.spawn(words(state, kit.fonts.text(13.0), EVOLY));
    }
    let colours = (BackgroundColor(ABYSS), BorderColor::all(ABYSS));
    parent.spawn((press, node, colours, Hint(keep.hint.clone()))).with_children(|inside| {
        inside.spawn(icon(kit, picture, 20.0, if keep.on { EVOLY } else { KELP }));
        inside.spawn(words(&keep.label, kit.fonts.display(14.0), SHELL));
    });
}

/// The button below the switch once the habitat is mastered: on to the next one.
fn next_habitat(parent: &mut ChildSpawnerCommands, kit: &Kit, label: &str) {
    let node = Node {
        min_height: Val::Px(44.0),
        padding: UiRect::horizontal(Val::Px(14.0)),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(10.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: Val::Px(10.0),
        flex_shrink: 0.0,
        ..default()
    };
    let press = Press { control: Control::NextHabitat, rest: EVOLY, hover: EVOLY_BRIGHT };
    let colours = (BackgroundColor(EVOLY), BorderColor::all(EVOLY));
    parent.spawn((press, node, colours)).with_children(|inside| {
        inside.spawn(words(label, kit.fonts.display(15.0), INK));
        inside.spawn(icon(kit, Icon::Next, 20.0, INK));
    });
}
