//! The two screens before an experiment: the main menu over its pool, and the setup
//! with the chosen habitat beside the settings.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::cards::habitat_picture;
use super::menu::MenuRoot;
use super::screens::{full_screen, plain};
use super::scroll::PageBody;
use super::theme::{ABYSS, EVOLY, HULL, Icon, KELP, MIST, RADIUS_PANEL, SHELL};
use super::widgets::{
    Kit, Shape, Tone, button, column, icon, icon_button, line, look, rounded, words,
};
use crate::shell::{Access, Card, Panel, Picture, Row};

const SETUP_WEST: f32 = 420.0;

/// The main menu: the name of the game and its entries on the west side; the pool
/// behind them stays visible.
pub(crate) fn main_menu(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let texts: Vec<&String> = panel
        .rows
        .iter()
        .filter_map(|row| if let Row::Text(text) = row { Some(text) } else { None })
        .collect();
    commands.spawn((MenuRoot, full_screen())).with_children(|root| {
        let west = Node {
            position_type: PositionType::Absolute,
            left: Val::Px(72.0),
            top: Val::Px(64.0),
            width: Val::Px(480.0),
            ..column(14.0)
        };
        root.spawn(west).with_children(|west| {
            let wordmark = Node { width: Val::Px(480.0), height: Val::Px(112.0), ..default() };
            west.spawn((wordmark, ImageNode::new(kit.server.load("logo/wordmark.png"))));
            if let Some(tagline) = texts.first() {
                west.spawn(words(tagline, kit.fonts.text(20.0), SHELL));
            }
            let entries = Node {
                width: Val::Px(340.0),
                margin: UiRect::top(Val::Px(34.0)),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: rounded(RADIUS_PANEL),
                ..column(4.0)
            };
            west.spawn((entries, BackgroundColor(ABYSS))).with_children(|entries| {
                for row in &panel.rows {
                    if let Row::Button(caption, action) = row {
                        let shape = if look(*action).1 {
                            Shape::new(60.0, 23.0, Tone::Primary)
                        } else {
                            Shape::new(48.0, 20.0, Tone::Flat)
                        };
                        button(entries, kit, caption, *action, shape);
                    }
                }
            });
            // Whatever the shell has to say (a notice) follows the entries.
            for notice in texts.iter().skip(2) {
                west.spawn(words(notice, kit.fonts.text(16.0), SHELL));
            }
        });
        if let Some(version) = texts.get(1) {
            let chip = Node {
                position_type: PositionType::Absolute,
                right: Val::Px(32.0),
                bottom: Val::Px(32.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                border_radius: rounded(8.0),
                ..default()
            };
            root.spawn((chip, BackgroundColor(ABYSS))).with_children(|chip| {
                chip.spawn(words(version, kit.fonts.text(15.0), MIST));
            });
        }
    });
}

/// The picture of the chosen habitat; a click shows them all.
fn chosen_habitat(parent: &mut ChildSpawnerCommands, kit: &Kit, shown: &Card) {
    let Picture::Habitat(habitat) = &shown.picture else { return };
    let frame = Node { border_radius: rounded(14.0), overflow: Overflow::clip(), ..default() };
    let mut entity = parent.spawn((frame, BackgroundColor(ABYSS)));
    if let Some(action) = shown.action {
        entity.insert(super::menu::Clickable::new(action, ABYSS, EVOLY));
    }
    entity.with_children(|inside| {
        habitat_picture(inside, kit, habitat, SETUP_WEST);
        let chip = Node {
            position_type: PositionType::Absolute,
            right: Val::Px(10.0),
            bottom: Val::Px(10.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
            border_radius: rounded(9.0),
            ..default()
        };
        inside.spawn((chip, BackgroundColor(ABYSS))).with_children(|chip| {
            chip.spawn(words(&shown.title, kit.fonts.display(15.0), SHELL));
        });
        // The medal of a mastered habitat, as on its card in the list of them all.
        if shown.standing.is_some_and(|(_, access)| access == Access::Mastered) {
            let medal = Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0),
                top: Val::Px(10.0),
                padding: UiRect::all(Val::Px(6.0)),
                border_radius: rounded(9.0),
                ..default()
            };
            inside.spawn((medal, BackgroundColor(ABYSS))).with_children(|medal| {
                medal.spawn(icon(kit, Icon::Mastered, 28.0, KELP));
            });
        }
    });
}

/// After how many of the groups the second column starts, so that both columns are
/// as equally long as groups of these many `lines` allow. A heading counts as a line.
fn balanced(lines: &[usize]) -> usize {
    let all: usize = lines.iter().map(|rows| rows.saturating_add(1)).sum();
    let mut first = 0_usize;
    let mut best = (usize::MAX, 0);
    for (index, rows) in lines.iter().enumerate() {
        first = first.saturating_add(rows.saturating_add(1));
        let apart = first.abs_diff(all.saturating_sub(first));
        // Of two equally good splits the later: a switch that adds a line then moves
        // nothing to the other column.
        if apart <= best.0 {
            best = (apart, index.saturating_add(1));
        }
    }
    best.1
}

/// A notice of the shell is the last line of the panel: it stands above the buttons.
fn notice(west: &mut ChildSpawnerCommands, kit: &Kit, panel: &Panel) {
    match panel.rows.last() {
        Some(Row::Text(notice)) => {
            west.spawn(words(notice, kit.fonts.text(16.0), SHELL));
        }
        Some(warning @ Row::Warning(_)) => plain(west, kit, warning, Tone::Panel),
        _ => {}
    }
}

/// The setup: the habitat and the two big buttons on the west side, every setting under
/// its heading in two columns on the east side.
pub(crate) fn setup(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let screen = Node {
        padding: UiRect::axes(Val::Px(40.0), Val::Px(32.0)),
        column_gap: Val::Px(40.0),
        // A player who has no settings yet has the habitat and the buttons, in the middle.
        justify_content: if panel.rows.iter().any(|row| matches!(row, Row::Group(_))) {
            JustifyContent::FlexStart
        } else {
            JustifyContent::Center
        },
        ..full_screen()
    };
    // The settings fall into groups; the first half of the groups is the first column.
    let grouped: Vec<&[Row]> = panel
        .rows
        .split_inclusive(|row| matches!(row, Row::Group(_)))
        .collect::<Vec<_>>()
        .into_iter()
        .skip(1)
        .collect();
    let headings: Vec<&Row> =
        panel.rows.iter().filter(|row| matches!(row, Row::Group(_))).collect();
    commands.spawn((MenuRoot, screen, BackgroundColor(ABYSS))).with_children(|screen| {
        let west = Node { width: Val::Px(SETUP_WEST), flex_shrink: 0.0, ..column(12.0) };
        screen.spawn(west).with_children(|west| {
            let ungrouped = panel.rows.iter().take_while(|row| !matches!(row, Row::Group(_)));
            for row in ungrouped {
                match row {
                    Row::Card(shown) => {
                        chosen_habitat(west, kit, shown);
                    }
                    // The notice is shown above the buttons, not here.
                    Row::Text(_) | Row::Warning(_)
                        if std::ptr::eq(row, panel.rows.last().unwrap_or(row)) => {}
                    Row::Stepper { value, down, up, hint, .. } => {
                        let name = Node { width: Val::Percent(100.0), ..line(10.0) };
                        west.spawn((name, super::tooltip::Hint(hint.clone()))).with_children(
                            |name| {
                                let grow = Node { flex_grow: 1.0, ..default() };
                                name.spawn(grow).with_children(|grow| {
                                    grow.spawn(words(value, kit.fonts.display(24.0), SHELL));
                                });
                                if let Some(before) = down {
                                    let look = (40.0, Tone::Raised);
                                    icon_button(name, kit, Icon::Back, *before, look);
                                }
                                icon_button(name, kit, Icon::Next, *up, (40.0, Tone::Raised));
                            },
                        );
                    }
                    // The buttons stand at the foot, also when no group comes before them.
                    Row::Button(..) => {}
                    _ => plain(west, kit, row, Tone::Panel),
                }
            }
            west.spawn(Node { flex_grow: 1.0, ..default() });
            notice(west, kit, panel);
            west.spawn(line(12.0)).with_children(|actions| {
                // Back first, the main action beside it.
                for row in panel.rows.iter().rev() {
                    if let Row::Button(caption, action) = row {
                        let shape = if look(*action).1 {
                            Shape::new(56.0, 21.0, Tone::Primary).centered().grow()
                        } else {
                            Shape::new(56.0, 18.0, Tone::Panel).centered()
                        };
                        button(actions, kit, caption, *action, shape);
                    }
                }
            });
        });
        if headings.is_empty() {
            return;
        }
        let east = Node {
            flex_grow: 1.0,
            padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
            column_gap: Val::Px(34.0),
            border_radius: rounded(RADIUS_PANEL),
            // Every switch that is on adds a line: what no longer fits is scrolled to.
            align_items: AlignItems::FlexStart,
            overflow: Overflow::scroll_y(),
            ..default()
        };
        screen.spawn((PageBody, east, BackgroundColor(HULL))).with_children(|east| {
            let lines: Vec<usize> = grouped.iter().map(|rows| rows.len()).collect();
            let half = balanced(&lines);
            let columns = [(0, half), (half, headings.len())];
            for (from, to) in columns {
                let side = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..column(0.0) };
                east.spawn(side).with_children(|side| {
                    for index in from..to {
                        if let Some(heading) = headings.get(index) {
                            plain(side, kit, heading, Tone::Raised);
                        }
                        let settings = grouped.get(index).copied().unwrap_or_default();
                        let shown =
                            |row: &&Row| matches!(row, Row::Stepper { .. } | Row::Check { .. });
                        for row in settings.iter().filter(shown) {
                            plain(side, kit, row, Tone::Raised);
                        }
                    }
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_groups_of_the_setup_are_split_into_two_columns_of_about_equal_length() {
        assert_eq!(balanced(&[4, 2, 2, 2, 5, 4]), 4, "four short groups beside two long ones");
        assert_eq!(balanced(&[4, 2, 2, 3, 6, 4]), 4, "also with every switch on");
        assert_eq!(balanced(&[3, 3]), 1, "two alike: one each");
        assert_eq!(balanced(&[9]), 1, "one group: all of it in the first column");
        assert_eq!(balanced(&[]), 0, "nothing to split");
    }
}
