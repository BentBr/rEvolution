//! Point mutation: small random shifts of single alleles between generations.

use domain_prng::Prng;
use serde::{Deserialize, Serialize};

use crate::Allele;

/// How strongly offspring differ from their parent.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MutationConfig {
    /// Probability that any single allele mutates when a genome is copied.
    pub rate: f32,
    /// Standard deviation of a mutation's shift, in allele units (`0..=1`).
    pub step: f32,
}

impl MutationConfig {
    /// No mutation at all: offspring are exact clones.
    pub const NONE: Self = Self { rate: 0.0, step: 0.0 };
}

impl MutationConfig {
    /// The mutation a parent of this `erraticism` passes on, where erraticism
    /// counts with `impact` (`0.0` not at all, `1.0` fully): the step of a calm
    /// parent is smaller, that of an erratic one larger - by up to half of itself
    /// at full impact. A parent in the middle mutates as the experiment says, and
    /// no parent stops mutating.
    #[must_use]
    pub fn of_parent(self, erraticism: Allele, impact: f32) -> Self {
        let lean = erraticism.get() - 0.5;
        Self { step: self.step * impact.clamp(0.0, 1.0).mul_add(lean, 1.0), ..self }
    }
}

impl Default for MutationConfig {
    /// Slow drift: about one allele in ten moves, by ~5 % of its range.
    fn default() -> Self {
        Self { rate: 0.1, step: 0.05 }
    }
}

/// Copies one allele, mutating it with probability `config.rate`.
pub(crate) fn copy_allele(allele: Allele, config: MutationConfig, prng: &mut Prng) -> Allele {
    if prng.chance(config.rate) { allele.nudged(prng.bell() * config.step) } else { allele }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_mutation_copies_exactly() {
        let mut prng = Prng::from_seed(1);
        let allele = Allele::new(0.37);
        assert!(
            (0..1_000).all(|_| copy_allele(allele, MutationConfig::NONE, &mut prng) == allele),
            "rate 0 must never change an allele"
        );
    }

    #[test]
    fn mutation_shifts_are_small() {
        let mut prng = Prng::from_seed(2);
        let config = MutationConfig { rate: 1.0, step: 0.05 };
        let allele = Allele::new(0.5);
        let mut changed = 0_u32;
        for _ in 0..1_000 {
            let copy = copy_allele(allele, config, &mut prng);
            assert!((copy.get() - 0.5).abs() < 0.05 * 3.5, "shift too large: {copy:?}");
            if copy != allele {
                changed = changed.saturating_add(1);
            }
        }
        assert!(changed > 990, "rate 1 mutates (almost) every copy, got {changed}");
    }

    #[test]
    fn an_erratic_parent_passes_on_larger_steps_and_a_calm_one_smaller() {
        let config = MutationConfig { rate: 0.3, step: 0.1 };
        let step =
            |erraticism: f32, impact: f32| config.of_parent(Allele::new(erraticism), impact).step;
        assert!((step(0.5, 1.0) - 0.1).abs() < 1e-6, "in the middle: as the experiment says");
        assert!((step(1.0, 1.0) - 0.15).abs() < 1e-6, "fully erratic: half as much again");
        assert!((step(0.0, 1.0) - 0.05).abs() < 1e-6, "fully calm: half the step");
        assert!((step(1.0, 0.5) - 0.125).abs() < 1e-6, "at half weight: half the difference");
        for erraticism in [0.0, 0.3, 1.0] {
            assert_eq!(
                config.of_parent(Allele::new(erraticism), 0.0),
                config,
                "no weight: unchanged"
            );
        }
        assert!(
            (config.of_parent(Allele::MAX, 1.0).rate - 0.3).abs() < f32::EPSILON,
            "the rate stays"
        );
    }
}
