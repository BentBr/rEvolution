//! The rail on the west side of the habitat creator: the tools to draw and to change
//! with, undo and redo, and reset.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::menu::{Clickable, MenuRoot};
use super::theme::{EDGE, HULL, MIST, WATER};
use super::tooltip::Hint;
use super::widgets::{Kit, Tone, column, icon, line, look, rounded, words};
use super::workbench::{RAIL, TOP};
use crate::shell::{Panel, Row, UiAction};

/// One tool of the rail: its picture above its name. The one in the hand is light.
fn tool(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    caption: &str,
    action: UiAction,
    chosen: bool,
) {
    let tone = if chosen { Tone::Active } else { Tone::Raised };
    let (rest, hover, ink) = tone.colors();
    let node = Node {
        width: Val::Percent(100.0),
        height: Val::Px(61.0),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: rounded(12.0),
        ..column(3.0)
    };
    parent.spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest))).with_children(
        |inside| {
            if let (Some(picture), _) = look(action) {
                inside.spawn(icon(kit, picture, 24.0, ink));
            }
            inside.spawn(words(caption, kit.fonts.medium(15.0), ink));
        },
    );
}

/// A button of the rail that shows a picture only; its name is its tooltip. One that
/// has nothing to do is dim and does not answer.
fn step(parent: &mut ChildSpawnerCommands, kit: &Kit, name: &str, action: UiAction, ready: bool) {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        height: Val::Px(44.0),
        justify_content: JustifyContent::Center,
        border_radius: rounded(12.0),
        ..line(0.0)
    };
    let Some(picture) = look(action).0 else { return };
    let hint = Hint(name.to_owned());
    if ready {
        let (rest, hover, ink) = Tone::Raised.colors();
        parent
            .spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest), hint))
            .with_children(|inside| {
                inside.spawn(icon(kit, picture, 24.0, ink));
            });
    } else {
        parent.spawn((node, BackgroundColor(WATER), hint)).with_children(|inside| {
            inside.spawn(icon(kit, picture, 24.0, MIST.with_alpha(0.55)));
        });
    }
}

/// The longest word the reset button shows beside its picture; a longer one stands alone.
const SHORT_WORD: usize = 8;

/// Reset belongs to drawing but is no tool: a frame without a surface.
fn reset(parent: &mut ChildSpawnerCommands, kit: &Kit, caption: &str, action: UiAction) {
    let (rest, hover, ink) = Tone::Outline.colors();
    let node = Node {
        width: Val::Percent(100.0),
        height: Val::Px(44.0),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(12.0),
        ..line(6.0)
    };
    let short = caption.chars().count() <= SHORT_WORD;
    parent
        .spawn((
            Clickable::new(action, rest, hover),
            node,
            BackgroundColor(rest),
            BorderColor::all(EDGE),
        ))
        .with_children(|inside| {
            if let (Some(picture), true) = (look(action).0, short) {
                inside.spawn(icon(kit, picture, 18.0, ink));
            }
            let size = if short { 16.0 } else { 15.0 };
            inside.spawn(words(caption, kit.fonts.medium(size), ink));
        });
}

/// The tools, drawing apart from changing, and below them what belongs to drawing.
pub(crate) fn rail(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let rail = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(TOP),
        bottom: Val::Px(0.0),
        width: Val::Px(RAIL),
        // Two pixels less on each side than drawn: the longest name of a tool, the
        // Ukrainian impediment, needs them.
        padding: UiRect {
            left: Val::Px(6.0),
            right: Val::Px(6.0),
            top: Val::Px(12.0),
            ..default()
        },
        ..column(5.0)
    };
    commands.spawn((MenuRoot, rail, BackgroundColor(HULL))).with_children(|rail| {
        let mut first = true;
        for row in &panel.rows {
            match row {
                Row::Group(heading) => {
                    let top = if std::mem::take(&mut first) { 0.0 } else { 8.0 };
                    let node = Node {
                        margin: UiRect { left: Val::Px(4.0), top: Val::Px(top), ..default() },
                        ..default()
                    };
                    rail.spawn(node).with_children(|node| {
                        node.spawn(words(heading, kit.fonts.medium(15.0), MIST));
                    });
                }
                Row::Tool { caption, action, chosen } => tool(rail, kit, caption, *action, *chosen),
                Row::Icons(steps) => {
                    rail.spawn(line(5.0)).with_children(|pair| {
                        for (name, action, ready) in steps {
                            step(pair, kit, name, *action, *ready);
                        }
                    });
                }
                Row::Button(caption, action @ UiAction::ClearDraft) => {
                    rail.spawn(Node { height: Val::Px(1.0), ..default() });
                    reset(rail, kit, caption, *action);
                }
                _ => {}
            }
        }
    });
}
