//! The page of a running experiment's settings: a bar on top, the habitat and what
//! is fixed on the west side, every value - or what was done so far - on the east
//! side, and a bar at the foot that says what a change does.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::cards::habitat_picture;
use super::menu::{Clickable, MenuRoot};
use super::paused::link;
use super::screens::full_screen;
use super::scroll::PageBody;
use super::theme::{ABYSS, EMBER, HULL, INK, Icon, LIFT, LINE, MIST, SHELL};
use super::tuned::{fixed, history, settings};
use super::widgets::{Kit, Shape, Tone, button, column, icon_button, idle, line, rounded, words};
use crate::shell::{Notice, Panel, Row, Screen, Shell, UiAction};

const BAR: f32 = 64.0;
const ASIDE: f32 = 312.0;
/// How high the picture of the habitat is: its middle, as much as fits.
const VIEW: f32 = 150.0;
/// How long the bar at the foot says that something was copied, in seconds.
const SAID_FOR: f32 = 3.0;

/// Whether `row` belongs to what stands on the west side.
const fn aside(row: &Row) -> bool {
    matches!(row, Row::View(_) | Row::Link { .. } | Row::Fixed(..))
}

/// Whether `row` belongs to the values or the list on the east side.
const fn body(row: &Row) -> bool {
    matches!(
        row,
        Row::Group(_)
            | Row::Stepper { .. }
            | Row::Check { .. }
            | Row::Facts(_)
            | Row::Turn
            | Row::Change { .. }
            | Row::Text(_)
    )
}

/// The rows of the east side, column by column: a turn begins the next one. A column
/// without rows is not there.
pub(crate) fn columns(rows: &[Row]) -> Vec<Vec<&Row>> {
    let shown: Vec<&Row> = rows.iter().filter(|row| body(row)).collect();
    shown
        .split(|row| matches!(row, Row::Turn))
        .filter(|column| !column.is_empty())
        .map(<[&Row]>::to_vec)
        .collect()
}

/// One of the two things the page shows; the chosen one is lit.
fn tab(parent: &mut ChildSpawnerCommands, kit: &Kit, caption: &str, action: UiAction, on: bool) {
    let (rest, hover, ink) = if on { (SHELL, SHELL, INK) } else { (Color::NONE, LIFT, SHELL) };
    let node = Node {
        height: Val::Px(40.0),
        padding: UiRect::horizontal(Val::Px(18.0)),
        border_radius: rounded(10.0),
        ..line(0.0)
    };
    parent.spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest))).with_children(
        |inside| {
            inside.spawn(words(caption, kit.fonts.medium(17.0), ink));
        },
    );
}

fn top_bar(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[Row]) {
    let bar = Node {
        height: Val::Px(BAR),
        flex_shrink: 0.0,
        padding: UiRect { left: Val::Px(10.0), right: Val::Px(20.0), ..default() },
        border: UiRect::bottom(Val::Px(2.0)),
        ..line(16.0)
    };
    parent.spawn((bar, BackgroundColor(ABYSS), BorderColor::all(LINE))).with_children(|bar| {
        icon_button(bar, kit, Icon::Back, UiAction::Cancel, (44.0, Tone::Raised));
        for row in rows {
            match row {
                Row::Title(title) => {
                    bar.spawn(words(title, kit.fonts.display(24.0), SHELL));
                    bar.spawn(Node { flex_grow: 1.0, ..default() });
                }
                Row::Choice { options, chosen, .. } => {
                    let switch = Node {
                        padding: UiRect::all(Val::Px(4.0)),
                        border_radius: rounded(14.0),
                        ..line(4.0)
                    };
                    bar.spawn((switch, BackgroundColor(HULL))).with_children(|switch| {
                        for (index, (caption, action)) in options.iter().enumerate() {
                            tab(switch, kit, caption, *action, *chosen == Some(index));
                        }
                    });
                }
                Row::Button(caption, action @ UiAction::Copy(_)) => {
                    button(bar, kit, caption, *action, Shape::new(44.0, 17.0, Tone::Raised));
                }
                _ => {}
            }
        }
    });
}

fn west(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[Row]) {
    let side = Node { width: Val::Px(ASIDE), flex_shrink: 0.0, ..column(10.0) };
    parent.spawn(side).with_children(|side| {
        for row in rows.iter().filter(|row| aside(row)) {
            match row {
                Row::View(habitat) => {
                    // The middle of the habitat, as much of it as the room shows.
                    let room = Node {
                        height: Val::Px(VIEW),
                        flex_shrink: 0.0,
                        overflow: Overflow::clip(),
                        align_items: AlignItems::Center,
                        border_radius: rounded(14.0),
                        ..default()
                    };
                    side.spawn(room).with_children(|room| {
                        habitat_picture(room, kit, habitat, ASIDE);
                    });
                }
                Row::Link { .. } => link(side, kit, row, false),
                Row::Fixed(heading, facts) => fixed(side, kit, heading, facts),
                _ => {}
            }
        }
    });
}

fn east(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[Row]) {
    let side = Node {
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        min_height: Val::Px(0.0),
        align_items: AlignItems::Stretch,
        column_gap: Val::Px(16.0),
        ..default()
    };
    let listed = rows.iter().any(|row| matches!(row, Row::Change { .. } | Row::Text(_)));
    parent.spawn(side).with_children(|side| {
        for shown_rows in columns(rows) {
            let surface = Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                padding: UiRect {
                    left: Val::Px(20.0),
                    right: Val::Px(14.0),
                    top: Val::Px(14.0),
                    bottom: Val::Px(8.0),
                },
                border_radius: rounded(16.0),
                overflow: if listed { Overflow::scroll_y() } else { Overflow::visible() },
                ..column(0.0)
            };
            let mut shown = side.spawn((surface, BackgroundColor(HULL)));
            // The list scrolls; the bars stay.
            if listed {
                shown.insert(PageBody);
            }
            shown.with_children(|panel| {
                if listed {
                    history(panel, kit, &shown_rows);
                } else {
                    settings(panel, kit, &shown_rows);
                }
            });
        }
    });
}

fn bottom_bar(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[Row]) {
    // What did not work is said in the colour of a warning.
    let Some((said, tint)) = rows.iter().find_map(|row| match row {
        Row::Status(said) => Some((said, MIST)),
        Row::Warning(said) => Some((said, EMBER)),
        _ => None,
    }) else {
        return;
    };
    let bar = Node {
        height: Val::Px(BAR),
        flex_shrink: 0.0,
        padding: UiRect::horizontal(Val::Px(20.0)),
        border: UiRect::top(Val::Px(2.0)),
        ..line(12.0)
    };
    parent.spawn((bar, BackgroundColor(ABYSS), BorderColor::all(LINE))).with_children(|bar| {
        let status = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() };
        bar.spawn(status).with_children(|status| {
            status.spawn(words(said, kit.fonts.text(17.0), tint));
        });
        for row in rows {
            match row {
                Row::Button(caption, action @ UiAction::Unstage) => {
                    button(bar, kit, caption, *action, Shape::new(44.0, 17.0, Tone::Outline));
                }
                Row::Button(caption, action @ UiAction::Retune) => {
                    button(bar, kit, caption, *action, Shape::new(46.0, 18.0, Tone::Primary));
                }
                Row::Idle(caption, action) => {
                    idle(bar, kit, caption, *action, Shape::new(46.0, 18.0, Tone::Panel));
                }
                _ => {}
            }
        }
    });
}

pub(crate) fn tuning(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let page = Node { flex_direction: FlexDirection::Column, ..full_screen() };
    commands.spawn((MenuRoot, page, BackgroundColor(ABYSS))).with_children(|page| {
        top_bar(page, kit, &panel.rows);
        let middle = Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_height: Val::Px(0.0),
            padding: UiRect::axes(Val::Px(20.0), Val::Px(18.0)),
            align_items: AlignItems::Stretch,
            column_gap: Val::Px(20.0),
            ..default()
        };
        page.spawn(middle).with_children(|middle| {
            west(middle, kit, &panel.rows);
            east(middle, kit, &panel.rows);
        });
        bottom_bar(page, kit, &panel.rows);
    });
}

/// How long the page has said that something was copied, after `passed` more
/// seconds - and whether it has said so long enough.
pub(crate) fn said(waited: f32, passed: f32) -> (f32, bool) {
    let now = waited + passed;
    (now, now >= SAID_FOR)
}

/// "Copied" stands in the bar at the foot for a moment, then what the bar is for again.
pub(crate) fn forget(time: Res<Time>, mut shell: ResMut<Shell>, mut waited: Local<f32>) {
    let copied = shell.screen == Screen::ExperimentSettings && shell.notice == Some(Notice::Copied);
    if !copied {
        *waited = 0.0;
        return;
    }
    let (now, over) = said(*waited, time.delta_secs());
    *waited = now;
    if over {
        shell.notice = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::Sign;

    fn group(name: &str) -> Row {
        Row::Group(name.to_owned())
    }

    #[test]
    fn the_values_stand_in_two_columns_and_an_empty_one_is_not_there() {
        let rows = vec![
            Row::Title("Settings of this experiment".to_owned()),
            group("Population"),
            group("Mutation"),
            Row::Turn,
            group("Genome"),
            Row::Status("from generation 3".to_owned()),
        ];
        let shown = columns(&rows);
        assert_eq!(shown.len(), 2, "two columns");
        assert_eq!(shown.first().map(Vec::len), Some(2), "what stands before the turn");
        assert_eq!(shown.get(1).map(Vec::len), Some(1), "and what stands after it");
        let early = vec![group("Population"), Row::Turn];
        assert_eq!(columns(&early).len(), 1, "nothing after the turn: one column");
        assert!(columns(&[Row::Turn]).is_empty(), "and nothing at all: none");
    }

    #[test]
    fn the_history_is_one_column_and_everything_has_its_side() {
        let change = Row::Change {
            generation: "Generation 4".to_owned(),
            sign: Sign::Preserved,
            text: "Generation preserved".to_owned(),
        };
        assert!(body(&change) && !aside(&change), "a change stands on the east side");
        assert_eq!(columns(&[change.clone(), change]).len(), 1, "in one list");
        let fixed = Row::Fixed("Fixed".to_owned(), Vec::new());
        assert!(aside(&fixed) && !body(&fixed), "what is fixed on the west side");
        let bar = Row::Status("said".to_owned());
        assert!(!aside(&bar) && !body(&bar), "and the bar at the foot on neither");
    }

    #[test]
    fn copied_is_said_for_three_seconds() {
        let (waited, over) = said(0.0, 1.0);
        assert!(!over && (waited - 1.0).abs() < f32::EPSILON, "not yet after one");
        assert!(!said(waited, 1.5).1, "nor after two and a half");
        assert!(said(waited, 2.0).1, "after three it has been said");
    }
}
