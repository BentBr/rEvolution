//! Selection and reproduction: from the survivors of one generation to the
//! population of the next.
//!
//! Survival itself is the selection (the cull is binary), so every survivor
//! passed the same test and gets the same *fair share* of the next generation.
//! Only the indivisible remainder goes to the fittest. Reproduction is clonal:
//! each survivor's first child is an exact copy (its *heir*, so a working
//! genome is never lost to a bad mutation) and all further children mutate.

use domain_genetics::{Genome, MutationConfig};
use domain_prng::Prng;
use serde::{Deserialize, Serialize};

/// Rules of reproduction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Reproduction {
    /// Carrying capacity `K`: the most Evolies the habitat supports.
    pub carrying_capacity: u32,
    /// Fecundity: the most children one survivor can have per generation.
    pub max_brood: u32,
    pub mutation: MutationConfig,
}

impl Default for Reproduction {
    fn default() -> Self {
        Self { carrying_capacity: 100, max_brood: 4, mutation: MutationConfig::default() }
    }
}

/// How many children each survivor gets, in rank order (fittest first).
///
/// The next generation has `min(K, survivors * max_brood)` members. Everyone
/// gets the same base share; the remainder goes one each to the fittest.
#[must_use]
pub fn brood_sizes(survivors: u32, reproduction: &Reproduction) -> Vec<u32> {
    let target =
        survivors.saturating_mul(reproduction.max_brood).min(reproduction.carrying_capacity);
    let base = target.checked_div(survivors).unwrap_or(0);
    let remainder = target.checked_rem(survivors).unwrap_or(0);
    (0..survivors)
        .map(|rank| if rank < remainder { base.saturating_add(1) } else { base })
        .collect()
}

/// The next generation's genomes. `parents` must be ranked fittest first.
#[must_use]
pub fn offspring(parents: &[Genome], reproduction: &Reproduction, prng: &mut Prng) -> Vec<Genome> {
    let broods = brood_sizes(u32::try_from(parents.len()).unwrap_or(u32::MAX), reproduction);
    let mut children = Vec::new();
    for (parent, brood) in parents.iter().zip(broods) {
        for child in 0..brood {
            children.push(if child == 0 {
                parent.clone()
            } else {
                parent.mutated(reproduction.mutation, prng)
            });
        }
    }
    children
}

#[cfg(test)]
mod tests {
    use domain_genetics::LocusCount;

    use super::*;

    fn rules(carrying_capacity: u32, max_brood: u32) -> Reproduction {
        Reproduction {
            carrying_capacity,
            max_brood,
            mutation: MutationConfig { rate: 1.0, step: 0.05 },
        }
    }

    fn parents(n: usize) -> Vec<Genome> {
        let mut prng = Prng::from_seed(1);
        (0..n).map(|_| Genome::random(LocusCount::new(3), &mut prng)).collect()
    }

    #[test]
    fn no_survivors_no_children() {
        assert!(brood_sizes(0, &rules(100, 4)).is_empty(), "extinction leaves no broods");
        assert!(
            offspring(&[], &rules(100, 4), &mut Prng::from_seed(1)).is_empty(),
            "extinction leaves no offspring"
        );
    }

    #[test]
    fn few_survivors_are_limited_by_fecundity() {
        assert_eq!(brood_sizes(3, &rules(100, 4)), vec![4, 4, 4], "3 survivors x brood 4 = 12 < K");
    }

    #[test]
    fn capacity_is_shared_equally_with_remainder_to_the_fittest() {
        let broods = brood_sizes(3, &rules(10, 4));
        assert_eq!(broods, vec![4, 3, 3], "10 = 3+3+3 plus one extra for rank 0");
        assert_eq!(broods.iter().sum::<u32>(), 10, "population fills K exactly");
    }

    #[test]
    fn full_refuge_gives_everyone_exactly_one_heir() {
        assert_eq!(
            brood_sizes(10, &rules(10, 4)),
            vec![1; 10],
            "K survivors each keep their place"
        );
    }

    #[test]
    fn more_survivors_than_capacity_drops_the_least_fit() {
        assert_eq!(brood_sizes(4, &rules(2, 4)), vec![1, 1, 0, 0], "only the fittest K reproduce");
    }

    #[test]
    fn shares_never_differ_by_more_than_one() {
        for survivors in 1..60 {
            let broods = brood_sizes(survivors, &rules(100, 4));
            let (min, max) = (broods.iter().min().copied(), broods.iter().max().copied());
            assert!(
                max.zip(min).is_some_and(|(hi, lo)| hi.saturating_sub(lo) <= 1),
                "unfair split for {survivors}: {broods:?}"
            );
            assert!(broods.iter().sum::<u32>() <= 100, "population exceeds K for {survivors}");
        }
    }

    #[test]
    fn first_child_is_an_exact_heir_and_the_rest_mutate() {
        let parents = parents(2);
        let children = offspring(&parents, &rules(100, 3), &mut Prng::from_seed(7));
        assert_eq!(children.len(), 6, "2 parents x brood 3");
        assert_eq!(children[0], parents[0], "heir of the first parent");
        assert_eq!(children[3], parents[1], "heir of the second parent");
        assert_ne!(children[1], parents[0], "second child mutates");
        assert_ne!(children[2], parents[0], "third child mutates");
    }

    #[test]
    fn offspring_is_deterministic_per_seed() {
        let parents = parents(5);
        let a = offspring(&parents, &rules(50, 4), &mut Prng::from_seed(3));
        let b = offspring(&parents, &rules(50, 4), &mut Prng::from_seed(3));
        assert_eq!(a, b, "same seed, same children");
    }
}
