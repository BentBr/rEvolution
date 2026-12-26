//! What the player did to a running experiment, kept with it: a seed and the settings
//! no longer tell the whole story once somebody has reached into it.

use domain_habitat::HabitatId;
use serde::{Deserialize, Serialize};

use crate::{ExperimentConfig, HabitatChoice};

/// A habitat as the history names it: without its walls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    Preset(HabitatId),
    /// A habitat made in the creator, by its name.
    Custom(String),
}

impl From<&HabitatChoice> for Place {
    fn from(habitat: &HabitatChoice) -> Self {
        match habitat {
            HabitatChoice::Preset(id) => Self::Preset(*id),
            HabitatChoice::Custom { name, .. } => Self::Custom(name.clone()),
        }
    }
}

/// Something the player did to an experiment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Deed {
    /// Moved the population to another habitat.
    Moved { from: Place, to: Place },
    /// Changed settings: what they were and what they are.
    Retuned { before: Box<ExperimentConfig>, after: Box<ExperimentConfig> },
    /// Had the Evolies of the saved experiment of this name found the habitat anew.
    Refounded { from: String },
    /// Preserved a generation (`true`) or gave it back to nature.
    Preserved(bool),
    /// Went back to random founders: after an extinction nobody chosen comes back.
    Unfounded,
}

/// A deed and the generation it first counted for, numbered over all lineages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub generation: u32,
    pub deed: Deed,
}
