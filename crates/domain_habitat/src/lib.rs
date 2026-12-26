//! Habitats: the world one generation lives in.
//!
//! A [`Habitat`] has outer bounds, a *nursery* where Evolies are born, a
//! *refuge* that shelters them from the cull, solid *barriers* and slowing
//! *impediments* in between. Built-in ones come from [`HabitatId`]; custom ones
//! are assembled by the habitat creator and checked with [`Habitat::validate`].

mod corridor;
mod draft;
mod maze;
mod presets;

pub use corridor::{Turn, corridor, lessons};
use domain_math::{Rect, Vec2};
use domain_prng::Prng;
pub use draft::{
    HabitatDraft, MIN_PIECE_SIDE, PieceId, PieceKind, STANDARD_HEIGHT, STANDARD_WIDTH,
};
pub use maze::{minotaur, minotaur_lessons};
pub use presets::{HabitatId, Level};
use serde::{Deserialize, Serialize};

/// Share of its pace an Evoly keeps while crossing an impediment.
pub const IMPEDIMENT_PACE: f32 = 0.35;
/// How long an Evoly lasts in tar pits, in seconds of its life: after that it is dead.
/// The time adds up over the whole life; leaving a tar pit does not undo it.
pub const TAR_PIT_SECONDS: u32 = 2;
/// Thinnest allowed barrier. Must stay above the longest possible step, or Evolies tunnel.
pub const MIN_BARRIER_THICKNESS: f32 = 40.0;
/// Smallest allowed side of the nursery and the refuge.
pub const MIN_ZONE_SIDE: f32 = 40.0;

/// Why a habitat cannot be used for an experiment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HabitatFlaw {
    /// The nursery or the refuge reaches outside the bounds.
    ZoneOutsideBounds,
    /// The nursery or the refuge is smaller than [`MIN_ZONE_SIDE`].
    ZoneTooSmall,
    /// Nursery and refuge overlap: Evolies would be born saved.
    ZonesOverlap,
    /// A barrier covers the centre of the nursery or the refuge.
    ZoneWalledIn,
    /// A barrier is thinner than [`MIN_BARRIER_THICKNESS`].
    BarrierTooThin,
}

/// Geometry of one habitat. All coordinates are habitat units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Habitat {
    bounds: Rect,
    nursery: Rect,
    refuge: Rect,
    barriers: Vec<Rect>,
    #[serde(default)]
    impediments: Vec<Rect>,
    /// Impediments that also kill: see [`TAR_PIT_SECONDS`].
    #[serde(default)]
    tar_pits: Vec<Rect>,
}

const fn overlap(a: Rect, b: Rect) -> bool {
    a.min().x < b.max().x && b.min().x < a.max().x && a.min().y < b.max().y && b.min().y < a.max().y
}

impl Habitat {
    #[must_use]
    pub const fn new(
        bounds: Rect,
        nursery: Rect,
        refuge: Rect,
        barriers: Vec<Rect>,
        impediments: Vec<Rect>,
    ) -> Self {
        Self { bounds, nursery, refuge, barriers, impediments, tar_pits: Vec::new() }
    }

    /// The same habitat with these tar pits instead of the ones it had.
    #[must_use]
    pub fn with_tar_pits(self, tar_pits: Vec<Rect>) -> Self {
        Self { tar_pits, ..self }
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

    #[must_use]
    pub fn impediments(&self) -> &[Rect] {
        &self.impediments
    }

    #[must_use]
    pub fn tar_pits(&self) -> &[Rect] {
        &self.tar_pits
    }

    /// Checks the rules every habitat must meet, reporting the first one broken.
    ///
    /// # Errors
    /// The [`HabitatFlaw`] that makes this habitat unusable.
    pub fn validate(&self) -> Result<(), HabitatFlaw> {
        for zone in [self.nursery, self.refuge] {
            if !(self.bounds.contains(zone.min()) && self.bounds.contains(zone.max())) {
                return Err(HabitatFlaw::ZoneOutsideBounds);
            }
            if zone.width() < MIN_ZONE_SIDE || zone.height() < MIN_ZONE_SIDE {
                return Err(HabitatFlaw::ZoneTooSmall);
            }
            if !self.is_passable(zone.center()) {
                return Err(HabitatFlaw::ZoneWalledIn);
            }
        }
        if overlap(self.nursery, self.refuge) {
            return Err(HabitatFlaw::ZonesOverlap);
        }
        if self
            .barriers
            .iter()
            .any(|b| b.width() < MIN_BARRIER_THICKNESS || b.height() < MIN_BARRIER_THICKNESS)
        {
            return Err(HabitatFlaw::BarrierTooThin);
        }
        Ok(())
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

    /// Whether `point` lies in an impediment or in a tar pit: both slow.
    #[must_use]
    pub fn impedes(&self, point: Vec2) -> bool {
        self.impediments.iter().any(|impediment| impediment.contains(point)) || self.harms(point)
    }

    /// Whether `point` lies in a tar pit.
    #[must_use]
    pub fn harms(&self, point: Vec2) -> bool {
        self.tar_pits.iter().any(|pit| pit.contains(point))
    }

    /// Share of its pace an Evoly keeps at `point`: [`IMPEDIMENT_PACE`] inside an impediment, else `1.0`.
    #[must_use]
    pub fn pace_factor(&self, point: Vec2) -> f32 {
        if self.impedes(point) { IMPEDIMENT_PACE } else { 1.0 }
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

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
    }

    /// 400 x 200 corridor: nursery west, refuge east, a wall with a gap in the north, a bog behind it.
    fn corridor() -> Habitat {
        Habitat::new(
            rect(0.0, 0.0, 400.0, 200.0),
            rect(10.0, 10.0, 60.0, 190.0),
            rect(340.0, 10.0, 390.0, 190.0),
            vec![rect(180.0, 0.0, 220.0, 120.0)],
            vec![rect(240.0, 0.0, 300.0, 200.0)],
        )
    }

    fn with_zones(nursery: Rect, refuge: Rect, barriers: Vec<Rect>) -> Habitat {
        Habitat::new(rect(0.0, 0.0, 400.0, 200.0), nursery, refuge, barriers, Vec::new())
    }

    #[test]
    fn passable_excludes_barriers_and_outside() {
        let habitat = corridor();
        assert!(habitat.is_passable(Vec2::new(100.0, 100.0)), "open ground");
        assert!(!habitat.is_passable(Vec2::new(200.0, 50.0)), "inside the barrier");
        assert!(habitat.is_passable(Vec2::new(200.0, 150.0)), "the gap above the barrier");
        assert!(!habitat.is_passable(Vec2::new(-1.0, 50.0)), "outside the bounds");
        assert!(
            habitat.is_passable(Vec2::new(270.0, 50.0)),
            "an impediment slows but does not block"
        );
    }

    #[test]
    fn shelters_only_inside_refuge() {
        let habitat = corridor();
        assert!(habitat.shelters(Vec2::new(360.0, 100.0)), "inside the refuge");
        assert!(!habitat.shelters(Vec2::new(30.0, 100.0)), "the nursery is not the refuge");
    }

    #[test]
    fn a_tar_pit_slows_like_an_impediment_and_harms_only_inside() {
        let pit = Rect::new(Vec2::new(100.0, 0.0), Vec2::new(140.0, 200.0));
        let habitat = corridor().with_tar_pits(vec![pit]);
        assert_eq!(habitat.tar_pits(), [pit], "the tar pit is part of the habitat");
        let (inside, outside) = (Vec2::new(120.0, 100.0), Vec2::new(60.0, 100.0));
        assert!(habitat.harms(inside) && habitat.impedes(inside), "it harms and it slows");
        assert!((habitat.pace_factor(inside) - IMPEDIMENT_PACE).abs() < 1e-6, "as an impediment");
        assert!(!habitat.harms(outside) && !habitat.impedes(outside), "open ground does neither");
        assert!(!habitat.harms(Vec2::new(270.0, 100.0)), "a plain impediment only slows");
        assert!(habitat.is_passable(inside), "and it does not block");
        assert!(corridor().tar_pits().is_empty(), "a habitat has none unless given some");
    }

    #[test]
    fn impediments_slow_only_inside() {
        let habitat = corridor();
        assert!(habitat.impedes(Vec2::new(270.0, 100.0)), "inside the bog");
        assert!(!habitat.impedes(Vec2::new(100.0, 100.0)), "open ground");
        assert!(
            (habitat.pace_factor(Vec2::new(270.0, 100.0)) - IMPEDIMENT_PACE).abs() < 1e-6,
            "slowed pace"
        );
        assert!((habitat.pace_factor(Vec2::new(100.0, 100.0)) - 1.0).abs() < 1e-6, "full pace");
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
        let from = Vec2::new(100.0, 100.0);
        assert_eq!(
            corridor().travel(from, Vec2::new(3.0, -2.0)),
            Vec2::new(103.0, 98.0),
            "free step"
        );
    }

    #[test]
    fn travel_slides_along_a_barrier() {
        // Heading north-east into the barrier's west face: east is blocked, north still works.
        let from = Vec2::new(178.0, 50.0);
        assert_eq!(
            corridor().travel(from, Vec2::new(4.0, 2.0)),
            Vec2::new(178.0, 52.0),
            "slides north"
        );
    }

    #[test]
    fn travel_stops_at_the_bounds() {
        let habitat = corridor();
        let from = Vec2::new(1.0, 100.0);
        assert_eq!(habitat.travel(from, Vec2::new(-3.0, 0.0)), from, "blocked by the edge");
        assert_eq!(
            habitat.travel(from, Vec2::new(-3.0, 2.0)),
            Vec2::new(1.0, 102.0),
            "slides along the edge"
        );
    }

    #[test]
    fn a_well_formed_habitat_validates() {
        assert_eq!(corridor().validate(), Ok(()), "the corridor is fine");
    }

    #[test]
    fn validation_names_the_flaw() {
        let nursery = rect(10.0, 10.0, 60.0, 190.0);
        let refuge = rect(340.0, 10.0, 390.0, 190.0);
        let check = |habitat: Habitat| habitat.validate();
        assert_eq!(
            check(with_zones(nursery, rect(340.0, 10.0, 450.0, 190.0), Vec::new())),
            Err(HabitatFlaw::ZoneOutsideBounds),
            "refuge sticks out"
        );
        assert_eq!(
            check(with_zones(rect(10.0, 10.0, 30.0, 190.0), refuge, Vec::new())),
            Err(HabitatFlaw::ZoneTooSmall),
            "nursery only 20 wide"
        );
        assert_eq!(
            check(with_zones(nursery, rect(40.0, 10.0, 120.0, 190.0), Vec::new())),
            Err(HabitatFlaw::ZonesOverlap),
            "refuge overlaps the nursery"
        );
        assert_eq!(
            check(with_zones(nursery, refuge, vec![rect(0.0, 50.0, 100.0, 150.0)])),
            Err(HabitatFlaw::ZoneWalledIn),
            "a barrier covers the nursery centre"
        );
        assert_eq!(
            check(with_zones(nursery, refuge, vec![rect(200.0, 0.0, 210.0, 100.0)])),
            Err(HabitatFlaw::BarrierTooThin),
            "a 10-wide barrier can be tunnelled"
        );
    }

    #[test]
    fn a_save_without_impediments_still_loads() {
        let json = r#"{"bounds":{"min":{"x":0.0,"y":0.0},"max":{"x":400.0,"y":200.0}},
            "nursery":{"min":{"x":10.0,"y":10.0},"max":{"x":60.0,"y":190.0}},
            "refuge":{"min":{"x":340.0,"y":10.0},"max":{"x":390.0,"y":190.0}},"barriers":[]}"#;
        let habitat: Habitat = serde_json::from_str(json).unwrap();
        assert!(habitat.impediments().is_empty(), "missing field defaults to no impediments");
        let round_trip: Habitat =
            serde_json::from_str(&serde_json::to_string(&corridor()).unwrap()).unwrap();
        assert_eq!(round_trip, corridor(), "round trip");
    }
}
