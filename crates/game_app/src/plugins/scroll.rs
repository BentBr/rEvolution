//! Scrolling with the mouse wheel: the gene list of the sidebar (a genome can be a
//! hundred genes long) and the pages of the menu that are taller than the window.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::shell::{Screen, Shell};

/// The list of gene rows in the sidebar.
#[derive(Debug, Component)]
pub(crate) struct GeneList;

/// What a page of the menu shows below its title.
#[derive(Debug, Component)]
pub(crate) struct PageBody;

/// How far the gene list is scrolled, in logical pixels. Kept here because the sidebar
/// is redrawn whenever what it shows changes.
#[derive(Debug, Default, Resource)]
pub(crate) struct GeneScroll(pub(crate) f32);

/// How far the open page is scrolled, and which page that is: another page starts at
/// its top. Kept here because a page is redrawn with every click.
#[derive(Debug, Default, Resource)]
pub(crate) struct PageScroll(f32, Screen);

/// How far one notch of a wheel moves the list.
const LINE: f32 = 32.0;

/// Where the list stands after the wheel turned by `turned` (positive: towards the
/// top), with `room` pixels of the list below what fits.
pub(crate) fn scrolled(now: f32, turned: f32, lines: bool, room: f32) -> f32 {
    let step = if lines { turned * LINE } else { turned };
    (now - step).clamp(0.0, room.max(0.0))
}

/// What the wheel needs of something that scrolls.
type Scrolled<'a> = (&'a mut ScrollPosition, &'a ComputedNode);

/// Moves `position` to where the wheel left it, and says where that is.
fn moved(
    turned: &[(f32, bool)],
    kept: f32,
    position: &mut ScrollPosition,
    node: &ComputedNode,
) -> f32 {
    let room = (node.content_size.y - node.size.y) * node.inverse_scale_factor;
    let mut now = kept.min(room.max(0.0));
    for (y, lines) in turned {
        now = scrolled(now, *y, *lines, room);
    }
    if (position.0.y - now).abs() > f32::EPSILON {
        position.0.y = now;
    }
    now
}

/// Moves what can be scrolled with the mouse wheel: the open page of the menu, or -
/// while there is none - the gene list.
pub(crate) fn wheel(
    mut turns: MessageReader<MouseWheel>,
    shell: Res<Shell>,
    (mut genes, mut page): (ResMut<GeneScroll>, ResMut<PageScroll>),
    mut lists: Query<Scrolled, (With<GeneList>, Without<PageBody>)>,
    mut pages: Query<Scrolled, With<PageBody>>,
) {
    let turned: Vec<(f32, bool)> =
        turns.read().map(|turn| (turn.y, turn.unit == MouseScrollUnit::Line)).collect();
    if page.1 != shell.screen {
        *page = PageScroll(0.0, shell.screen);
    }
    if let Ok((mut position, node)) = pages.single_mut() {
        let now = moved(&turned, page.0, &mut position, node);
        if (page.0 - now).abs() > f32::EPSILON {
            page.0 = now;
        }
        return;
    }
    if let Ok((mut position, node)) = lists.single_mut() {
        let now = moved(&turned, genes.0, &mut position, node);
        if (genes.0 - now).abs() > f32::EPSILON {
            genes.0 = now;
        }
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
