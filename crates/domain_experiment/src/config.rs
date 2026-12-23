//! The settings that define an experiment.

use domain_genetics::LocusCount;
use domain_habitat::{Habitat, HabitatId, TAR_PIT_SECONDS};
use domain_selection::Reproduction;
use domain_simulation::Lifecycle;
use serde::{Deserialize, Serialize};

use crate::{STRIDE, TICKS_PER_SECOND};

/// Which habitat an experiment runs in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HabitatChoice {
    /// One of the built-in habitats.
    Preset(HabitatId),
    /// A habitat made in the habitat creator.
    Custom { name: String, habitat: Habitat },
}

impl HabitatChoice {
    #[must_use]
    pub fn build(&self) -> Habitat {
        match self {
            Self::Preset(id) => id.build(),
            Self::Custom { habitat, .. } => habitat.clone(),
        }
    }

    /// The habitat's name: the English preset name, or the name a custom habitat was saved under.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Preset(id) => id.name(),
            Self::Custom { name, .. } => name,
        }
    }
}

impl From<HabitatId> for HabitatChoice {
    fn from(id: HabitatId) -> Self {
        Self::Preset(id)
    }
}

/// How much an experiment remembers about where each Evoly comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AncestryRecord {
    /// Nothing.
    Off,
    /// A small note per Evoly: its founder, the length of its line, what changed at birth.
    #[default]
    Note,
    /// The note, and the family tree of everyone alive: every ancestor with its genome.
    /// Memory and save size grow with every change that survives.
    Tree,
}

/// Everything that defines an experiment. Same config, same evolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentConfig {
    pub seed: u64,
    pub habitat: HabitatChoice,
    /// Size of the founder population (generation 1) and of every recolonisation.
    pub founders: u32,
    /// Motor genes per genome: the Evolies' degrees of freedom.
    pub loci: LocusCount,
    /// Length of one generation in simulated seconds.
    pub lifespan_seconds: u32,
    pub reproduction: Reproduction,
    /// What is remembered about descent. It never influences the evolution itself.
    #[serde(default)]
    pub ancestry: AncestryRecord,
}

impl Default for ExperimentConfig {
    fn default() -> Self {
        Self {
            seed: 1,
            habitat: HabitatChoice::Preset(HabitatId::TheWall),
            founders: 100,
            loci: LocusCount::new(4),
            lifespan_seconds: 20,
            reproduction: Reproduction::default(),
            ancestry: AncestryRecord::default(),
        }
    }
}

impl ExperimentConfig {
    #[must_use]
    pub const fn lifecycle(&self) -> Lifecycle {
        Lifecycle {
            lifespan_ticks: self.lifespan_seconds.saturating_mul(TICKS_PER_SECOND),
            stride: STRIDE,
            tar_ticks: TAR_PIT_SECONDS.saturating_mul(TICKS_PER_SECOND),
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatDraft;

    use super::*;

    #[test]
    fn default_lifecycle_converts_seconds_to_ticks() {
        let lifecycle = ExperimentConfig::default().lifecycle();
        assert_eq!(lifecycle.lifespan_ticks, 600, "20 s at 30 ticks per second");
        assert_eq!(lifecycle.tar_ticks, 60, "two seconds in tar are deadly");
    }

    #[test]
    fn the_default_population_starts_at_its_ceiling() {
        let config = ExperimentConfig::default();
        assert_eq!(config.founders, 100, "one hundred founders");
        assert_eq!(config.reproduction.carrying_capacity, 100, "and never more than that");
    }

    #[test]
    fn a_choice_builds_its_habitat_and_knows_its_name() {
        let preset = HabitatChoice::from(HabitatId::Chicane);
        assert_eq!(preset.build(), HabitatId::Chicane.build(), "preset geometry");
        assert_eq!(preset.name(), "Chicane", "preset name");
        let habitat = HabitatDraft::default().build().unwrap();
        let custom = HabitatChoice::Custom { name: "My Bog".to_owned(), habitat: habitat.clone() };
        assert_eq!(custom.build(), habitat, "custom geometry is used as saved");
        assert_eq!(custom.name(), "My Bog", "custom name");
    }
}
