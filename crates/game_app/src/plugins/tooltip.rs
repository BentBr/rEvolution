//! The tooltip: a short explanation next to the pointer while it rests on a menu row.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use super::hit;
use super::theme::{Fonts, INK, SHELL};
use super::widgets::rounded;

const WIDTH: f32 = 330.0;
/// Room kept below the pointer for a tooltip of several lines.
const HEIGHT: f32 = 170.0;
const OFFSET: f32 = 18.0;
const TEXT_SIZE: f32 = 15.0;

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

pub(crate) fn setup(mut commands: Commands, fonts: Res<Fonts>) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: Val::Px(WIDTH),
        padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
        border_radius: rounded(12.0),
        ..default()
    };
    commands
        .spawn((Tooltip, node, BackgroundColor(SHELL), GlobalZIndex(100), Visibility::Hidden))
        .with_children(|inside| {
            inside.spawn((Text::default(), fonts.text(TEXT_SIZE), TextColor(INK)));
        });
}

/// Shows the hint of the row under the pointer next to it, or hides the tooltip.
pub(crate) fn follow(
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    hints: Query<(&Hint, &ComputedNode, &UiGlobalTransform, Option<&CalculatedClip>)>,
    mut tips: Query<(&mut Node, &mut Visibility, &Children), With<Tooltip>>,
    mut texts: Query<&mut Text>,
) {
    let Ok(window) = windows.single() else { return };
    let physical = window.physical_cursor_position();
    let hovered = physical.and_then(|cursor| {
        hints.iter().find(|(_, node, transform, clip)| hit::under(node, transform, *clip, cursor))
    });
    let shown = hovered.zip(window.cursor_position());
    for (mut node, mut visibility, children) in &mut tips {
        let wanted = if shown.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
        let Some(((hint, ..), cursor)) = shown else { continue };
        // The interface is drawn `scale` times its designed size; so is the tooltip.
        let (left, top) = place(designed(cursor, scale.0), designed(window.size(), scale.0));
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

/// A place in window pixels, in the pixels the interface was designed in.
fn designed(place: Vec2, scale: f32) -> Vec2 {
    let scale = scale.max(f32::EPSILON);
    Vec2::new(place.x / scale, place.y / scale)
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
    fn a_scaled_interface_places_the_tooltip_in_designed_pixels() {
        let pointer = designed(Vec2::new(500.0, 250.0), 1.25);
        assert_eq!(pointer, Vec2::new(400.0, 200.0), "1.25 times larger: a fifth less");
        assert_eq!(designed(Vec2::new(8.0, 4.0), 1.0), Vec2::new(8.0, 4.0), "unscaled: as is");
        assert!(designed(Vec2::new(8.0, 4.0), 0.0).is_finite(), "no scale never divides by zero");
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
