//! Habitats: the world one generation lives in.
//!
//! A [`Habitat`] has outer bounds, a *nursery* where Evolies are born, a
//! *refuge* that shelters them from the cull, and solid *barriers* in between.

mod presets;

use domain_math::{Rect, Vec2};
use domain_prng::Prng;
pub use presets::HabitatId;

/// Geometry of one habitat. All coordinates are habitat units.
#[derive(Debug, Clone, PartialEq)]
pub struct Habitat {
    bounds: Rect,
    nursery: Rect,
    refuge: Rect,
    barriers: Vec<Rect>,
}

impl Habitat {
    #[must_use]
    pub const fn new(bounds: Rect, nursery: Rect, refuge: Rect, barriers: Vec<Rect>) -> Self {
        Self { bounds, nursery, refuge, barriers }
    }

    #[must_use]
    pub const fn bounds(&self) -> Rect {
        self.bounds
    }

    #[must_use]
    pub const fn nursery(&self) -> Rect {
        self.nursery
    }

    #[must_use]
    pub const fn refuge(&self) -> Rect {
        self.refuge
    }

    #[must_use]
    pub fn barriers(&self) -> &[Rect] {
        &self.barriers
    }

    /// Whether an Evoly may stand at `point`: inside the bounds, outside every barrier.
    #[must_use]
    pub fn is_passable(&self, point: Vec2) -> bool {
        self.bounds.contains(point) && !self.barriers.iter().any(|barrier| barrier.contains(point))
    }

    /// Whether `point` lies in the refuge.
    #[must_use]
    pub const fn shelters(&self, point: Vec2) -> bool {
        self.refuge.contains(point)
    }

    /// A random birth place in the nursery. This is the *environmental variance*:
    /// identical genomes start from different places and so fare differently.
    pub fn spawn_point(&self, prng: &mut Prng) -> Vec2 {
        let u = prng.unit();
        let v = prng.unit();
        self.nursery.at(u, v)
    }

    /// Moves from `from` by `delta`, sliding along whatever blocks the way.
    ///
    /// Tries the full step, then each axis alone (east-west first), else stays put.
    /// Steps must be shorter than the thinnest barrier or Evolies tunnel through.
    #[must_use]
    pub fn travel(&self, from: Vec2, delta: Vec2) -> Vec2 {
        let full = from.plus(delta);
        if self.is_passable(full) {
            return full;
        }
        let along_x = from.plus(Vec2::new(delta.x, 0.0));
        if self.is_passable(along_x) {
            return along_x;
        }
        let along_y = from.plus(Vec2::new(0.0, delta.y));
        if self.is_passable(along_y) { along_y } else { from }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corridor() -> Habitat {
        Habitat::new(
            Rect::new(Vec2::ZERO, Vec2::new(100.0, 50.0)),
            Rect::new(Vec2::new(5.0, 5.0), Vec2::new(15.0, 45.0)),
            Rect::new(Vec2::new(85.0, 5.0), Vec2::new(95.0, 45.0)),
            vec![Rect::new(Vec2::new(45.0, 0.0), Vec2::new(55.0, 30.0))],
        )
    }

    #[test]
    fn passable_excludes_barriers_and_outside() {
        let habitat = corridor();
        assert!(habitat.is_passable(Vec2::new(20.0, 20.0)), "open ground");
        assert!(!habitat.is_passable(Vec2::new(50.0, 10.0)), "inside the barrier");
        assert!(habitat.is_passable(Vec2::new(50.0, 40.0)), "the gap above the barrier");
        assert!(!habitat.is_passable(Vec2::new(-1.0, 10.0)), "outside the bounds");
    }

    #[test]
    fn shelters_only_inside_refuge() {
        let habitat = corridor();
        assert!(habitat.shelters(Vec2::new(90.0, 20.0)), "inside the refuge");
        assert!(!habitat.shelters(Vec2::new(10.0, 20.0)), "the nursery is not the refuge");
    }

    #[test]
    fn spawn_points_lie_in_the_nursery_and_vary() {
        let habitat = corridor();
        let mut prng = Prng::from_seed(1);
        let points: Vec<Vec2> = (0..200).map(|_| habitat.spawn_point(&mut prng)).collect();
        assert!(points.iter().all(|p| habitat.nursery().contains(*p)), "all births in the nursery");
        assert!(points.windows(2).any(|pair| pair[0] != pair[1]), "birth places vary");
    }

    #[test]
    fn travel_moves_freely_on_open_ground() {
        let habitat = corridor();
        assert_eq!(
            habitat.travel(Vec2::new(20.0, 20.0), Vec2::new(3.0, -2.0)),
            Vec2::new(23.0, 18.0),
            "free step"
        );
    }

    #[test]
    fn travel_slides_along_a_barrier() {
        let habitat = corridor();
        // Heading north-east into the barrier's west face: east is blocked, north still works.
        assert_eq!(
            habitat.travel(Vec2::new(44.0, 10.0), Vec2::new(3.0, 2.0)),
            Vec2::new(44.0, 12.0),
            "slides north"
        );
    }

    #[test]
    fn travel_stops_at_the_bounds() {
        let habitat = corridor();
        assert_eq!(
            habitat.travel(Vec2::new(1.0, 20.0), Vec2::new(-3.0, 0.0)),
            Vec2::new(1.0, 20.0),
            "blocked by the edge"
        );
        assert_eq!(
            habitat.travel(Vec2::new(1.0, 20.0), Vec2::new(-3.0, 2.0)),
            Vec2::new(1.0, 22.0),
            "slides along the edge"
        );
    }
}
