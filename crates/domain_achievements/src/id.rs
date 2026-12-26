//! The achievements there are, by name.

use domain_habitat::HabitatId;
use serde::{Deserialize, Serialize};

/// Identifies one achievement. The stored form is the *position* of the variant: append
/// new ones at the end, never reorder and never rename.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AchievementId {
    /// Finish the first generation.
    Abiogenesis,
    /// An Evoly reaches the refuge for the first time.
    FirstRefuge,
    /// A generation ends with no survivor at all.
    MassExtinction,
    /// Fewer than 5 % survive, but the lineage goes on.
    Bottleneck,
    /// Recover from a bottleneck or extinction to total adaptation.
    LazarusTaxon,
    /// Every Evoly of a generation reaches the refuge.
    TotalAdaptation,
    /// Ten perfect generations in a row.
    Stasis,
    /// Total adaptation within 25 generations.
    Punctuated,
    /// Simulate 100 generations.
    Century,
    /// Simulate 1 000 generations.
    Millennium,
    /// Simulate 10 000 generations.
    DeepTime,
    /// 100 000 Evolies died along the way.
    Hecatomb,
    /// Simulate 100 000 generations.
    Eon,
    /// Simulate 1 000 000 generations.
    Supereon,
    /// 1 000 000 Evolies died along the way.
    Megadeath,
    /// 10 000 000 Evolies died along the way.
    GreatDying,
    /// A survivor carries 16 motor genes, in an experiment whose first survivors had fewer.
    CValueParadox,
    /// Tar pits kill more Evolies in a generation than anything else, and at least 20.
    TarPit,
    /// The player has built and saved a habitat.
    NicheConstruction,
    /// Total adaptation in 10 different experiments.
    AdaptiveRadiation,
    /// Total adaptation in 100 different experiments.
    CambrianExplosion,
    /// One hour of simulating without a pause.
    LongTermExperiment,
    /// Every other achievement is unlocked.
    TreeOfLife,
    /// This built-in habitat is mastered: a full population got home completely.
    Mastered(HabitatId),
    /// Every built-in habitat is mastered.
    Cosmopolitan,
    /// The opening is behind the player: every step of it is open.
    Ontogeny,
    /// A habitat of the hardest level, Deadly, is mastered.
    Extremophile,
}

impl AchievementId {
    /// Every achievement, in the order the game shows them.
    pub const ALL: [Self; 38] = [
        Self::Abiogenesis,
        Self::FirstRefuge,
        Self::MassExtinction,
        Self::Bottleneck,
        Self::LazarusTaxon,
        Self::TotalAdaptation,
        Self::Stasis,
        Self::Punctuated,
        Self::Century,
        Self::Millennium,
        Self::DeepTime,
        Self::Eon,
        Self::Supereon,
        Self::Hecatomb,
        Self::Megadeath,
        Self::GreatDying,
        Self::CValueParadox,
        Self::TarPit,
        Self::NicheConstruction,
        Self::AdaptiveRadiation,
        Self::CambrianExplosion,
        Self::LongTermExperiment,
        Self::Mastered(HabitatId::OpenPlain),
        Self::Mastered(HabitatId::TheMire),
        Self::Mastered(HabitatId::TheWall),
        Self::Mastered(HabitatId::Chicane),
        Self::Mastered(HabitatId::TheIsland),
        Self::Mastered(HabitatId::TheMaze),
        Self::Mastered(HabitatId::TarFields),
        Self::Mastered(HabitatId::TheGauntlet),
        Self::Mastered(HabitatId::TheLabyrinth),
        Self::Mastered(HabitatId::TheWarren),
        Self::Mastered(HabitatId::TheCatacombs),
        Self::Mastered(HabitatId::TheMinotaur),
        Self::Extremophile,
        Self::Cosmopolitan,
        Self::Ontogeny,
        Self::TreeOfLife,
    ];

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Abiogenesis => "Abiogenesis",
            Self::FirstRefuge => "First Refuge",
            Self::MassExtinction => "Mass Extinction",
            Self::Bottleneck => "Bottleneck",
            Self::LazarusTaxon => "Lazarus Taxon",
            Self::TotalAdaptation => "Total Adaptation",
            Self::Stasis => "Stasis",
            Self::Punctuated => "Punctuated Equilibrium",
            Self::Century => "Century",
            Self::Millennium => "Millennium",
            Self::DeepTime => "Deep Time",
            Self::Hecatomb => "Hecatomb",
            Self::Eon => "Eon",
            Self::Supereon => "Supereon",
            Self::Megadeath => "Megadeath",
            Self::GreatDying => "The Great Dying",
            Self::CValueParadox => "C-Value Paradox",
            Self::TarPit => "Tar Pit",
            Self::NicheConstruction => "Niche Construction",
            Self::AdaptiveRadiation => "Adaptive Radiation",
            Self::CambrianExplosion => "Cambrian Explosion",
            Self::LongTermExperiment => "Long-Term Experiment",
            Self::TreeOfLife => "Tree of Life",
            Self::Mastered(habitat) => habitat.name(),
            Self::Cosmopolitan => "Cosmopolitan",
            Self::Ontogeny => "Ontogeny",
            Self::Extremophile => "Extremophile",
        }
    }

    /// Whether this one belongs to the player and not to one experiment: no chronicle
    /// alone can earn it.
    #[must_use]
    pub const fn is_of_the_player(self) -> bool {
        matches!(
            self,
            Self::NicheConstruction
                | Self::AdaptiveRadiation
                | Self::CambrianExplosion
                | Self::LongTermExperiment
                | Self::TreeOfLife
                | Self::Mastered(_)
                | Self::Cosmopolitan
                | Self::Ontogeny
                | Self::Extremophile
        )
    }
}
