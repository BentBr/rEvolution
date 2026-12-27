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
    /// The player has shared a habitat with the players of the store. Only with a store.
    Panspermia,
    /// A habitat somebody else built is mastered. Only with a store.
    InvasiveSpecies,
}

impl AchievementId {
    /// Every achievement, in the order the game shows them.
    pub const ALL: [Self; 40] = [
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
        Self::Panspermia,
        Self::InvasiveSpecies,
        Self::TreeOfLife,
    ];

    /// The name a store knows this achievement by: capitals, digits and underscores.
    ///
    /// It is what the store keeps for a player, so it never changes - not when the
    /// title does, and not when the achievement moves in the list.
    #[must_use]
    pub const fn api_name(self) -> &'static str {
        match self {
            Self::Abiogenesis => "ABIOGENESIS",
            Self::FirstRefuge => "FIRST_REFUGE",
            Self::MassExtinction => "MASS_EXTINCTION",
            Self::Bottleneck => "BOTTLENECK",
            Self::LazarusTaxon => "LAZARUS_TAXON",
            Self::TotalAdaptation => "TOTAL_ADAPTATION",
            Self::Stasis => "STASIS",
            Self::Punctuated => "PUNCTUATED_EQUILIBRIUM",
            Self::Century => "CENTURY",
            Self::Millennium => "MILLENNIUM",
            Self::DeepTime => "DEEP_TIME",
            Self::Eon => "EON",
            Self::Supereon => "SUPEREON",
            Self::Hecatomb => "HECATOMB",
            Self::Megadeath => "MEGADEATH",
            Self::GreatDying => "GREAT_DYING",
            Self::CValueParadox => "C_VALUE_PARADOX",
            Self::TarPit => "TAR_PIT",
            Self::NicheConstruction => "NICHE_CONSTRUCTION",
            Self::AdaptiveRadiation => "ADAPTIVE_RADIATION",
            Self::CambrianExplosion => "CAMBRIAN_EXPLOSION",
            Self::LongTermExperiment => "LONG_TERM_EXPERIMENT",
            Self::Mastered(HabitatId::OpenPlain) => "MASTERED_OPEN_PLAIN",
            Self::Mastered(HabitatId::TheMire) => "MASTERED_THE_MIRE",
            Self::Mastered(HabitatId::TheWall) => "MASTERED_THE_WALL",
            Self::Mastered(HabitatId::Chicane) => "MASTERED_CHICANE",
            Self::Mastered(HabitatId::TheIsland) => "MASTERED_THE_ISLAND",
            Self::Mastered(HabitatId::TheMaze) => "MASTERED_THE_MAZE",
            Self::Mastered(HabitatId::TarFields) => "MASTERED_TAR_FIELDS",
            Self::Mastered(HabitatId::TheGauntlet) => "MASTERED_THE_GAUNTLET",
            Self::Mastered(HabitatId::TheLabyrinth) => "MASTERED_THE_LABYRINTH",
            Self::Mastered(HabitatId::TheWarren) => "MASTERED_THE_WARREN",
            Self::Mastered(HabitatId::TheCatacombs) => "MASTERED_THE_CATACOMBS",
            Self::Mastered(HabitatId::TheMinotaur) => "MASTERED_THE_MINOTAUR",
            Self::Extremophile => "EXTREMOPHILE",
            Self::Cosmopolitan => "COSMOPOLITAN",
            Self::Ontogeny => "ONTOGENY",
            Self::Panspermia => "PANSPERMIA",
            Self::InvasiveSpecies => "INVASIVE_SPECIES",
            Self::TreeOfLife => "TREE_OF_LIFE",
        }
    }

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
            Self::Panspermia => "Panspermia",
            Self::InvasiveSpecies => "Invasive Species",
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
                | Self::Panspermia
                | Self::InvasiveSpecies
        )
    }

    /// Whether this one exists only where the game runs in a store that carries
    /// habitats from player to player. Without one it is not shown, not counted and
    /// not asked for.
    #[must_use]
    pub const fn needs_store(self) -> bool {
        matches!(self, Self::Panspermia | Self::InvasiveSpecies)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn the_names_for_a_store_are_fixed_and_no_two_are_alike() {
        // What a store keeps for a player: a name changed here is an achievement lost
        // there. New achievements get new names; these stay as they are.
        let pinned = [
            "ABIOGENESIS",
            "FIRST_REFUGE",
            "MASS_EXTINCTION",
            "BOTTLENECK",
            "LAZARUS_TAXON",
            "TOTAL_ADAPTATION",
            "STASIS",
            "PUNCTUATED_EQUILIBRIUM",
            "CENTURY",
            "MILLENNIUM",
            "DEEP_TIME",
            "EON",
            "SUPEREON",
            "HECATOMB",
            "MEGADEATH",
            "GREAT_DYING",
            "C_VALUE_PARADOX",
            "TAR_PIT",
            "NICHE_CONSTRUCTION",
            "ADAPTIVE_RADIATION",
            "CAMBRIAN_EXPLOSION",
            "LONG_TERM_EXPERIMENT",
            "MASTERED_OPEN_PLAIN",
            "MASTERED_THE_MIRE",
            "MASTERED_THE_WALL",
            "MASTERED_CHICANE",
            "MASTERED_THE_ISLAND",
            "MASTERED_THE_MAZE",
            "MASTERED_TAR_FIELDS",
            "MASTERED_THE_GAUNTLET",
            "MASTERED_THE_LABYRINTH",
            "MASTERED_THE_WARREN",
            "MASTERED_THE_CATACOMBS",
            "MASTERED_THE_MINOTAUR",
            "EXTREMOPHILE",
            "COSMOPOLITAN",
            "ONTOGENY",
            "PANSPERMIA",
            "INVASIVE_SPECIES",
            "TREE_OF_LIFE",
        ];
        let names: Vec<&str> =
            AchievementId::ALL.into_iter().map(AchievementId::api_name).collect();
        assert_eq!(names, pinned, "the names a store knows the achievements by");
        let distinct: BTreeSet<&str> = names.iter().copied().collect();
        assert_eq!(distinct.len(), names.len(), "no two achievements share a name");
        for name in names {
            let plain = name.chars().all(|sign| sign.is_ascii_uppercase() || sign == '_');
            assert!(plain && !name.is_empty(), "{name:?} is capitals and underscores");
        }
    }
}
