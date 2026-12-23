//! Built-in habitats, ordered by difficulty.

use domain_math::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::{Habitat, STANDARD_HEIGHT as HEIGHT, STANDARD_WIDTH as WIDTH};

/// Identifies a built-in habitat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HabitatId {
    /// No barriers: any eastward drift reaches the refuge.
    OpenPlain,
    /// A wide impediment with a fast lane in the south: straight through is slow, around is quick.
    TheMire,
    /// One wall with a gap in the south: needs a detour, i.e. two motor genes.
    TheWall,
    /// Two staggered walls: needs a north-then-south weave.
    Chicane,
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
}

impl HabitatId {
    pub const ALL: [Self; 4] = [Self::OpenPlain, Self::TheMire, Self::TheWall, Self::Chicane];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::OpenPlain => "Open Plain",
            Self::TheMire => "The Mire",
            Self::TheWall => "The Wall",
            Self::Chicane => "Chicane",
        }
    }

    /// The CLI spelling: lower-case, dash-separated.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::OpenPlain => "open-plain",
            Self::TheMire => "the-mire",
            Self::TheWall => "the-wall",
            Self::Chicane => "chicane",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.slug() == slug)
    }

    /// The habitat after this one in [`Self::ALL`], wrapping around.
    #[must_use]
    pub fn next(self) -> Self {
        let position = Self::ALL.iter().position(|id| *id == self).unwrap_or(0);
        Self::ALL.into_iter().cycle().nth(position.saturating_add(1)).unwrap_or(self)
    }

    #[must_use]
    pub fn build(self) -> Habitat {
        let bounds = rect(0.0, 0.0, WIDTH, HEIGHT);
        let nursery = rect(40.0, 100.0, 200.0, 800.0);
        // The refuge reaches the east edge: an Evoly that keeps running east ends up
        // inside it. A free-standing refuge (must stop in time) is a later, harder habitat.
        let refuge = rect(1400.0, 100.0, WIDTH, 800.0);
        let barriers = match self {
            Self::OpenPlain | Self::TheMire => Vec::new(),
            Self::TheWall => vec![rect(780.0, 200.0, 820.0, HEIGHT)],
            Self::Chicane => {
                vec![rect(520.0, 0.0, 560.0, 650.0), rect(1040.0, 250.0, 1080.0, HEIGHT)]
            }
        };
        let impediments = match self {
            Self::TheMire => vec![rect(500.0, 250.0, 1100.0, HEIGHT)],
            Self::OpenPlain | Self::TheWall | Self::Chicane => Vec::new(),
        };
        Habitat::new(bounds, nursery, refuge, barriers, impediments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_passes_validation() {
        for id in HabitatId::ALL {
            assert_eq!(id.build().validate(), Ok(()), "{} must be a valid habitat", id.name());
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
    fn next_cycles_through_all_presets() {
        let mut seen = vec![HabitatId::OpenPlain];
        while seen.len() < HabitatId::ALL.len() {
            seen.push(seen[seen.len() - 1].next());
        }
        assert_eq!(seen, HabitatId::ALL.to_vec(), "next walks ALL in order");
        assert_eq!(HabitatId::Chicane.next(), HabitatId::OpenPlain, "and wraps around");
    }

    #[test]
    fn presets_have_the_documented_features() {
        assert!(HabitatId::OpenPlain.build().barriers().is_empty(), "open plain is open");
        assert_eq!(HabitatId::Chicane.build().barriers().len(), 2, "chicane has two walls");
        assert_eq!(HabitatId::TheMire.build().impediments().len(), 1, "the mire has its bog");
        assert!(HabitatId::TheWall.build().impediments().is_empty(), "the wall has no impediment");
    }
}
