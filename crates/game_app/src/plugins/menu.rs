//! Draws the shell's panel and turns clicks and key presses into shell actions.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use domain_habitat::Habitat;

use super::pointer::Pointer;
use super::tooltip::Hint;
use super::view::miniature;
use crate::shell::{Effect, Layout, Panel, Row, Shell, UiAction};

const TITLE_SIZE: f32 = 40.0;
const TEXT_SIZE: f32 = 20.0;
const STEPPER_LABEL_WIDTH: f32 = 400.0;
const STEPPER_VALUE_WIDTH: f32 = 220.0;
/// How wide the small picture of a habitat is.
const PREVIEW_WIDTH: f32 = 272.0;
/// How many pictures fit side by side.
const PREVIEWS_PER_LINE: f32 = 4.0;
const PREVIEW_GAP: f32 = 14.0;
const PREVIEW_PADDING: f32 = 8.0;

const PANEL: Color = Color::srgba(0.05, 0.06, 0.08, 0.88);
const BUTTON: Color = Color::srgb(0.20, 0.24, 0.32);
const BUTTON_HOVER: Color = Color::srgb(0.32, 0.40, 0.55);
const INK: Color = Color::srgb(0.92, 0.92, 0.88);
const DIM: Color = Color::srgb(0.70, 0.72, 0.70);

/// Effects the shell asked for, waiting to be carried out.
#[derive(Debug, Default, Resource)]
pub(crate) struct Pending(pub(crate) Vec<Effect>);

#[derive(Debug, Component)]
pub(crate) struct MenuRoot;

#[derive(Debug, Component)]
pub(crate) struct Clickable(UiAction);

fn label(content: &str, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(content), super::font(size), TextColor(color))
}

fn button(parent: &mut ChildSpawnerCommands, caption: &str, action: UiAction) {
    let node = Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)), ..default() };
    parent.spawn((Clickable(action), node, BackgroundColor(BUTTON))).with_children(|inside| {
        inside.spawn(label(caption, TEXT_SIZE, INK));
    });
}

fn fixed_width(parent: &mut ChildSpawnerCommands, content: &str, width: f32, centered: bool) {
    let justify_content = if centered { JustifyContent::Center } else { JustifyContent::FlexStart };
    parent.spawn(Node { width: Val::Px(width), justify_content, ..default() }).with_children(
        |inside| {
            inside.spawn(label(content, TEXT_SIZE, INK));
        },
    );
}

fn row(parent: &mut ChildSpawnerCommands, row: &Row) {
    match row {
        Row::Title(title) => {
            parent.spawn(label(title, TITLE_SIZE, INK));
        }
        Row::Text(text) => {
            parent.spawn(label(text, TEXT_SIZE, DIM));
        }
        Row::Button(caption, action) => button(parent, caption, *action),
        Row::Stepper { label: name, value, down, up, hint, open } => {
            let line =
                Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() };
            parent.spawn((line, Hint(hint.clone()))).with_children(|line| {
                fixed_width(line, name, STEPPER_LABEL_WIDTH, false);
                button(line, "<", *down);
                match open {
                    Some(action) => wide_button(line, value, *action),
                    None => fixed_width(line, value, STEPPER_VALUE_WIDTH, true),
                }
                button(line, ">", *up);
            });
        }
        Row::Preview { caption, action, habitat } => preview(parent, caption, *action, habitat),
    }
}

/// A button as wide as a stepper's value, so the line keeps its shape.
fn wide_button(parent: &mut ChildSpawnerCommands, caption: &str, action: UiAction) {
    let node = Node {
        width: Val::Px(STEPPER_VALUE_WIDTH),
        justify_content: JustifyContent::Center,
        padding: UiRect::axes(Val::Px(0.0), Val::Px(7.0)),
        ..default()
    };
    parent.spawn((Clickable(action), node, BackgroundColor(BUTTON))).with_children(|inside| {
        inside.spawn(label(caption, TEXT_SIZE, INK));
    });
}

/// A habitat as a small picture with its name below; the whole card is the button.
fn preview(parent: &mut ChildSpawnerCommands, caption: &str, action: UiAction, habitat: &Habitat) {
    let (patches, height) = miniature(habitat, PREVIEW_WIDTH);
    let card = Node { padding: UiRect::all(Val::Px(PREVIEW_PADDING)), ..column(6.0) };
    parent.spawn((Clickable(action), card, BackgroundColor(BUTTON))).with_children(|card| {
        let canvas = Node {
            width: Val::Px(PREVIEW_WIDTH),
            height: Val::Px(height),
            overflow: Overflow::clip(),
            ..default()
        };
        card.spawn(canvas).with_children(|canvas| {
            for (layer, [left, top, width, tall]) in patches {
                let patch = Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    top: Val::Px(top),
                    width: Val::Px(width),
                    height: Val::Px(tall),
                    ..default()
                };
                canvas.spawn((patch, BackgroundColor(layer.color())));
            }
        });
        card.spawn(label(caption, TEXT_SIZE, INK));
    });
}

/// The rows of a panel: pictures that follow each other side by side, the rest one per line.
fn rows(parent: &mut ChildSpawnerCommands, entries: &[Row]) {
    let is_picture = |entry: &Row| matches!(entry, Row::Preview { .. });
    for group in entries.chunk_by(|left, right| is_picture(left) && is_picture(right)) {
        if group.first().is_some_and(is_picture) {
            let card = PREVIEW_PADDING.mul_add(2.0, PREVIEW_WIDTH);
            let gallery = Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(PREVIEW_GAP),
                row_gap: Val::Px(PREVIEW_GAP),
                max_width: Val::Px((card + PREVIEW_GAP) * PREVIEWS_PER_LINE),
                ..default()
            };
            parent.spawn(gallery).with_children(|gallery| {
                for entry in group {
                    row(gallery, entry);
                }
            });
        } else {
            for entry in group {
                row(parent, entry);
            }
        }
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(gap),
        ..default()
    }
}

fn spawn_center(commands: &mut Commands, panel: &Panel) {
    let screen = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        ..column(0.0)
    };
    commands.spawn((MenuRoot, screen)).with_children(|screen| {
        let card = Node { padding: UiRect::all(Val::Px(28.0)), ..column(10.0) };
        screen.spawn((card, BackgroundColor(PANEL))).with_children(|card| {
            rows(card, &panel.rows);
        });
    });
}

fn spawn_top_bar(commands: &mut Commands, panel: &Panel) {
    let bar = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(0.0),
        left: Val::Px(0.0),
        width: Val::Percent(100.0),
        padding: UiRect::all(Val::Px(8.0)),
        ..column(6.0)
    };
    commands.spawn((MenuRoot, bar, BackgroundColor(PANEL))).with_children(|bar| {
        let buttons = Node {
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(6.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        };
        bar.spawn(buttons).with_children(|buttons| {
            for entry in panel.rows.iter().filter(|entry| matches!(entry, Row::Button(..))) {
                row(buttons, entry);
            }
        });
        for entry in panel.rows.iter().filter(|entry| !matches!(entry, Row::Button(..))) {
            row(bar, entry);
        }
    });
}

/// Rebuilds the menu whenever what it should show has changed.
pub(crate) fn render(
    mut commands: Commands,
    shell: Res<Shell>,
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
        match panel.layout {
            Layout::Center => spawn_center(&mut commands, &panel),
            Layout::TopBar => spawn_top_bar(&mut commands, &panel),
        }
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
        let wanted = if over { BUTTON_HOVER } else { BUTTON };
        if background.0 != wanted {
            background.0 = wanted;
        }
        if over {
            hit = Some(clickable.0);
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
