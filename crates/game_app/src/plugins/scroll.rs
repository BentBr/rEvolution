//! Scrolling the gene list of the sidebar: a genome can be a hundred genes long, the
//! sidebar holds about a dozen rows.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

/// The list of gene rows in the sidebar.
#[derive(Debug, Component)]
pub(crate) struct GeneList;

/// How far the gene list is scrolled, in logical pixels. Kept here because the sidebar
/// is redrawn whenever what it shows changes.
#[derive(Debug, Default, Resource)]
pub(crate) struct GeneScroll(pub(crate) f32);

/// How far one notch of a wheel moves the list.
const LINE: f32 = 32.0;

/// Where the list stands after the wheel turned by `turned` (positive: towards the
/// top), with `room` pixels of the list below what fits.
pub(crate) fn scrolled(now: f32, turned: f32, lines: bool, room: f32) -> f32 {
    let step = if lines { turned * LINE } else { turned };
    (now - step).clamp(0.0, room.max(0.0))
}

/// Moves the gene list with the mouse wheel.
pub(crate) fn wheel(
    mut turns: MessageReader<MouseWheel>,
    mut scroll: ResMut<GeneScroll>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<GeneList>>,
) {
    let turned: Vec<(f32, bool)> =
        turns.read().map(|turn| (turn.y, turn.unit == MouseScrollUnit::Line)).collect();
    let Ok((mut position, node)) = lists.single_mut() else {
        return;
    };
    let room = (node.content_size.y - node.size.y) * node.inverse_scale_factor;
    let mut now = scroll.0.min(room.max(0.0));
    for (y, lines) in turned {
        now = scrolled(now, y, lines, room);
    }
    if (scroll.0 - now).abs() > f32::EPSILON {
        scroll.0 = now;
    }
    if (position.0.y - now).abs() > f32::EPSILON {
        position.0.y = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_moves_the_list_within_what_there_is() {
        assert!((scrolled(0.0, -1.0, true, 500.0) - LINE).abs() < 1e-6, "a notch down: a line");
        assert!((scrolled(64.0, 1.0, true, 500.0) - 32.0).abs() < 1e-6, "a notch up: back");
        assert!(scrolled(10.0, 5.0, true, 500.0).abs() < 1e-6, "never above the first gene");
        assert!((scrolled(490.0, -9.0, true, 500.0) - 500.0).abs() < 1e-6, "nor past the last");
        assert!((scrolled(0.0, -7.5, false, 500.0) - 7.5).abs() < 1e-6, "a trackpad: pixels");
        assert!(scrolled(40.0, -3.0, true, -20.0).abs() < 1e-6, "a list that fits stays put");
    }
}
