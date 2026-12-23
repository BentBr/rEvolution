//! The tooltip: a short explanation next to the pointer while it rests on a menu row.

use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

const WIDTH: f32 = 520.0;
/// Room kept below the pointer for a tooltip of a few lines.
const HEIGHT: f32 = 130.0;
const OFFSET: f32 = 18.0;
const TEXT_SIZE: f32 = 17.0;
const BACKGROUND: Color = Color::srgb(0.93, 0.91, 0.80);
const INK: Color = Color::srgb(0.08, 0.08, 0.10);

/// A menu row that explains itself when the pointer rests on it.
#[derive(Debug, Component)]
pub(crate) struct Hint(pub(crate) String);

#[derive(Debug, Component)]
pub(crate) struct Tooltip;

/// Where the tooltip goes (left, top) for a pointer at `cursor` in a window of size
/// `window`: to the lower right of the pointer, and inside the window.
fn place(cursor: Vec2, window: Vec2) -> (f32, f32) {
    let right = cursor.x + OFFSET;
    let left = if right + WIDTH > window.x { (cursor.x - OFFSET - WIDTH).max(0.0) } else { right };
    let top = (cursor.y + OFFSET).min((window.y - HEIGHT).max(0.0));
    (left, top)
}

pub(crate) fn setup(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: Val::Px(WIDTH),
        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
        ..default()
    };
    commands
        .spawn((Tooltip, node, BackgroundColor(BACKGROUND), GlobalZIndex(100), Visibility::Hidden))
        .with_children(|inside| {
            inside.spawn((Text::default(), super::font(TEXT_SIZE), TextColor(INK)));
        });
}

/// Shows the hint of the row under the pointer next to it, or hides the tooltip.
pub(crate) fn follow(
    windows: Query<&Window, With<PrimaryWindow>>,
    hints: Query<(&Hint, &ComputedNode, &UiGlobalTransform)>,
    mut tips: Query<(&mut Node, &mut Visibility, &Children), With<Tooltip>>,
    mut texts: Query<&mut Text>,
) {
    let Ok(window) = windows.single() else { return };
    let physical = window.physical_cursor_position();
    let hovered = physical.and_then(|cursor| {
        hints.iter().find(|(_, node, transform)| node.contains_point(**transform, cursor))
    });
    let shown = hovered.zip(window.cursor_position());
    for (mut node, mut visibility, children) in &mut tips {
        let wanted = if shown.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
        let Some(((hint, ..), cursor)) = shown else { continue };
        let (left, top) = place(cursor, window.size());
        let (left, top) = (Val::Px(left), Val::Px(top));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        if let Some(mut text) = children.first().and_then(|child| texts.get_mut(*child).ok())
            && **text != hint.0
        {
            (**text).clone_from(&hint.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tooltip_sits_to_the_lower_right_of_the_pointer() {
        let window = Vec2::new(1600.0, 900.0);
        assert_eq!(place(Vec2::new(300.0, 200.0), window), (318.0, 218.0), "beside and below");
    }

    #[test]
    fn the_tooltip_stays_inside_the_window() {
        let window = Vec2::new(1600.0, 900.0);
        let (left, top) = place(Vec2::new(1500.0, 880.0), window);
        assert!(left + WIDTH <= 1500.0, "near the right edge it flips to the left: {left}");
        assert!(top + HEIGHT <= 900.0, "near the bottom it moves up: {top}");
        let tiny = Vec2::new(300.0, 80.0);
        assert_eq!(place(Vec2::new(290.0, 70.0), tiny), (0.0, 0.0), "never off-screen");
    }
}
