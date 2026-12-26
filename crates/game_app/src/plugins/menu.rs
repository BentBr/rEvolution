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
        // In the creator the current tool is the one thing that is "alive now".
        let current =
            (shell.screen == Screen::Creator).then_some(UiAction::Tool(shell.creator.tool));
        let kit = Kit { fonts: &fonts, server: &server, current };
        screens::spawn(&mut commands, &kit, &panel);
    }
    *shown = Some(panel);
}

/// Highlights the button under the pointer and applies its action on a click.
pub(crate) fn clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(
        &Clickable,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&CalculatedClip>,
        &mut BackgroundColor,
    )>,
    roots: Query<(&ComputedNode, &UiGlobalTransform), With<MenuRoot>>,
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
    let mut hit = None;
    for (clickable, node, transform, clip, mut background) in &mut buttons {
        // What a page has scrolled out of sight is not there to be clicked.
        let over = under(node, transform, clip);
        let wanted = if over { clickable.hover } else { clickable.rest };
        if background.0 != wanted {
            background.0 = wanted;
        }
        // While a callout is told, its button is the only one.
        if over && (shell.tour.is_none() || clickable.action == UiAction::CalloutNext) {
            hit = Some(clickable.action);
        }
    }
    if let Some(action) = hit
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
            // A shortcut is not text.
            Vec::new()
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
}
