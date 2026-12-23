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
}
