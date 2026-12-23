//! Draws the shell's panel and turns clicks and key presses into shell actions.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use super::pointer::Pointer;
use super::screens;
use super::theme::Fonts;
use super::widgets::Kit;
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
    mut buttons: Query<(&Clickable, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor)>,
    roots: Query<(&ComputedNode, &UiGlobalTransform), With<MenuRoot>>,
    mut shell: ResMut<Shell>,
    mut pending: ResMut<Pending>,
    mut pointer: ResMut<Pointer>,
) {
    let cursor = windows.single().ok().and_then(Window::physical_cursor_position);
    let under = |node: &ComputedNode, transform: &UiGlobalTransform| {
        cursor.is_some_and(|cursor| node.contains_point(*transform, cursor))
    };
    pointer.over_ui = roots.iter().any(|(node, transform)| under(node, transform));
    let mut hit = None;
    for (clickable, node, transform, mut background) in &mut buttons {
        let over = under(node, transform);
        let wanted = if over { clickable.hover } else { clickable.rest };
        if background.0 != wanted {
            background.0 = wanted;
        }
        if over {
            hit = Some(clickable.action);
        }
    }
    if let Some(action) = hit
        && mouse.just_pressed(MouseButton::Left)
    {
        let effects = shell.apply(action);
        pending.0.extend(effects);
    }
}

/// What a key press means: Escape goes back; in a name dialog keys are text.
fn key_actions(key: &Key, typing: bool) -> Vec<UiAction> {
    match key {
        Key::Escape => vec![UiAction::Cancel],
        Key::Enter if typing => vec![UiAction::Confirm],
        Key::Backspace if typing => vec![UiAction::Erase],
        Key::Space if typing => vec![UiAction::Type(' ')],
        Key::Character(text) if typing => text.chars().map(UiAction::Type).collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn keys(
    mut events: MessageReader<KeyboardInput>,
    mut shell: ResMut<Shell>,
    mut pending: ResMut<Pending>,
) {
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        for action in key_actions(&event.logical_key, shell.is_typing()) {
            let effects = shell.apply(action);
            pending.0.extend(effects);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_always_goes_back() {
        assert_eq!(key_actions(&Key::Escape, false), vec![UiAction::Cancel], "in a menu");
        assert_eq!(key_actions(&Key::Escape, true), vec![UiAction::Cancel], "in a name dialog");
    }

    #[test]
    fn keys_are_text_only_while_typing() {
        let letter = Key::Character("ä".into());
        assert_eq!(
            key_actions(&letter, true),
            vec![UiAction::Type('ä')],
            "a letter of the keyboard layout"
        );
        assert_eq!(key_actions(&Key::Space, true), vec![UiAction::Type(' ')], "space");
        assert_eq!(key_actions(&Key::Backspace, true), vec![UiAction::Erase], "backspace");
        assert_eq!(key_actions(&Key::Enter, true), vec![UiAction::Confirm], "enter confirms");
        for key in [letter, Key::Space, Key::Backspace, Key::Enter] {
            assert_eq!(
                key_actions(&key, false),
                Vec::new(),
                "{key:?} is not text outside a dialog"
            );
        }
    }
}
