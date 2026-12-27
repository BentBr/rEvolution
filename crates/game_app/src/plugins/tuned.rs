//! The parts of the page of an experiment's settings: what is fixed, the values with
//! their buttons, and what was done to the experiment.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::menu::Clickable;
use super::paused::sign_icon;
use super::stepper::{Well, tick, well};
use super::theme::{EVOLY, HULL, Icon, MIST, SHELL};
use super::tooltip::Hint;
use super::widgets::{Kit, Tone, column, icon, line, look, rounded, words};
use crate::shell::{Fact, Row};

/// The buttons and the value of a setting on this page.
const WELL: Well = Well { button: 40.0, value: 104.0, changed: false, wrong: false };

/// What an experiment is and cannot stop being, in a frame.
pub(super) fn fixed(parent: &mut ChildSpawnerCommands, kit: &Kit, heading: &str, facts: &[Fact]) {
    let frame = Node {
        padding: UiRect { bottom: Val::Px(14.0), ..UiRect::axes(Val::Px(16.0), Val::Px(12.0)) },
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(14.0),
        ..column(0.0)
    };
    parent.spawn((frame, BorderColor::all(HULL))).with_children(|frame| {
        let head = Node { margin: UiRect::bottom(Val::Px(6.0)), ..line(9.0) };
        frame.spawn(head).with_children(|head| {
            head.spawn(icon(kit, Icon::Locked, 20.0, MIST));
            head.spawn(words(heading, kit.fonts.medium(17.0), SHELL));
        });
        for (name, value, copy) in facts {
            let row = Node { min_height: Val::Px(36.0), ..line(6.0) };
            frame.spawn(row).with_children(|row| {
                let label = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() };
                row.spawn(label).with_children(|label| {
                    label.spawn(words(name, kit.fonts.text(16.0), MIST));
                });
                row.spawn(words(value, kit.fonts.strong(16.0), SHELL));
                if let Some((called, action)) = copy
                    && let Some(picture) = look(*action).0
                {
                    let (rest, hover, ink) = Tone::Raised.colors();
                    let node = Node {
                        width: Val::Px(36.0),
                        height: Val::Px(36.0),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::Center,
                        border_radius: rounded(9.0),
                        ..line(0.0)
                    };
                    let press = Clickable::new(*action, rest, hover);
                    row.spawn((press, node, BackgroundColor(rest), Hint(called.clone())))
                        .with_children(|inside| {
                            inside.spawn(icon(kit, picture, 22.0, ink));
                        });
                }
            });
        }
    });
}

/// The name of a setting and, while it is changed, what it was.
fn named(parent: &mut ChildSpawnerCommands, kit: &Kit, label: &str, was: Option<&String>) {
    let name = Node {
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(8.0),
        ..line(0.0)
    };
    parent.spawn(name).with_children(|name| {
        name.spawn(words(label, kit.fonts.text(17.0), SHELL));
        if let Some(was) = was {
            name.spawn(words(was, kit.fonts.strong(16.0), EVOLY));
        }
    });
}

/// The buttons and the value of a setting, ringed while it is changed.
fn value(parent: &mut ChildSpawnerCommands, kit: &Kit, row: &Row) {
    if let Row::Stepper { value, down, up, edit, typing, was, refused, .. } = row {
        let size = Well { changed: was.is_some(), wrong: *refused, ..WELL };
        well(parent, kit, value, (*down, *up), (*edit, *typing), size);
    }
}

/// One column of settings: headings, and a line for each value. A box that is ticked
/// has its value in its own line.
pub(super) fn settings(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[&Row]) {
    let mut left = rows.iter().copied().peekable();
    while let Some(row) = left.next() {
        match row {
            Row::Group(heading) => {
                let node = Node { min_height: Val::Px(30.0), ..line(0.0) };
                parent.spawn(node).with_children(|node| {
                    node.spawn(words(heading, kit.fonts.display(19.0), SHELL));
                });
            }
            Row::Stepper { label, hint, was, .. } => {
                let node = Node { min_height: Val::Px(46.0), ..line(10.0) };
                parent.spawn((node, Hint(hint.clone()))).with_children(|node| {
                    named(node, kit, label, was.as_ref());
                    value(node, kit, row);
                });
            }
            Row::Check { label, on, action, hint, was } => {
                let its_value = left.next_if(|next| matches!(next, Row::Stepper { .. }));
                let of_value = match its_value {
                    Some(Row::Stepper { was: before, .. }) => before.as_ref(),
                    _ => None,
                };
                let changed = was.as_ref().or(of_value);
                let node = Node { min_height: Val::Px(46.0), ..line(10.0) };
                parent.spawn((node, Hint(hint.clone()))).with_children(|node| {
                    tick(node, kit, *on, *action);
                    named(node, kit, label, changed);
                    if let Some(stepper) = its_value {
                        value(node, kit, stepper);
                    }
                });
            }
            Row::Facts(pairs) => {
                for (name, stands_at) in pairs {
                    let node = Node { min_height: Val::Px(40.0), ..line(10.0) };
                    parent.spawn(node).with_children(|node| {
                        named(node, kit, name, None);
                        node.spawn(words(stands_at, kit.fonts.strong(17.0), SHELL));
                    });
                }
            }
            _ => {}
        }
    }
}

/// What was done to the experiment, one line per thing - or that nothing was.
pub(super) fn history(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[&Row]) {
    for row in rows {
        match row {
            Row::Change { generation, sign, text } => {
                let node = Node { min_height: Val::Px(60.0), flex_shrink: 0.0, ..line(14.0) };
                parent.spawn(node).with_children(|node| {
                    let when = Node { width: Val::Px(150.0), flex_shrink: 0.0, ..default() };
                    node.spawn(when).with_children(|when| {
                        when.spawn(words(generation, kit.fonts.display(18.0), SHELL));
                    });
                    node.spawn(icon(kit, sign_icon(*sign), 28.0, MIST));
                    node.spawn(words(text, kit.fonts.text(18.0), SHELL));
                });
            }
            Row::Text(text) => {
                parent.spawn(words(text, kit.fonts.text(18.0), MIST));
            }
            _ => {}
        }
    }
}
