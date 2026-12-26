//! Whether the pointer is on something of the interface.
//!
//! Buttons are hit-tested by hand (Bevy 0.20 deprecates `Interaction`). The rectangle
//! of a node alone is not enough: what a scrolling page has scrolled out of sight
//! keeps its rectangle - under the header, under the "Back" button - and must not
//! take the click that was meant for those.

use bevy::prelude::*;
use bevy::ui::{CalculatedClip, UiGlobalTransform};

/// Whether `cursor` (in physical pixels) is on the part of a node that is drawn: inside
/// its rectangle and inside everything that clips it.
pub(crate) fn under(
    node: &ComputedNode,
    transform: &UiGlobalTransform,
    clip: Option<&CalculatedClip>,
    cursor: Vec2,
) -> bool {
    node.contains_point(*transform, cursor) && clip.is_none_or(|clip| clip.contains_point(cursor))
}

#[cfg(test)]
mod tests {
    use bevy::math::Affine2;

    use super::*;

    /// A button of 100 x 40 around `(200, 100)`.
    fn button() -> (ComputedNode, UiGlobalTransform) {
        let node = ComputedNode { size: Vec2::new(100.0, 40.0), ..ComputedNode::default() };
        (node, Affine2::from_translation(Vec2::new(200.0, 100.0)).into())
    }

    /// What a page that shows the rows from `top` to `bottom` lets through.
    fn page(top: f32, bottom: f32) -> CalculatedClip {
        CalculatedClip::default()
            .with_rect(Rect::new(0.0, top, 800.0, bottom), &UiGlobalTransform::default())
    }

    #[test]
    fn a_button_is_hit_inside_its_rectangle_only() {
        let (node, transform) = button();
        assert!(under(&node, &transform, None, Vec2::new(200.0, 100.0)), "its middle");
        assert!(under(&node, &transform, None, Vec2::new(151.0, 81.0)), "its corner");
        assert!(!under(&node, &transform, None, Vec2::new(200.0, 125.0)), "below it");
        assert!(!under(&node, &transform, None, Vec2::new(260.0, 100.0)), "beside it");
    }

    #[test]
    fn what_is_scrolled_out_of_sight_takes_no_click() {
        // Bug: a card scrolled under the header still took the click on the header.
        let (node, transform) = button();
        let middle = Vec2::new(200.0, 100.0);
        assert!(under(&node, &transform, Some(&page(50.0, 600.0)), middle), "in sight");
        assert!(!under(&node, &transform, Some(&page(150.0, 600.0)), middle), "scrolled out");
        let half = page(100.0, 600.0);
        assert!(
            under(&node, &transform, Some(&half), Vec2::new(200.0, 110.0)),
            "the half in sight"
        );
        assert!(!under(&node, &transform, Some(&half), Vec2::new(200.0, 90.0)), "not the other");
        let gone = CalculatedClip::FullyClipped;
        assert!(!under(&node, &transform, Some(&gone), middle), "clipped away altogether");
    }
}
