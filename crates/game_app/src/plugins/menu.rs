//! Draws the shell's panel and turns clicks and key presses into shell actions.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use super::music::Cues;
use super::pointer::Pointer;
use super::theme::Fonts;
use super::widgets::Kit;
use super::{hit, screens};
use crate::lab::Playback;
use crate::shell::{Effect, Panel, Screen, Shell, UiAction};

/// Effects the shell asked for, waiting to be carried out.
#[derive(Debug, Default, Resource)]
pub(crate) struct Pending(pub(crate) Vec<Effect>);

#[derive(Debug, Component)]
pub(crate) struct MenuRoot;

/// Something drawn over the game that is no part of the menu and outlives it: the
/// pointer does not reach through it either.
#[derive(Debug, Component)]
pub(crate) struct Solid;

/// What the pointer does not reach through.
type Opaque = Or<(With<MenuRoot>, With<Solid>)>;

/// A button as the pointer meets it: what it does, where it is, its surface, and
/// whether it lies on top of everything.
type Button = (
    &'static Clickable,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    Option<&'static CalculatedClip>,
    &'static mut BackgroundColor,
    Has<OnTop>,
);

/// Everything the pointer can be over, and what of it covers the buttons below.
type Layers<'w, 's> = (
    Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), Opaque>,
    Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<Solid>>,
);

/// The area of a node, in pixels: of two things under the pointer the smaller one
/// lies on the other.
fn area(node: &ComputedNode) -> f32 {
    let size = node.size();
    size.x * size.y
}

/// A button that lies on something [`Solid`]: it is pressed there, where nothing below is.
#[derive(Debug, Component)]
pub(crate) struct OnTop;

/// Whether a button under the pointer can be pressed: not through something solid
/// that lies over it - the overlay, the shade of a dropped file.
const fn reachable(covered: bool, on_top: bool) -> bool {
    on_top || !covered
}

/// Whether a thing of area `candidate` under the pointer is hit before the best one
/// so far: the button on a card before the card.
fn lies_on(candidate: f32, best: Option<f32>) -> bool {
    best.is_none_or(|best| candidate < best)
}

/// Something to click: what it does, and its surface at rest and under the pointer.
#[derive(Debug, Component)]
pub(crate) struct Clickable {
    action: UiAction,
    rest: Color,
    hover: Color,
}

impl Clickable {
    pub(crate) const fn new(action: UiAction, rest: Color, hover: Color) -> Self {
        Self { action, rest, hover }
    }
}

/// Rebuilds the menu whenever what it should show has changed.
pub(crate) fn render(
    mut commands: Commands,
    shell: Res<Shell>,
    fonts: Res<Fonts>,
    server: Res<AssetServer>,
    mut shown: Local<Option<Panel>>,
    roots: Query<Entity, With<MenuRoot>>,
) {
    if !shell.is_changed() && shown.is_some() {
        return;
    }
    let panel = shell.panel();
    if shown.as_ref() == Some(&panel) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    if !panel.rows.is_empty() {
        let kit = Kit { fonts: &fonts, server: &server };
        screens::spawn(&mut commands, &kit, &panel);
    }
    *shown = Some(panel);
}

/// Highlights the button under the pointer and applies its action on a click.
pub(crate) fn clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<Button>,
    (roots, covers): Layers,
    mut shell: ResMut<Shell>,
    mut pending: ResMut<Pending>,
    (mut pointer, mut cues): (ResMut<Pointer>, ResMut<Cues>),
) {
    let cursor = windows.single().ok().and_then(Window::physical_cursor_position);
    let under =
        |node: &ComputedNode, transform: &UiGlobalTransform, clip: Option<&CalculatedClip>| {
            cursor.is_some_and(|cursor| hit::under(node, transform, clip, cursor))
        };
    pointer.over_ui = roots.iter().any(|(node, transform)| under(node, transform, None));
    let mut hit: Option<(UiAction, f32)> = None;
    let covered = covers.iter().any(|(node, transform)| under(node, transform, None));
    for (clickable, node, transform, clip, mut background, on_top) in &mut buttons {
        // What a page has scrolled out of sight is not there to be clicked, nor what
        // lies under an overlay.
        let over = under(node, transform, clip) && reachable(covered, on_top);
        let wanted = if over { clickable.hover } else { clickable.rest };
        if background.0 != wanted {
            background.0 = wanted;
        }
        // While a callout is told, its button is the only one.
        let answers = shell.tour.is_none() || clickable.action == UiAction::CalloutNext;
        if over && answers && lies_on(area(node), hit.map(|(_, size)| size)) {
            hit = Some((clickable.action, area(node)));
        }
    }
    if let Some((action, _)) = hit
        && mouse.just_pressed(MouseButton::Left)
    {
        cues.answer(action);
        let effects = shell.apply(action);
        pending.0.extend(effects);
    }
}

/// What a key means while a callout is told: Enter and Space press its button.
fn told(key: &Key) -> Vec<UiAction> {
    match key {
        Key::Enter | Key::Space => vec![UiAction::CalloutNext],
        _ => Vec::new(),
    }
}

/// What a key press means: Escape goes back; in a name dialog keys are text. While the
/// run `asks` for a number the keys belong to that question, Escape included.
fn key_actions(key: &Key, typing: bool, asks: bool) -> Vec<UiAction> {
    if asks {
        return Vec::new();
    }
    match key {
        Key::Escape => vec![UiAction::Cancel],
        Key::Enter if typing => vec![UiAction::Confirm],
        Key::Backspace if typing => vec![UiAction::Erase],
        Key::Space if typing => vec![UiAction::Type(' ')],
        Key::Character(text) if typing => text.chars().map(UiAction::Type).collect(),
        _ => Vec::new(),
    }
}

/// Enter where something is about to be lost keeps it: the careful answer is the one
/// under the hand.
fn declines(key: &Key, screen: Screen) -> Option<UiAction> {
    if *key != Key::Enter {
        return None;
    }
    match screen {
        Screen::DeleteHabitat => Some(UiAction::Cancel),
        // Where generations are about to be lost, Enter saves them first.
        Screen::Lose(_) => Some(UiAction::SaveAnd),
        _ => None,
    }
}

/// What a key pressed with Command or Control means in the creator: Z takes a step of
/// the drawing back, Z with Shift or Y does it again.
fn shortcut(key: &Key, shift: bool) -> Option<UiAction> {
    match key {
        Key::Character(text) if text.eq_ignore_ascii_case("z") => {
            Some(if shift { UiAction::Redo } else { UiAction::Undo })
        }
        Key::Character(text) if text.eq_ignore_ascii_case("y") => Some(UiAction::Redo),
        _ => None,
    }
}

/// Whether a key press pastes: V with Command or Control held, while text is typed.
fn pastes(key: &Key, command: bool, typing: bool) -> bool {
    typing && command && matches!(key, Key::Character(text) if text.eq_ignore_ascii_case("v"))
}

/// The text on the clipboard as typing: one action per character. What a field does
/// not take, it leaves out itself.
fn pasted(text: &str) -> Vec<UiAction> {
    text.chars().filter(|character| !character.is_control()).map(UiAction::Type).collect()
}

/// The text the clipboard holds, if it holds text and can be read.
fn clipboard() -> String {
    arboard::Clipboard::new().and_then(|mut board| board.get_text()).unwrap_or_default()
}

pub(crate) fn keys(
    mut events: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    mut shell: ResMut<Shell>,
    mut pending: ResMut<Pending>,
    (playback, mut cues): (Res<Playback>, ResMut<Cues>),
) {
    let asks = shell.screen == Screen::Lab && playback.entry.is_some();
    let command = held.any_pressed([
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        let actions = if shell.tour.is_some() {
            told(&event.logical_key)
        } else if pastes(&event.logical_key, command, shell.is_typing()) {
            pasted(&clipboard())
        } else if command {
            // A shortcut is not text. Only the creator has any, and it alone answers.
            let shift = held.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            shortcut(&event.logical_key, shift).into_iter().collect()
        } else if let Some(kept) = declines(&event.logical_key, shell.screen) {
            vec![kept]
        } else {
            key_actions(&event.logical_key, shell.is_typing(), asks)
        };
        for action in actions {
            cues.answer(action);
            let effects = shell.apply(action);
            pending.0.extend(effects);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_v_pastes_the_clipboard_as_typing() {
        let v = Key::Character("v".into());
        assert!(pastes(&v, true, true), "Command or Control with V, while typing");
        assert!(pastes(&Key::Character("V".into()), true, true), "capital or not");
        assert!(!pastes(&v, false, true), "a plain v is a letter");
        assert!(!pastes(&v, true, false), "nothing to paste into");
        assert!(!pastes(&Key::Character("c".into()), true, true), "another shortcut");
        assert_eq!(
            pasted("K3\nx9\t"),
            vec![
                UiAction::Type('K'),
                UiAction::Type('3'),
                UiAction::Type('x'),
                UiAction::Type('9')
            ],
            "character by character, without line ends"
        );
        assert_eq!(pasted(""), Vec::new(), "an empty clipboard types nothing");
    }

    #[test]
    fn command_z_takes_a_step_back_and_shift_or_y_does_it_again() {
        let z = Key::Character("z".into());
        assert_eq!(shortcut(&z, false), Some(UiAction::Undo), "Command or Control with Z");
        assert_eq!(shortcut(&z, true), Some(UiAction::Redo), "with Shift as well");
        assert_eq!(shortcut(&Key::Character("Z".into()), true), Some(UiAction::Redo), "capital");
        assert_eq!(shortcut(&Key::Character("y".into()), false), Some(UiAction::Redo), "or Y");
        assert_eq!(shortcut(&Key::Character("s".into()), false), None, "no other shortcut");
        assert_eq!(shortcut(&Key::Enter, false), None, "nor a key that is no letter");
    }

    #[test]
    fn escape_always_goes_back() {
        assert_eq!(key_actions(&Key::Escape, false, false), vec![UiAction::Cancel], "in a menu");
        assert_eq!(
            key_actions(&Key::Escape, true, false),
            vec![UiAction::Cancel],
            "in a name dialog"
        );
        // Bug: Escape in the question for a number also opened the pause menu, and the
        // question was still there after it.
        assert_eq!(key_actions(&Key::Escape, false, true), Vec::new(), "the question's own");
    }

    #[test]
    fn keys_are_text_only_while_typing() {
        let letter = Key::Character("ä".into());
        assert_eq!(
            key_actions(&letter, true, false),
            vec![UiAction::Type('ä')],
            "a letter of the keyboard layout"
        );
        assert_eq!(key_actions(&Key::Space, true, false), vec![UiAction::Type(' ')], "space");
        assert_eq!(key_actions(&Key::Backspace, true, false), vec![UiAction::Erase], "backspace");
        assert_eq!(
            key_actions(&Key::Enter, true, false),
            vec![UiAction::Confirm],
            "enter confirms"
        );
        for key in [letter, Key::Space, Key::Backspace, Key::Enter] {
            assert_eq!(
                key_actions(&key, false, false),
                Vec::new(),
                "{key:?} is not text outside a dialog"
            );
        }
    }

    #[test]
    fn of_two_things_under_the_pointer_the_smaller_one_is_hit() {
        assert!(lies_on(500.0, None), "the first thing found is hit");
        assert!(lies_on(44.0 * 44.0, Some(291.0 * 218.0)), "the button on a card before the card");
        assert!(!lies_on(291.0 * 218.0, Some(44.0 * 44.0)), "whatever the order they are found in");
    }

    #[test]
    fn enter_keeps_a_habitat_that_is_about_to_be_removed() {
        assert_eq!(
            declines(&Key::Enter, Screen::DeleteHabitat),
            Some(UiAction::Cancel),
            "the careful answer"
        );
        assert_eq!(declines(&Key::Enter, Screen::HabitatNameDialog), None, "elsewhere it confirms");
        for going in [crate::shell::Going::Restart, crate::shell::Going::Menu] {
            assert_eq!(
                declines(&Key::Enter, Screen::Lose(going)),
                Some(UiAction::SaveAnd),
                "where generations are about to be lost, Enter saves them first"
            );
            assert_eq!(declines(&Key::Space, Screen::Lose(going)), None, "only Enter");
        }
        assert_eq!(declines(&Key::Space, Screen::DeleteHabitat), None, "and only Enter does it");
    }

    #[test]
    fn nothing_is_pressed_through_what_lies_over_it() {
        assert!(reachable(false, false), "an ordinary button with nothing over it");
        assert!(!reachable(true, false), "a card under the overlay is not opened by a click on it");
        assert!(reachable(true, true), "the overlay's own button is");
        assert!(reachable(false, true), "wherever it lies");
    }
}
