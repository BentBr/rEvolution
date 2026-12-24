//! Selection and reproduction: from the survivors of one generation to the
//! population of the next.
//!
//! Survival itself is the selection (the cull is binary), so every survivor
//! passed the same test and gets the same *fair share* of the next generation.
//! Only the indivisible remainder goes to the fittest. Reproduction is clonal
//! and the new comes first: a survivor's first child mutates, its second is an
//! exact copy (its *heir*), all further children mutate again - and, where the
//! experiment allows it, a mutating child may gain a motor gene or lose one. A survivor
//! with room for one child only therefore leaves a mutated one: evolution does
//! not stop when the habitat is full.

use domain_genetics::{Genome, Growth, MutationConfig};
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
    /// Whether and how children gain motor genes. Off unless set.
    #[serde(default)]
    pub growth: Growth,
    /// Probability that a mutating child loses one motor gene at its birth. Off
    /// unless set.
    #[serde(default)]
    pub deletion: f32,
    /// How much a parent's erraticism counts for the reach of its children's
    /// mutations, `0.0..=1.0`: see [`MutationConfig::of_parent`].
    pub erraticism: f32,
}

impl Default for Reproduction {
    fn default() -> Self {
        Self {
            carrying_capacity: 100,
            max_brood: 4,
            mutation: MutationConfig::default(),
            growth: Growth::NONE,
            deletion: 0.0,
            erraticism: 1.0,
        }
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

/// The rank of the parent of every child, in the order [`offspring`] returns them.
#[must_use]
pub fn parent_ranks(survivors: u32, reproduction: &Reproduction) -> Vec<usize> {
    brood_sizes(survivors, reproduction)
        .into_iter()
        .enumerate()
        .flat_map(|(rank, brood)| (0..brood).map(move |_| rank))
        .collect()
}

/// Which child of a brood is the heir, the exact copy: the second. The first
/// place goes to a mutated child.
const HEIR: u32 = 1;

/// The next generation's genomes. `parents` must be ranked fittest first.
#[must_use]
pub fn offspring(parents: &[Genome], reproduction: &Reproduction, prng: &mut Prng) -> Vec<Genome> {
    let broods = brood_sizes(u32::try_from(parents.len()).unwrap_or(u32::MAX), reproduction);
    let mut children = Vec::new();
    for (parent, brood) in parents.iter().zip(broods) {
        for child in 0..brood {
            children.push(if child == HEIR {
                parent.clone()
            } else {
                let erraticism = parent.temperament().erraticism;
                parent
                    .mutated(
                        reproduction.mutation.of_parent(erraticism, reproduction.erraticism),
                        prng,
                    )
                    .grown(reproduction.growth, prng)
                    .pruned(reproduction.deletion, prng)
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
            growth: Growth::NONE,
            deletion: 0.0,
            erraticism: 0.0,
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
    fn the_first_child_mutates_the_second_is_the_heir_and_the_rest_mutate() {
        let parents = parents(2);
        let children = offspring(&parents, &rules(100, 3), &mut Prng::from_seed(7));
        assert_eq!(children.len(), 6, "2 parents x brood 3");
        assert_ne!(children[0], parents[0], "the first child mutates: the new comes first");
        assert_eq!(children[1], parents[0], "heir of the first parent");
        assert_ne!(children[2], parents[0], "third child mutates");
        assert_eq!(children[4], parents[1], "heir of the second parent");
    }

    #[test]
    fn a_full_habitat_still_gets_mutated_children() {
        // Everyone survived at capacity: one child each. It is the mutated one, so
        // the gene pool keeps moving after total adaptation.
        let parents = parents(10);
        let full = rules(10, 4);
        let children = offspring(&parents, &full, &mut Prng::from_seed(7));
        assert_eq!(children.len(), 10, "one child per survivor");
        for (child, parent) in children.iter().zip(&parents) {
            assert_ne!(child, parent, "an only child is a mutated one");
            assert_eq!(child.motor().len(), parent.motor().len(), "but clearly its parent's");
        }
        let exact = Reproduction { mutation: MutationConfig::NONE, ..full };
        assert_eq!(
            offspring(&parents, &exact, &mut Prng::from_seed(7)),
            parents,
            "with mutation switched off every child is a copy"
        );
    }

    #[test]
    fn offspring_is_deterministic_per_seed() {
        let parents = parents(5);
        let a = offspring(&parents, &rules(50, 4), &mut Prng::from_seed(3));
        let b = offspring(&parents, &rules(50, 4), &mut Prng::from_seed(3));
        assert_eq!(a, b, "same seed, same children");
    }

    #[test]
    fn every_child_knows_the_rank_of_its_parent() {
        assert_eq!(parent_ranks(0, &rules(100, 4)), Vec::<usize>::new(), "no parents, no children");
        assert_eq!(parent_ranks(2, &rules(100, 3)), [0, 0, 0, 1, 1, 1], "three each");
        assert_eq!(
            parent_ranks(3, &rules(4, 4)),
            [0, 0, 1, 2],
            "the remainder goes to the fittest"
        );
        let parents = parents(7);
        let exact = Reproduction { mutation: MutationConfig::NONE, ..rules(20, 4) };
        let children = offspring(&parents, &exact, &mut Prng::from_seed(5));
        let ranks = parent_ranks(7, &exact);
        assert_eq!(ranks.len(), children.len(), "one rank per child");
        for (child, rank) in children.iter().zip(ranks) {
            assert_eq!(child, &parents[rank], "child and parent belong together");
        }
    }

    #[test]
    fn with_growth_only_the_mutating_children_can_gain_genes() {
        use domain_genetics::Burst;
        let growth = Growth { chance: 1.0, limit: LocusCount::new(5), burst: Burst::One };
        let growing = Reproduction { growth, ..rules(12, 4) };
        let parents = parents(3);
        let children = offspring(&parents, &growing, &mut Prng::from_seed(2));
        let lengths: Vec<usize> = children.iter().map(|child| child.motor().len()).collect();
        assert_eq!(
            lengths,
            [4, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4],
            "heirs (the second of each brood) keep 3, the others gain one"
        );
        for (child, rank) in children.iter().zip(parent_ranks(3, &growing)) {
            if child.motor().len() == 3 {
                assert_eq!(child, &parents[rank], "an heir is still an exact copy");
            }
        }
        let grandchildren = offspring(&children, &growing, &mut Prng::from_seed(3));
        assert!(
            grandchildren.iter().all(|child| child.motor().len() <= 5),
            "nobody passes the limit of five"
        );
    }

    #[test]
    fn without_growth_the_offspring_are_what_they_always_were() {
        let parents = parents(4);
        let plain = rules(16, 4);
        let at_limit = Reproduction {
            growth: Growth { chance: 1.0, limit: LocusCount::new(3), ..Growth::NONE },
            ..plain
        };
        assert_eq!(
            offspring(&parents, &plain, &mut Prng::from_seed(7)),
            offspring(&parents, &at_limit, &mut Prng::from_seed(7)),
            "a limit the genomes already reach draws nothing: the same children"
        );
    }

    #[test]
    fn with_deletion_every_mutating_child_loses_a_gene_and_the_heir_none() {
        let parents = parents(2);
        let losing = Reproduction { deletion: 1.0, ..rules(8, 4) };
        let children = offspring(&parents, &losing, &mut Prng::from_seed(5));
        assert_eq!(children.len(), 8, "four children each");
        for (parent, brood) in parents.iter().zip(children.chunks(4)) {
            let lengths: Vec<usize> = brood.iter().map(|child| child.motor().len()).collect();
            assert_eq!(lengths, vec![2, 3, 2, 2], "all but the heir are one gene shorter");
            assert_eq!(&brood[1], parent, "the heir is an exact copy");
        }
        assert_eq!(
            offspring(&parents, &rules(8, 4), &mut Prng::from_seed(5)),
            offspring(
                &parents,
                &Reproduction { deletion: 0.0, ..rules(8, 4) },
                &mut Prng::from_seed(5)
            ),
            "switched off it draws nothing: the same children"
        );
    }

    #[test]
    fn where_erraticism_counts_calm_parents_have_truer_children() {
        use domain_genetics::{Allele, Temperament};
        let reach = |erraticism: f32, weight: f32| {
            let temperament =
                Temperament { erraticism: Allele::new(erraticism), ..Temperament::CALM };
            let parent = Genome::new(parents(1)[0].motor().to_vec(), temperament);
            let counting = Reproduction { erraticism: weight, ..rules(64, 64) };
            let children =
                offspring(std::slice::from_ref(&parent), &counting, &mut Prng::from_seed(8));
            children
                .iter()
                .flat_map(|child| child.motor().iter().zip(parent.motor()))
                .map(|(after, before)| (after.east.get() - before.east.get()).abs())
                .sum::<f32>()
        };
        let (calm, middle, erratic) = (reach(0.0, 1.0), reach(0.5, 1.0), reach(1.0, 1.0));
        assert!(calm > 0.1, "also a fully calm parent's children mutate: {calm}");
        assert!(
            middle > calm * 1.5 && erratic > middle * 1.2,
            "the more erratic the parent the further: {calm} {middle} {erratic}"
        );
        assert!(
            (reach(0.0, 0.0) - reach(1.0, 0.0)).abs() < 1e-6,
            "without weight the parent makes no difference"
        );
    }
}
