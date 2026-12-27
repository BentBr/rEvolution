//! The panels of the habitat creator: files along the top, tools on the west side, the
//! hint of the tool in the hand and the verdict along the bottom. The habitat has the rest.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::menu::{Clickable, MenuRoot};
use super::rail::rail;
use super::theme::{ABYSS, EMBER, EVOLY, INK, Icon, KELP, KELP_DEEP, KELP_PALE, LINE, MIST, SHELL};
use super::tooltip::Hint;
use super::widgets::{
    Kit, Shape, Tone, button, column, icon, icon_button, idle, line, look, rounded, words,
};
use crate::shell::{Panel, Row, Screen, UiAction};

/// What the panels take of a window drawn at the designed size: the top bar with its
/// line, the tool rail, the bottom bar.
pub(crate) const TOP: f32 = 66.0;
pub(crate) const RAIL: f32 = 120.0;
pub(crate) const BOTTOM: f32 = 60.0;

/// From this many characters on a verdict no longer fits two lines at its usual size.
const LONG_VERDICT: usize = 56;

const SAVE: UiAction = UiAction::Open(Screen::HabitatNameDialog);

/// What is open, whether it is saved, and what can be done with the file.
fn top_bar(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let bar = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(0.0),
        left: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Px(TOP),
        padding: UiRect { left: Val::Px(10.0), right: Val::Px(16.0), ..default() },
        border: UiRect::bottom(Val::Px(2.0)),
        ..line(10.0)
    };
    commands.spawn((MenuRoot, bar, BackgroundColor(ABYSS), BorderColor::all(LINE))).with_children(
        |bar| {
            icon_button(bar, kit, Icon::Back, UiAction::Cancel, (44.0, Tone::Raised));
            for row in &panel.rows {
                match row {
                    Row::Named { label, name } => {
                        let node = Node { margin: UiRect::left(Val::Px(6.0)), ..column(0.0) };
                        bar.spawn(node).with_children(|node| {
                            node.spawn(words(label, kit.fonts.text(15.0), MIST));
                            node.spawn(words(name, kit.fonts.display(22.0), SHELL));
                        });
                    }
                    Row::State { saved, text } => {
                        let (picture, colour) =
                            if *saved { (Icon::Check, KELP) } else { (Icon::Unsaved, EVOLY) };
                        let node = Node { margin: UiRect::left(Val::Px(8.0)), ..line(7.0) };
                        bar.spawn(node).with_children(|node| {
                            node.spawn(icon(kit, picture, 20.0, colour));
                            node.spawn(words(text, kit.fonts.medium(16.0), colour));
                        });
                    }
                    _ => {}
                }
            }
            bar.spawn(Node { flex_grow: 1.0, ..default() });
            for row in &panel.rows {
                match row {
                    Row::Button(_, UiAction::Cancel | UiAction::ClearDraft) => {}
                    Row::Button(caption, action) if *action == SAVE => {
                        // Save stands apart: it is what the screen is for.
                        bar.spawn(Node { width: Val::Px(4.0), ..default() });
                        button(bar, kit, caption, *action, Shape::new(46.0, 18.0, Tone::Primary));
                    }
                    Row::Button(caption, action) => {
                        button(bar, kit, caption, *action, Shape::new(44.0, 17.0, Tone::Raised));
                    }
                    Row::Pictured(name, action) => pictured(bar, kit, name, *action),
                    Row::Idle(caption, action) => {
                        bar.spawn(Node { width: Val::Px(4.0), ..default() });
                        idle(bar, kit, caption, *action, Shape::new(46.0, 18.0, Tone::Panel));
                    }
                    _ => {}
                }
            }
        },
    );
}

/// A button of the top bar that shows a picture only; its name is its tooltip.
fn pictured(parent: &mut ChildSpawnerCommands, kit: &Kit, name: &str, action: UiAction) {
    let (rest, hover, ink) = Tone::Raised.colors();
    let Some(picture) = look(action).0 else { return };
    let node = Node {
        width: Val::Px(44.0),
        height: Val::Px(44.0),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        border_radius: rounded(10.0),
        ..line(0.0)
    };
    parent
        .spawn((
            Clickable::new(action, rest, hover),
            node,
            BackgroundColor(rest),
            Hint(name.to_owned()),
        ))
        .with_children(|inside| {
            inside.spawn(icon(kit, picture, 24.0, ink));
        });
}

/// A text that takes the room its line has left and breaks where that ends.
fn flowing(content: &str, font: TextFont, colour: Color) -> impl Bundle + use<> {
    let node = Node { flex_grow: 1.0, flex_shrink: 1.0, flex_basis: Val::Px(0.0), ..default() };
    (words(content, font, colour), node)
}

/// West: what the tool in the hand does. East: whether the drawing can be used.
fn bottom_bar(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let bar = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(RAIL),
        right: Val::Px(0.0),
        bottom: Val::Px(0.0),
        height: Val::Px(BOTTOM),
        border: UiRect::top(Val::Px(2.0)),
        align_items: AlignItems::Stretch,
        ..default()
    };
    // Until a save or a failure has its own place, it is said where the hint stands.
    let said = panel.rows.iter().find(|row| matches!(row, Row::Text(_) | Row::Warning(_)));
    commands.spawn((MenuRoot, bar, BackgroundColor(ABYSS), BorderColor::all(LINE))).with_children(
        |bar| {
            let west = Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                padding: UiRect { left: Val::Px(14.0), right: Val::Px(18.0), ..default() },
                ..line(12.0)
            };
            bar.spawn(west).with_children(|west| match said {
                Some(Row::Warning(text)) => {
                    west.spawn(icon(kit, Icon::Warning, 24.0, EMBER));
                    west.spawn(flowing(text, kit.fonts.text(17.0), SHELL));
                }
                Some(Row::Text(text)) => {
                    west.spawn(flowing(text, kit.fonts.text(17.0), SHELL));
                }
                _ => {
                    for row in &panel.rows {
                        let Row::Hint { action, name, text } = row else { continue };
                        let tile = Node {
                            width: Val::Px(40.0),
                            height: Val::Px(40.0),
                            flex_shrink: 0.0,
                            justify_content: JustifyContent::Center,
                            border_radius: rounded(10.0),
                            ..line(0.0)
                        };
                        west.spawn((tile, BackgroundColor(SHELL))).with_children(|tile| {
                            if let (Some(picture), _) = look(*action) {
                                tile.spawn(icon(kit, picture, 24.0, INK));
                            }
                        });
                        west.spawn(words(name, kit.fonts.display(18.0), SHELL));
                        west.spawn(flowing(text, kit.fonts.text(17.0), SHELL));
                    }
                }
            });
            for row in &panel.rows {
                let Row::Verdict { usable, text } = row else { continue };
                let (ground, ink, picture) = if *usable {
                    (KELP_DEEP, KELP_PALE, Icon::Check)
                } else {
                    (EMBER, INK, Icon::Warning)
                };
                let east = Node {
                    width: Val::Px(350.0),
                    flex_shrink: 0.0,
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    ..line(11.0)
                };
                bar.spawn((east, BackgroundColor(ground))).with_children(|east| {
                    east.spawn(icon(kit, picture, 22.0, ink));
                    // A long flaw is set smaller, so that it stays within two lines.
                    let size = if text.chars().count() > LONG_VERDICT { 15.0 } else { 17.0 };
                    east.spawn(flowing(text, kit.fonts.medium(size), ink));
                });
            }
        },
    );
}

pub(crate) fn workbench(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    top_bar(commands, kit, panel);
    rail(commands, kit, panel);
    bottom_bar(commands, kit, panel);
}
