//! How much the traits of the temperament count in an experiment.

use serde::{Deserialize, Serialize};

/// The weight of each trait of the [`Temperament`](crate::Temperament), from `0.0`
/// (the trait is inherited but changes nothing) to `1.0` (it counts fully).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TraitImpact {
    /// Speed, strength, time in tar - and the energy all of that burns.
    pub vitality: f32,
    /// The limit on how sharply a course changes, and the reach of mutations.
    pub erraticism: f32,
    /// Sparing others and being defended by them.
    pub community: f32,
    /// Attacks on Evolies that are touched. At `0.0` nobody is ever attacked.
    pub aggression: f32,
}

impl TraitImpact {
    /// No trait changes anything.
    pub const NONE: Self = Self { vitality: 0.0, erraticism: 0.0, community: 0.0, aggression: 0.0 };
    /// Every trait counts fully.
    pub const FULL: Self = Self { vitality: 1.0, erraticism: 1.0, community: 1.0, aggression: 1.0 };

    /// The same weights, each within `0.0..=1.0`.
    #[must_use]
    pub const fn clamped(self) -> Self {
        Self {
            vitality: self.vitality.clamp(0.0, 1.0),
            erraticism: self.erraticism.clamp(0.0, 1.0),
            community: self.community.clamp(0.0, 1.0),
            aggression: self.aggression.clamp(0.0, 1.0),
        }
    }
}

impl Default for TraitImpact {
    fn default() -> Self {
        Self::FULL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_stay_between_nothing_and_everything() {
        let wild = TraitImpact { vitality: 7.0, erraticism: -1.0, community: 0.4, aggression: 1.0 };
        let tame = TraitImpact { vitality: 1.0, erraticism: 0.0, community: 0.4, aggression: 1.0 };
        assert_eq!(wild.clamped(), tame, "each weight on its own");
        assert_eq!(TraitImpact::default(), TraitImpact::FULL, "a new experiment counts them fully");
    }
}
