//! Deterministic 2D math kernel shared by the domain crates.
//!
//! Only IEEE-754 basic operations are used (`+ - * /`, comparisons, `mul_add`),
//! never `libm` transcendentals, so the same inputs give bit-identical results
//! on macOS and Windows. Types deliberately have no operator overloads: named
//! methods keep `clippy::arithmetic_side_effects` meaningful.

use serde::{Deserialize, Serialize};

/// A point or displacement in habitat units. `+x` is east, `+y` is north.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self::new(0.0, 0.0);

    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    #[must_use]
    pub const fn scaled(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }
}

/// An axis-aligned rectangle, edges inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    min: Vec2,
    max: Vec2,
}

impl Rect {
    /// Builds the rectangle spanned by two opposite corners, in any order.
    #[must_use]
    pub const fn new(a: Vec2, b: Vec2) -> Self {
        Self {
            min: Vec2::new(a.x.min(b.x), a.y.min(b.y)),
            max: Vec2::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }

    #[must_use]
    pub const fn min(self) -> Vec2 {
        self.min
    }

    #[must_use]
    pub const fn max(self) -> Vec2 {
        self.max
    }

    #[must_use]
    pub const fn width(self) -> f32 {
        self.max.x - self.min.x
    }

    #[must_use]
    pub const fn height(self) -> f32 {
        self.max.y - self.min.y
    }

    #[must_use]
    pub const fn center(self) -> Vec2 {
        self.at(0.5, 0.5)
    }

    #[must_use]
    pub const fn contains(self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }

    /// The point at fraction `(u, v)` of the rectangle; `(0, 0)` is `min`, `(1, 1)` is `max`.
    #[must_use]
    pub const fn at(self, u: f32, v: f32) -> Vec2 {
        Vec2::new(self.width().mul_add(u, self.min.x), self.height().mul_add(v, self.min.y))
    }
}

/// `numerator / denominator` as `f32`; `0.0` when the denominator is zero.
#[must_use]
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "the single integer-to-float door: counts and ticks stay far below 2^24, where f32 is exact"
)]
pub const fn ratio(numerator: u32, denominator: u32) -> f32 {
    if denominator == 0 { 0.0 } else { numerator as f32 / denominator as f32 }
}

/// A collection length as `u32`, saturating (populations never get near the limit).
#[must_use]
pub fn count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn vec2_plus_and_scaled() {
        let v = Vec2::new(1.0, -2.0).plus(Vec2::new(0.5, 0.5)).scaled(2.0);
        assert!(close(v.x, 3.0) && close(v.y, -3.0), "unexpected vector {v:?}");
    }

    #[test]
    fn rect_normalises_corner_order() {
        let rect = Rect::new(Vec2::new(10.0, 8.0), Vec2::new(2.0, 4.0));
        assert_eq!(rect.min(), Vec2::new(2.0, 4.0), "min corner");
        assert_eq!(rect.max(), Vec2::new(10.0, 8.0), "max corner");
        assert!(close(rect.width(), 8.0) && close(rect.height(), 4.0), "size of {rect:?}");
    }

    #[test]
    fn rect_contains_is_edge_inclusive() {
        let rect = Rect::new(Vec2::ZERO, Vec2::new(4.0, 4.0));
        assert!(rect.contains(Vec2::new(0.0, 4.0)), "edge point is inside");
        assert!(rect.contains(rect.center()), "center is inside");
        assert!(!rect.contains(Vec2::new(4.1, 2.0)), "point east of the rect is outside");
        assert!(!rect.contains(Vec2::new(2.0, -0.1)), "point south of the rect is outside");
    }

    #[test]
    fn rect_at_interpolates() {
        let rect = Rect::new(Vec2::new(10.0, 20.0), Vec2::new(20.0, 40.0));
        let p = rect.at(0.25, 1.0);
        assert!(close(p.x, 12.5) && close(p.y, 40.0), "unexpected point {p:?}");
    }

    #[test]
    fn ratio_handles_zero_denominator() {
        assert!(close(ratio(1, 4), 0.25), "1/4");
        assert!(close(ratio(7, 0), 0.0), "division by zero yields 0");
    }

    #[test]
    fn count_converts_len() {
        assert_eq!(count(3), 3, "small length");
    }
}
