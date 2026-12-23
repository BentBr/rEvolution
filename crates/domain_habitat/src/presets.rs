//! Built-in habitats, ordered by difficulty.

use domain_math::{Rect, Vec2};

use crate::Habitat;

const WIDTH: f32 = 1600.0;
const HEIGHT: f32 = 900.0;

/// Identifies a built-in habitat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HabitatId {
    /// No barriers: any eastward drift reaches the refuge.
    OpenPlain,
    /// One wall with a gap in the south: needs a detour, i.e. two motor genes.
    TheWall,
    /// Two staggered walls: needs a north-then-south weave.
    Chicane,
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
}

impl HabitatId {
    pub const ALL: [Self; 3] = [Self::OpenPlain, Self::TheWall, Self::Chicane];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::OpenPlain => "Open Plain",
            Self::TheWall => "The Wall",
            Self::Chicane => "Chicane",
        }
    }

    /// The CLI spelling: lower-case, dash-separated.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::OpenPlain => "open-plain",
            Self::TheWall => "the-wall",
            Self::Chicane => "chicane",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.slug() == slug)
    }

    #[must_use]
    pub fn build(self) -> Habitat {
        let bounds = rect(0.0, 0.0, WIDTH, HEIGHT);
        let nursery = rect(40.0, 100.0, 200.0, 800.0);
        // The refuge reaches the east edge: an Evoly that keeps running east ends up
        // inside it. A free-standing refuge (must stop in time) is a later, harder habitat.
        let refuge = rect(1400.0, 100.0, WIDTH, 800.0);
        let barriers = match self {
            Self::OpenPlain => Vec::new(),
            Self::TheWall => vec![rect(780.0, 200.0, 820.0, HEIGHT)],
            Self::Chicane => {
                vec![rect(520.0, 0.0, 560.0, 650.0), rect(1040.0, 250.0, 1080.0, HEIGHT)]
            }
        };
        Habitat::new(bounds, nursery, refuge, barriers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_well_formed() {
        for id in HabitatId::ALL {
            let habitat = id.build();
            let bounds = habitat.bounds();
            for zone in [habitat.nursery(), habitat.refuge()] {
                assert!(
                    bounds.contains(zone.min()) && bounds.contains(zone.max()),
                    "{}: zone inside bounds",
                    id.name()
                );
                assert!(
                    habitat.is_passable(zone.center()),
                    "{}: zone centre is not walled in",
                    id.name()
                );
            }
            assert!(
                !habitat.refuge().contains(habitat.nursery().center()),
                "{}: zones are apart",
                id.name()
            );
            for barrier in habitat.barriers() {
                assert!(
                    barrier.width() >= 40.0,
                    "{}: barriers are thick enough not to tunnel",
                    id.name()
                );
            }
        }
    }

    #[test]
    fn slugs_round_trip() {
        for id in HabitatId::ALL {
            assert_eq!(HabitatId::from_slug(id.slug()), Some(id), "slug of {}", id.name());
        }
        assert_eq!(HabitatId::from_slug("atlantis"), None, "unknown slug");
    }

    #[test]
    fn open_plain_has_no_barriers() {
        assert!(HabitatId::OpenPlain.build().barriers().is_empty(), "open plain is open");
        assert_eq!(HabitatId::Chicane.build().barriers().len(), 2, "chicane has two walls");
    }
}
