//! Where a callout goes: the frame around what it explains, the shade around the frame,
//! the bubble beside it and the pointer between them. Pure geometry, in interface pixels.

use bevy::prelude::{Rect, Vec2};

/// How wide the bubble is.
pub(crate) const BUBBLE: f32 = 348.0;
/// Between the frame and the bubble.
const GAP: f32 = 26.0;
/// Between the bubble and the edge of the window.
const MARGIN: f32 = 16.0;
/// How far the frame stands off what it explains.
const AROUND: f32 = 6.0;
/// The room a bubble needs above or below a frame.
const TALL: f32 = 250.0;
/// The pointer as drawn: it points north.
pub(crate) const POINTER: Vec2 = Vec2::new(28.0, 16.0);
/// Where the bubble stands, seen from the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Below,
    Above,
    East,
    West,
    /// No frame, or no room around it: in the middle of the window.
    Middle,
}

/// Where everything of a callout goes, in the pixels of the interface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    pub(crate) frame: Option<Rect>,
    pub(crate) side: Side,
    pub(crate) left: f32,
    /// The bubble hangs from its top edge - or, above a frame, stands on its bottom
    /// edge (measured from the bottom of the window), since its height follows its text.
    pub(crate) top: Option<f32>,
    pub(crate) bottom: Option<f32>,
    /// The middle of the pointer.
    pub(crate) pointer: Option<Vec2>,
}

/// Places a callout that explains `target` in a window of this size. The bubble goes
/// where there is room: below, above, east, west - and stays inside the window.
pub(crate) fn place(target: Option<Rect>, window: Vec2) -> Place {
    let middle = Place {
        frame: None,
        side: Side::Middle,
        left: (window.x - BUBBLE) / 2.0,
        top: Some(window.y * 0.3),
        bottom: None,
        pointer: None,
    };
    let Some(target) = target else { return middle };
    let frame = target.inflate(AROUND);
    let centre = frame.center();
    let wide = BUBBLE + GAP + MARGIN;
    let side = if window.y - frame.max.y >= TALL {
        Side::Below
    } else if frame.min.y >= TALL {
        Side::Above
    } else if window.x - frame.max.x >= wide {
        Side::East
    } else if frame.min.x >= wide {
        Side::West
    } else {
        Side::Middle
    };
    let across = (centre.x - BUBBLE / 2.0).clamp(MARGIN, (window.x - BUBBLE - MARGIN).max(MARGIN));
    let down = (centre.y - 90.0).clamp(MARGIN, (window.y - TALL - MARGIN).max(MARGIN));
    let tip = POINTER.y / 2.0 - 1.0;
    let beside = centre.y.clamp(down + 30.0, down + 90.0);
    let under = centre.x.clamp(across + 30.0, across + BUBBLE - 30.0);
    let place = Place { frame: Some(frame), side, left: across, ..middle };
    match side {
        Side::Below => Place {
            top: Some(frame.max.y + GAP),
            pointer: Some(Vec2::new(under, frame.max.y + GAP - tip)),
            ..place
        },
        Side::Above => Place {
            top: None,
            bottom: Some(window.y - frame.min.y + GAP),
            pointer: Some(Vec2::new(under, frame.min.y - GAP + tip)),
            ..place
        },
        Side::East => Place {
            left: frame.max.x + GAP,
            top: Some(down),
            pointer: Some(Vec2::new(frame.max.x + GAP - tip, beside)),
            ..place
        },
        Side::West => Place {
            left: frame.min.x - GAP - BUBBLE,
            top: Some(down),
            pointer: Some(Vec2::new(frame.min.x - GAP + tip, beside)),
            ..place
        },
        Side::Middle => place,
    }
}

/// The shade around `frame`: four rectangles that leave it clear, or the whole window.
pub(crate) fn shades(frame: Option<Rect>, window: Vec2) -> Vec<Rect> {
    let Some(frame) = frame else { return vec![Rect::from_corners(Vec2::ZERO, window)] };
    let inner = frame.intersect(Rect::from_corners(Vec2::ZERO, window));
    [
        Rect::new(0.0, 0.0, window.x, inner.min.y),
        Rect::new(0.0, inner.max.y, window.x, window.y),
        Rect::new(0.0, inner.min.y, inner.min.x, inner.max.y),
        Rect::new(inner.max.x, inner.min.y, window.x, inner.max.y),
    ]
    .into_iter()
    .filter(|shade| shade.width() > 0.0 && shade.height() > 0.0)
    .collect()
}

/// How far the pointer is turned, clockwise, to point from the bubble at the frame.
pub(crate) const fn turn(side: Side) -> f32 {
    match side {
        Side::Below | Side::Middle => 0.0,
        Side::East => 270.0,
        Side::Above => 180.0,
        Side::West => 90.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 720.0);

    fn inside(place: &Place) -> bool {
        place.left >= MARGIN - 0.01 && place.left + BUBBLE <= WINDOW.x - MARGIN + 0.01
    }

    #[test]
    fn a_callout_without_a_target_stands_in_the_middle_under_one_shade() {
        let place = place(None, WINDOW);
        assert_eq!((place.side, place.frame, place.pointer), (Side::Middle, None, None), "bare");
        assert!((place.left + BUBBLE / 2.0 - WINDOW.x / 2.0).abs() < 0.01, "centred");
        assert_eq!(shades(None, WINDOW), vec![Rect::from_corners(Vec2::ZERO, WINDOW)], "all dark");
    }

    #[test]
    fn the_bubble_goes_where_there_is_room_and_stays_inside_the_window() {
        // A counter in the top bar: below it.
        let counter = place(Some(Rect::new(1100.0, 10.0, 1260.0, 50.0)), WINDOW);
        assert_eq!(counter.side, Side::Below, "below the top bar");
        assert_eq!(counter.top, Some(50.0 + AROUND + GAP), "26 px from the frame");
        assert!(inside(&counter), "pushed back into the window: {counter:?}");
        // The buttons below the habitat: above them, standing on its bottom edge.
        let controls = place(Some(Rect::new(100.0, 620.0, 400.0, 700.0)), WINDOW);
        assert_eq!((controls.side, controls.top), (Side::Above, None), "above the bottom bar");
        assert_eq!(controls.bottom, Some(WINDOW.y - (620.0 - AROUND) + GAP), "from the bottom");
        // A nursery as high as the habitat, at the west edge: east of it.
        let nursery = place(Some(Rect::new(30.0, 100.0, 130.0, 600.0)), WINDOW);
        assert_eq!(nursery.side, Side::East, "beside a tall frame");
        assert!((nursery.left - (130.0 + AROUND + GAP)).abs() < 0.01, "east of it");
        // A sidebar that fills the east edge: west of it.
        let sidebar = place(Some(Rect::new(880.0, 0.0, 1280.0, 720.0)), WINDOW);
        assert_eq!(sidebar.side, Side::West, "west of the sidebar");
        assert!((sidebar.left + BUBBLE + GAP - (880.0 - AROUND)).abs() < 0.01, "26 px west");
        // Something that fills the window: over it.
        let all = place(Some(Rect::from_corners(Vec2::ZERO, WINDOW)), WINDOW);
        assert_eq!((all.side, all.pointer), (Side::Middle, None), "no room: in the middle");
        for place in [counter, controls, nursery, sidebar, all] {
            assert!(inside(&place), "{place:?}");
        }
    }

    #[test]
    fn the_pointer_stands_between_bubble_and_frame_and_points_at_the_frame() {
        let below = place(Some(Rect::new(600.0, 10.0, 700.0, 50.0)), WINDOW);
        let tip = below.pointer.expect("a pointer");
        let frame = below.frame.expect("a frame");
        assert!(tip.y > frame.max.y && tip.y < below.top.expect("top") + 1.0, "between: {tip}");
        assert!((tip.x - 650.0).abs() < 0.01, "under the middle of the frame");
        assert!(turn(Side::Below).abs() < f32::EPSILON, "the picture points north as drawn");
        let turns = [Side::Above, Side::East, Side::West].map(turn);
        assert_eq!(turns, [180.0, 270.0, 90.0], "turned clockwise towards the frame");
    }

    #[test]
    fn the_shade_leaves_exactly_the_frame_clear() {
        let frame = Rect::new(100.0, 200.0, 300.0, 400.0);
        let shades = shades(Some(frame), WINDOW);
        assert_eq!(shades.len(), 4, "four rectangles");
        let area: f32 = shades.iter().map(|shade| shade.width() * shade.height()).sum();
        let clear = frame.width() * frame.height();
        let whole = WINDOW.x * WINDOW.y;
        assert!((area + clear - whole).abs() < 1.0, "everything else is dark");
        assert!(shades.iter().all(|shade| shade.intersect(frame).is_empty()), "none covers it");
        // A frame at the edge of the window needs fewer.
        let edge = super::shades(Some(Rect::new(-6.0, 0.0, 200.0, 720.0)), WINDOW);
        assert_eq!(edge.len(), 1, "only east of it: {edge:?}");
    }
}
