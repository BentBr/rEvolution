//! The pause menu: the game on the west side, what can change of the experiment on
//! the east side - and the line that leads to each of those things.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::cards::habitat_picture;
use super::dialog::OVER_THE_LAB;
use super::menu::{Clickable, MenuRoot};
use super::screens::{full_screen, plain};
use super::theme::{ABYSS, HULL, Icon, LINE, MIST, SHELL, VEIL};
use super::widgets::{Kit, Shape, Tone, button, column, icon, line, rounded, words};
use crate::shell::{Panel, Row, Screen, Sign, UiAction};

/// How wide the dialog is at the designed window size: with what can change, and
/// with the game alone.
const WIDE: f32 = 800.0;
const NARROW: f32 = 324.0;
/// The side of the game.
const GAME: f32 = 268.0;
/// How wide the picture of a habitat is in a line.
const PICTURE: f32 = 80.0;

/// The picture that stands for a thing of the experiment.
pub(crate) const fn sign_icon(sign: Sign) -> Icon {
    match sign {
        Sign::Habitat => Icon::ChangeHabitat,
        Sign::Settings => Icon::ChangeSettings,
        Sign::FoundersRandom => Icon::FoundersRandom,
        Sign::FoundersSaved => Icon::FoundersSaved,
        Sign::Preserved => Icon::Preserve,
        Sign::Nature => Icon::Nature,
    }
}

/// How wide the dialog is: narrow while nothing of the experiment can change.
pub(crate) fn width(rows: &[Row]) -> f32 {
    if rows.iter().any(|row| matches!(row, Row::Link { .. })) { WIDE } else { NARROW }
}

/// A line that leads to where something of the experiment is changed: its picture,
/// its name, how it is now. `pictured` lines show the habitat itself where there is one.
pub(crate) fn link(parent: &mut ChildSpawnerCommands, kit: &Kit, row: &Row, pictured: bool) {
    let Row::Link { picture, sign, title, text, action } = row else { return };
    let (rest, hover, ink) = Tone::Raised.colors();
    let shown = picture.as_ref().filter(|_| pictured);
    let node = Node {
        min_height: Val::Px(62.0),
        padding: UiRect {
            left: Val::Px(if shown.is_some() { 9.0 } else { 16.0 }),
            right: Val::Px(12.0),
            top: Val::Px(6.0),
            bottom: Val::Px(6.0),
        },
        border_radius: rounded(13.0),
        ..line(14.0)
    };
    parent
        .spawn((Clickable::new(*action, rest, hover), node, BackgroundColor(rest)))
        .with_children(|inside| {
            match shown {
                Some(habitat) => habitat_picture(inside, kit, habitat, PICTURE),
                None => {
                    inside.spawn(icon(kit, sign_icon(*sign), 28.0, ink));
                }
            }
            let said = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..column(0.0) };
            inside.spawn(said).with_children(|said| {
                said.spawn(words(title, kit.fonts.display(18.0), ink));
                said.spawn(words(text, kit.fonts.text(16.0), MIST));
            });
            inside.spawn(icon(kit, Icon::Next, 20.0, ink));
        });
}

/// What a button of the game's side looks like: going on is what the menu is for,
/// leaving stands apart as a frame.
const fn shape(action: UiAction) -> Shape {
    match action {
        UiAction::Open(Screen::Lab) => Shape::new(58.0, 20.0, Tone::Primary),
        UiAction::Open(Screen::MainMenu) => Shape::new(48.0, 18.0, Tone::Outline),
        _ => Shape::new(48.0, 18.0, Tone::Raised),
    }
}

fn game(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[Row]) {
    let side = Node { width: Val::Px(GAME), flex_shrink: 0.0, ..column(12.0) };
    parent.spawn(side).with_children(|side| {
        for row in rows {
            match row {
                Row::Title(title) => {
                    side.spawn(words(title, kit.fonts.display(28.0), SHELL));
                }
                // Leaving stands at the foot, apart from the rest.
                Row::Button(caption, action @ UiAction::Open(Screen::MainMenu)) => {
                    side.spawn(Node { flex_grow: 1.0, min_height: Val::Px(14.0), ..default() });
                    button(side, kit, caption, *action, shape(*action));
                }
                Row::Button(caption, action) => {
                    button(side, kit, caption, *action, shape(*action));
                }
                _ => {}
            }
        }
    });
}

fn experiment(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[Row]) {
    let side = Node {
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        padding: UiRect { bottom: Val::Px(20.0), ..UiRect::all(Val::Px(18.0)) },
        border_radius: rounded(16.0),
        ..column(10.0)
    };
    parent.spawn((side, BackgroundColor(ABYSS))).with_children(|side| {
        for row in rows {
            match row {
                Row::Group(heading) => {
                    side.spawn(words(heading, kit.fonts.medium(18.0), MIST));
                }
                Row::Link { .. } => link(side, kit, row, true),
                _ => {}
            }
        }
    });
}

pub(crate) fn pause(commands: &mut Commands, kit: &Kit, panel: &Panel) {
    let screen = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..full_screen()
    };
    let wide = width(&panel.rows);
    // Over everything of the experiment, its side panel included.
    commands.spawn((MenuRoot, screen, BackgroundColor(VEIL), OVER_THE_LAB)).with_children(
        |screen| {
            let window = Node {
                width: Val::Px(wide),
                padding: UiRect {
                    top: Val::Px(26.0),
                    bottom: Val::Px(28.0),
                    ..UiRect::horizontal(Val::Px(28.0))
                },
                border: UiRect::all(Val::Px(2.0)),
                border_radius: rounded(22.0),
                ..column(14.0)
            };
            screen.spawn((window, BackgroundColor(HULL), BorderColor::all(LINE))).with_children(
                |window| {
                    let sides = Node {
                        align_items: AlignItems::Stretch,
                        column_gap: Val::Px(26.0),
                        ..default()
                    };
                    window.spawn(sides).with_children(|sides| {
                        game(sides, kit, &panel.rows);
                        if wide > NARROW {
                            experiment(sides, kit, &panel.rows);
                        }
                    });
                    // What a save came to is said below both sides.
                    for row in &panel.rows {
                        if matches!(row, Row::Text(_) | Row::Warning(_)) {
                            plain(window, kit, row, Tone::Raised);
                        }
                    }
                },
            );
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_is_narrow_while_nothing_of_the_experiment_can_change() {
        let game = vec![
            Row::Title("Paused".to_owned()),
            Row::Button("Resume".to_owned(), UiAction::Open(Screen::Lab)),
        ];
        assert!((width(&game) - NARROW).abs() < f32::EPSILON, "the game alone");
        let mut both = game;
        both.push(Row::Link {
            picture: None,
            sign: Sign::Settings,
            title: "Settings".to_owned(),
            text: "Nothing changed so far".to_owned(),
            action: UiAction::Open(Screen::ExperimentSettings),
        });
        assert!((width(&both) - WIDE).abs() < f32::EPSILON, "with what can change beside it");
        let room = NARROW - GAME;
        assert!(room >= 56.0, "the game's side fits the narrow dialog with its padding: {room}");
    }

    #[test]
    fn going_on_is_the_main_button_and_leaving_a_frame() {
        assert_eq!(shape(UiAction::Open(Screen::Lab)).tone, Tone::Primary, "resume");
        assert_eq!(shape(UiAction::Open(Screen::MainMenu)).tone, Tone::Outline, "main menu");
        assert_eq!(shape(UiAction::Restart).tone, Tone::Raised, "the rest");
        assert!(
            shape(UiAction::Open(Screen::Lab)).height > shape(UiAction::Restart).height,
            "and the largest"
        );
    }

    #[test]
    fn every_thing_of_the_experiment_has_a_picture_of_its_own() {
        let signs = [
            Sign::Habitat,
            Sign::Settings,
            Sign::FoundersRandom,
            Sign::FoundersSaved,
            Sign::Preserved,
            Sign::Nature,
        ];
        let mut seen = Vec::new();
        for sign in signs {
            let picture = sign_icon(sign);
            assert!(!seen.contains(&picture), "{sign:?} shares its picture");
            seen.push(picture);
        }
    }
}
