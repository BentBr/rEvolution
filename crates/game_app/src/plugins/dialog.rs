//! A question or a short menu in the middle of the window; what lies behind is dimmed.
//!
//! A question has up to three answers: they stand in one line at its east end, the
//! step back first and what the dialog is for last. More buttons than that are a
//! menu, and stand one below the other.

use bevy::prelude::*;
use bevy::text::LineHeight;

use super::menu::MenuRoot;
use super::screens::{full_screen, plain};
use super::shelf::portrait;
use super::theme::{EMBER, HULL, SHELL, VEIL};
use super::widgets::{
    Kit, Shape, Tone, button, column, head, icon, idle, line, look, rounded, words,
};
use crate::shell::{Panel, Row, UiAction};

/// The most answers that fit in one line.
const ANSWERS: usize = 3;
const RADIUS: f32 = 20.0;
/// How high a button of a dialog is, and how large its words are.
const BUTTON: (f32, f32) = (46.0, 17.0);
/// The words of a dialog, and the room one line of them takes.
const TEXT: (f32, f32) = (18.0, 26.0);

/// What a button of a dialog looks like.
pub(crate) const fn tone(action: UiAction) -> Tone {
    match action {
        UiAction::ResetAchievements | UiAction::DeleteHabitat => Tone::Danger,
        // A step back is a frame, not a surface.
        UiAction::Cancel => Tone::Outline,
        _ if look(action).1 => Tone::Primary,
        _ => Tone::Raised,
    }
}

const fn answer(row: &Row) -> Option<UiAction> {
    match row {
        Row::Button(_, action) | Row::Idle(_, action) => Some(*action),
        _ => None,
    }
}

/// Whether the buttons stand in one line: a question does, a menu does not.
pub(crate) fn asks(rows: &[Row]) -> bool {
    rows.iter().filter_map(answer).count() <= ANSWERS
}

/// How wide the dialog is at the designed window size: a menu is narrow, something to
/// type into a little wider, and a question has room for its answers side by side.
pub(crate) fn width(rows: &[Row]) -> f32 {
    let answers = rows.iter().filter_map(answer).count();
    let typed = rows.iter().any(|row| matches!(row, Row::Entry { .. }));
    match answers {
        _ if answers > ANSWERS => 440.0,
        _ if typed => 520.0,
        ANSWERS => 660.0,
        _ => 640.0,
    }
}

/// Where an answer stands in its line, from the west: the step back, what else there
/// is, then what loses something or what the dialog is for.
const fn place(action: UiAction) -> u8 {
    match tone(action) {
        Tone::Outline => 0,
        Tone::Primary | Tone::Danger => 2,
        _ => 1,
    }
}

/// The answers of a question in the order they stand in.
pub(crate) fn answers(rows: &[Row]) -> Vec<&Row> {
    let mut found: Vec<&Row> = rows.iter().filter(|row| answer(row).is_some()).collect();
    found.sort_by_key(|row| answer(row).map_or(1, place));
    found
}

fn press(parent: &mut ChildSpawnerCommands, kit: &Kit, row: &Row, centred: bool) {
    let (height, text) = BUTTON;
    match row {
        Row::Button(caption, action) => {
            let shape = Shape::new(height, text, tone(*action));
            button(parent, kit, caption, *action, if centred { shape.centered() } else { shape });
        }
        Row::Idle(caption, action) => {
            idle(parent, kit, caption, *action, Shape::new(height, text, Tone::Raised));
        }
        _ => {}
    }
}

pub(crate) fn dialog(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let screen = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..full_screen()
    };
    let question = asks(&panel.rows);
    commands.spawn((MenuRoot, screen, BackgroundColor(VEIL))).with_children(|screen| {
        let window = Node {
            width: Val::Px(width(&panel.rows)),
            padding: UiRect::all(Val::Px(28.0)),
            border_radius: rounded(RADIUS),
            ..column(if question { 14.0 } else { 10.0 })
        };
        let heads = panel.rows.iter().find_map(|row| match row {
            Row::Button(_, action) => head(*action),
            _ => None,
        });
        screen.spawn((window, BackgroundColor(HULL))).with_children(|window| {
            for row in &panel.rows {
                match row {
                    Row::Title(title) => {
                        window.spawn(line(10.0)).with_children(|title_line| {
                            if let Some(picture) = heads {
                                title_line.spawn(icon(kit, picture, 30.0, EMBER));
                            }
                            title_line.spawn(words(title, kit.fonts.display(26.0), SHELL));
                        });
                    }
                    Row::Text(text) => {
                        let (size, room) = TEXT;
                        let spaced = LineHeight::Px(room);
                        window.spawn((words(text, kit.fonts.text(size), SHELL), spaced));
                    }
                    Row::Button(..) | Row::Idle(..) if question => {}
                    Row::Button(..) | Row::Idle(..) => press(window, kit, row, true),
                    Row::Card(shown) => portrait(window, kit, shown),
                    _ => plain(window, kit, row, Tone::Raised),
                }
            }
            if question {
                let foot = Node {
                    width: Val::Percent(100.0),
                    margin: UiRect::top(Val::Px(10.0)),
                    justify_content: JustifyContent::FlexEnd,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(10.0),
                    ..line(12.0)
                };
                window.spawn(foot).with_children(|foot| {
                    for row in answers(&panel.rows) {
                        press(foot, kit, row, false);
                    }
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::Screen;

    fn button(caption: &str, action: UiAction) -> Row {
        Row::Button(caption.to_owned(), action)
    }

    #[test]
    fn a_question_puts_its_answers_in_a_line_and_a_menu_below_each_other() {
        let question = [
            Row::Title("Save first?".to_owned()),
            button("Keep editing", UiAction::Cancel),
            button("Leave", UiAction::Discard),
            Row::Idle("Save and leave".to_owned(), UiAction::SaveAnd),
        ];
        assert!(asks(&question), "three answers fit in a line");
        assert!((width(&question) - 660.0).abs() < 0.1, "and get the room for it");
        let two = &question[..3];
        assert!(asks(two), "two do as well");
        assert!((width(two) - 640.0).abs() < 0.1, "in a slightly narrower dialog");
        let menu: Vec<Row> =
            (0..5).map(|_| button("Entry", UiAction::Open(Screen::Settings))).collect();
        assert!(!asks(&menu), "five buttons are a menu");
        assert!((width(&menu) - 440.0).abs() < 0.1, "which is narrow");
    }

    #[test]
    fn something_to_type_into_makes_the_dialog_a_little_narrower() {
        let rows = [
            Row::Entry {
                label: "Name".to_owned(),
                value: String::new(),
                edit: UiAction::NameIt,
                typing: true,
            },
            button("Save", UiAction::Confirm),
            button("Back", UiAction::Cancel),
        ];
        assert!((width(&rows) - 520.0).abs() < 0.1, "a field does not need the full width");
    }

    #[test]
    fn the_step_back_stands_first_and_what_the_dialog_is_for_last() {
        let rows = [
            button("Save", UiAction::Confirm),
            Row::Text("in between".to_owned()),
            button("Without saving", UiAction::Discard),
            button("Back", UiAction::Cancel),
        ];
        let order: Vec<Option<UiAction>> = answers(&rows).into_iter().map(answer).collect();
        assert_eq!(
            order,
            [Some(UiAction::Cancel), Some(UiAction::Discard), Some(UiAction::Confirm)],
            "from the west: back, the other way, the main one"
        );
        let delete = [button("Delete", UiAction::DeleteHabitat), button("Keep", UiAction::Cancel)];
        let last = answers(&delete).last().copied().and_then(answer);
        assert_eq!(last, Some(UiAction::DeleteHabitat), "what loses something stands last too");
    }

    #[test]
    fn the_buttons_of_a_dialog_are_of_four_kinds() {
        assert_eq!(tone(UiAction::Cancel), Tone::Outline, "a step back is a frame");
        assert_eq!(tone(UiAction::DeleteHabitat), Tone::Danger, "something is lost");
        assert_eq!(tone(UiAction::Confirm), Tone::Primary, "what the dialog is for");
        assert_eq!(tone(UiAction::Discard), Tone::Raised, "everything else");
        assert!(BUTTON.0 >= 44.0, "and every one is high enough to hit");
        assert!(TEXT.0 >= 18.0 && TEXT.1 >= 26.0, "the words are 18 px in lines of 26");
    }
}
