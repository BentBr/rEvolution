//! Which way an Evoly faces, and how fast it turns there.

use std::f32::consts::{PI, TAU};

use domain_math::Vec2 as Point;

/// Below this net thrust an Evoly rests and keeps facing where it faced.
const REST: f32 = 0.1;

/// The direction `thrust` points in, in radians counter-clockwise from east.
/// `None` while resting: there is no direction to face.
pub(crate) fn facing(thrust: Point) -> Option<f32> {
    let strength = thrust.x.hypot(thrust.y);
    (strength >= REST).then(|| thrust.y.atan2(thrust.x))
}

/// How far an Evoly turns towards its new heading in a second, in radians.
const TURN_PER_SECOND: f32 = 15.0;
/// The longest step one frame is taken for: after a hitch nothing spins round at once.
const LONGEST_FRAME: f32 = 0.1;

/// How far an Evoly may turn in a frame that took `seconds`. By the time that passed,
/// not by the frame: it turns as fast on a screen of 144 Hz as on one of 60.
pub(crate) fn turn_in(seconds: f32) -> f32 {
    TURN_PER_SECOND * seconds.clamp(0.0, LONGEST_FRAME)
}

/// Turns from `current` towards `wanted` the short way round, by at most `most` radians.
pub(crate) fn turned(current: f32, wanted: f32, most: f32) -> f32 {
    let gap = (wanted - current + PI).rem_euclid(TAU) - PI;
    current + gap.clamp(-most, most)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    #[test]
    fn evolies_face_the_way_they_push() {
        assert_eq!(facing(Point::new(0.8, 0.0)), Some(0.0), "east is how the pictures are drawn");
        assert_eq!(facing(Point::new(0.0, 0.8)), Some(FRAC_PI_2), "north is a quarter turn");
        assert_eq!(facing(Point::new(0.0, -0.8)), Some(-FRAC_PI_2), "south turns the other way");
        assert_eq!(facing(Point::new(0.05, 0.05)), None, "too weak to have a direction");
        assert_eq!(facing(Point::ZERO), None, "resting");
    }

    #[test]
    fn an_evoly_turns_by_the_time_that_passed_not_by_the_frame() {
        // Bug: a fixed step per frame turned twice as fast at 120 frames a second.
        assert!((turn_in(1.0 / 60.0) - 0.25).abs() < 1e-5, "at 60 frames a second as before");
        let fast = turn_in(1.0 / 120.0) + turn_in(1.0 / 120.0);
        assert!((fast - turn_in(1.0 / 60.0)).abs() < 1e-5, "two short frames turn like one");
        assert!((turn_in(5.0) - 1.5).abs() < 1e-5, "a hitch counts as a tenth of a second");
        assert!(turn_in(-1.0).abs() < f32::EPSILON, "and time never runs backwards");
    }

    #[test]
    fn turning_takes_the_short_way() {
        assert!((turned(0.0, 1.0, 0.2) - 0.2).abs() < 1e-5, "limited per frame");
        assert!((turned(0.0, 0.1, 0.2) - 0.1).abs() < 1e-5, "stops at the goal");
        assert!(turned(3.0, -3.0, 0.2) > 3.0, "from just north of west on to the south");
    }
}
