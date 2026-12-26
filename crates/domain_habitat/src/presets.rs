//! Built-in habitats, ordered by difficulty.

use domain_math::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::corridor::{Turn, corridor};
use crate::maze::minotaur;
use crate::{Habitat, STANDARD_HEIGHT as HEIGHT, STANDARD_WIDTH as WIDTH};

/// How hard a built-in habitat is, from the easiest to the hardest. A level opens
/// when a habitat of the level below is mastered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Easy,
    Moderate,
    Medium,
    Hard,
    VeryHard,
    Ultra,
    /// Not to be got through by Evolies that were not trained for it, step by step.
    Deadly,
}

impl Level {
    pub const ALL: [Self; 7] = [
        Self::Easy,
        Self::Moderate,
        Self::Medium,
        Self::Hard,
        Self::VeryHard,
        Self::Ultra,
        Self::Deadly,
    ];

    /// The level below this one; `None` for the easiest.
    #[must_use]
    pub fn below(self) -> Option<Self> {
        let place = Self::ALL.iter().position(|level| *level == self)?;
        Self::ALL.get(place.checked_sub(1)?).copied()
    }
}

/// Identifies a built-in habitat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HabitatId {
    /// No barriers: any eastward drift reaches the refuge.
    OpenPlain,
    /// A wide impediment with a fast lane in the south: straight through is slow, around is quick.
    TheMire,
    /// One wall with a gap in the south: needs a detour, i.e. two motor genes.
    TheWall,
    /// Two staggered walls: needs a north-then-south weave.
    Chicane,
    /// A refuge that stands free in the middle: whoever runs on leaves it again.
    TheIsland,
    /// The Chicane with a third wall before the refuge: made for Evolies that know the Chicane.
    TheMaze,
    /// Tar from wall to wall, with one winding way through.
    TarFields,
    /// The Tar Fields with a third field right before the refuge: south, north, south.
    /// Made for Evolies that know the Tar Fields.
    TheGauntlet,
    /// The Maze with a fourth wall right at the refuge: made for Evolies that know the Maze.
    TheLabyrinth,
    /// A narrow corridor with three walls and a dead end before the second and the
    /// third. Random founders do not get through: it wants Evolies trained wall by wall.
    TheWarren,
    /// The Warren with a fourth wall: more turns than the genes of a founder hold.
    TheCatacombs,
    /// A real maze of twenty chambers: one way through, back west once, dead ends
    /// beside it. It wants a long life and Evolies trained wall by wall.
    TheMinotaur,
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
}

impl HabitatId {
    /// In the order the game shows them. New ones go to the end: a settings code
    /// names a built-in habitat by its place here.
    pub const ALL: [Self; 12] = [
        Self::OpenPlain,
        Self::TheMire,
        Self::TheWall,
        Self::Chicane,
        Self::TheIsland,
        Self::TheMaze,
        Self::TarFields,
        Self::TheGauntlet,
        Self::TheLabyrinth,
        Self::TheWarren,
        Self::TheCatacombs,
        Self::TheMinotaur,
    ];

    /// How hard the habitat is.
    #[must_use]
    pub const fn level(self) -> Level {
        match self {
            Self::OpenPlain | Self::TheMire => Level::Easy,
            Self::TheWall => Level::Moderate,
            Self::Chicane | Self::TheIsland => Level::Medium,
            Self::TheMaze | Self::TarFields => Level::Hard,
            Self::TheGauntlet => Level::VeryHard,
            Self::TheLabyrinth | Self::TheWarren => Level::Ultra,
            Self::TheCatacombs | Self::TheMinotaur => Level::Deadly,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::OpenPlain => "Open Plain",
            Self::TheMire => "The Mire",
            Self::TheWall => "The Wall",
            Self::Chicane => "Chicane",
            Self::TheIsland => "The Island",
            Self::TheMaze => "The Maze",
            Self::TarFields => "Tar Fields",
            Self::TheGauntlet => "The Gauntlet",
            Self::TheLabyrinth => "The Labyrinth",
            Self::TheWarren => "The Warren",
            Self::TheCatacombs => "The Catacombs",
            Self::TheMinotaur => "The Minotaur",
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
            Self::TheIsland => "the-island",
            Self::TheMaze => "the-maze",
            Self::TarFields => "tar-fields",
            Self::TheGauntlet => "the-gauntlet",
            Self::TheLabyrinth => "the-labyrinth",
            Self::TheWarren => "the-warren",
            Self::TheCatacombs => "the-catacombs",
            Self::TheMinotaur => "the-minotaur",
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
        // The corridor mazes are built wall by wall, like their training grounds.
        match self {
            Self::TheWarren => return corridor(&[Turn::PLAIN, Turn::SHUT, Turn::SHUT]),
            Self::TheCatacombs => {
                return corridor(&[Turn::PLAIN, Turn::SHUT, Turn::SHUT, Turn::SHUT]);
            }
            Self::TheMinotaur => return minotaur(),
            _ => {}
        }
        let bounds = rect(0.0, 0.0, WIDTH, HEIGHT);
        let nursery = rect(40.0, 100.0, 200.0, 800.0);
        // The refuge reaches the east edge: an Evoly that keeps running east ends up
        // inside it. Only The Island has one that stands free.
        let refuge = match self {
            Self::TheIsland => rect(1000.0, 100.0, 1300.0, 800.0),
            _ => rect(1400.0, 100.0, WIDTH, 800.0),
        };
        let barriers = match self {
            Self::TheWall => vec![rect(780.0, 200.0, 820.0, HEIGHT)],
            Self::Chicane => {
                vec![rect(520.0, 0.0, 560.0, 650.0), rect(1040.0, 250.0, 1080.0, HEIGHT)]
            }
            // The two walls of the Chicane and a third right before the refuge: south,
            // north, south. Whoever has learnt the Chicane gets as far as the last turn.
            Self::TheMaze => vec![
                rect(520.0, 0.0, 560.0, 650.0),
                rect(1040.0, 250.0, 1080.0, HEIGHT),
                rect(1280.0, 0.0, 1320.0, 400.0),
            ],
            // The Maze with a fourth wall right at the refuge: south, north, south, north.
            Self::TheLabyrinth => vec![
                rect(520.0, 0.0, 560.0, 650.0),
                rect(1040.0, 250.0, 1080.0, HEIGHT),
                rect(1280.0, 0.0, 1320.0, 400.0),
                rect(1360.0, 450.0, 1400.0, HEIGHT),
            ],
            _ => Vec::new(),
        };
        let impediments = match self {
            Self::TheMire => vec![rect(500.0, 250.0, 1100.0, HEIGHT)],
            _ => Vec::new(),
        };
        let tar_pits = match self {
            // Two fields of tar; the way leads south around the first and north
            // around the second.
            Self::TarFields => {
                vec![rect(420.0, 0.0, 640.0, 600.0), rect(1000.0, 300.0, 1200.0, HEIGHT)]
            }
            // The two fields of the Tar Fields and a third right before the refuge:
            // south, north, south.
            Self::TheGauntlet => vec![
                rect(420.0, 0.0, 640.0, 600.0),
                rect(1000.0, 300.0, 1200.0, HEIGHT),
                rect(1300.0, 0.0, 1380.0, 550.0),
            ],
            _ => Vec::new(),
        };
        Habitat::new(bounds, nursery, refuge, barriers, impediments).with_tar_pits(tar_pits)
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
        assert_eq!(HabitatId::TheMinotaur.next(), HabitatId::OpenPlain, "and wraps around");
    }

    #[test]
    fn presets_have_the_documented_features() {
        assert!(HabitatId::OpenPlain.build().barriers().is_empty(), "open plain is open");
        assert_eq!(HabitatId::Chicane.build().barriers().len(), 2, "chicane has two walls");
        assert_eq!(HabitatId::TheMire.build().impediments().len(), 1, "the mire has its bog");
        assert!(HabitatId::TheWall.build().impediments().is_empty(), "the wall has no impediment");
    }

    #[test]
    fn the_levels_are_a_ladder_without_a_missing_rung() {
        assert_eq!(Level::Easy.below(), None, "nothing is easier than easy");
        for pair in Level::ALL.windows(2) {
            assert_eq!(pair[1].below(), Some(pair[0]), "{:?} follows {:?}", pair[1], pair[0]);
            assert!(pair[0] < pair[1], "and is harder");
        }
        assert_eq!(HabitatId::OpenPlain.level(), Level::Easy, "the first habitat is an easy one");
        // A level opens through a habitat of the level below: there has to be one.
        for id in HabitatId::ALL {
            if let Some(below) = id.level().below() {
                assert!(
                    HabitatId::ALL.into_iter().any(|other| other.level() == below),
                    "{} could never be opened: no habitat of the level below",
                    id.name()
                );
            }
        }
    }

    #[test]
    fn the_harder_habitats_ask_what_their_names_say() {
        let island = HabitatId::TheIsland.build();
        assert!(
            island.refuge().max().x < island.bounds().max().x - 100.0,
            "the island stands free: east of it the water goes on"
        );
        assert!(island.barriers().is_empty(), "and nothing else is in the way");
        let maze = HabitatId::TheMaze.build();
        assert_eq!(maze.barriers().len(), 3, "three walls");
        assert_eq!(
            maze.barriers().get(..2),
            Some(HabitatId::Chicane.build().barriers()),
            "the first two are those of the Chicane: what was learnt there counts here"
        );
        let labyrinth = HabitatId::TheLabyrinth.build();
        assert_eq!(labyrinth.barriers().len(), 4, "four walls");
        assert_eq!(
            labyrinth.barriers().get(..3),
            Some(maze.barriers()),
            "the first three are those of the Maze"
        );
        let gauntlet = HabitatId::TheGauntlet.build();
        assert_eq!(gauntlet.tar_pits().len(), 3, "three fields of tar");
        assert_eq!(
            gauntlet.tar_pits().get(..2),
            Some(HabitatId::TarFields.build().tar_pits()),
            "the first two are those of the Tar Fields"
        );
        assert_eq!(HabitatId::TheGauntlet.level(), Level::VeryHard, "very hard");
        assert_eq!(HabitatId::TheLabyrinth.level(), Level::Ultra, "and ultra");
        let warren = HabitatId::TheWarren.build();
        let catacombs = HabitatId::TheCatacombs.build();
        assert_eq!(warren.barriers().len(), 7, "the corridor, three walls, two dead ends");
        assert_eq!(catacombs.barriers().len(), 9, "a fourth wall with its dead end");
        assert_eq!(
            catacombs.barriers().get(..7),
            Some(warren.barriers()),
            "the first three walls are those of the Warren"
        );
        assert_eq!(HabitatId::TheWarren.level(), Level::Ultra, "ultra");
        assert_eq!(HabitatId::TheCatacombs.level(), Level::Deadly, "and the hardest of all");
        assert_eq!(HabitatId::TheMinotaur.level(), Level::Deadly, "like the real maze");
        assert_eq!(HabitatId::TheMinotaur.build().barriers().len(), 12, "its twelve walls");
        let tar = HabitatId::TarFields.build();
        assert_eq!(tar.tar_pits().len(), 2, "two fields of tar");
        assert!(tar.barriers().is_empty(), "nothing but tar in the way");
        // No straight way east at any height: one field or the other lies across it.
        let [north, south] = tar.tar_pits() else { panic!("two fields") };
        assert!(north.max().y > south.min().y, "the fields overlap from north and south");
    }
}
