//! Gene deletion: how a genome loses motor genes between generations.
//!
//! A child may be born without one of its parent's motor genes. The others stay
//! as they are and share the lifespan among themselves, so the child moves
//! differently from its parent at once. Which gene goes, and whether any does,
//! is pure chance - selection decides afterwards whether the shorter genome was
//! worth it.

use domain_prng::Prng;

use crate::Genome;

impl Genome {
    /// This genome after its `chance` to lose one motor gene. The last gene is
    /// never lost.
    ///
    /// Draws no random number at all when deletion is switched off or the genome
    /// has a single gene, so experiments without deletion replay exactly as before.
    #[must_use]
    pub fn pruned(self, chance: f32, prng: &mut Prng) -> Self {
        let carried = u32::try_from(self.motor().len()).unwrap_or(u32::MAX);
        if chance <= 0.0 || carried <= 1 || !prng.chance(chance) {
            return self;
        }
        let lost = usize::try_from(prng.below(carried)).unwrap_or(0);
        let temperament = self.temperament();
        let motor = self
            .motor()
            .iter()
            .enumerate()
            .filter(|(locus, _)| *locus != lost)
            .map(|(_, gene)| *gene)
            .collect();
        Self::new(motor, temperament)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LocusCount;

    fn genome(loci: u8, seed: u64) -> Genome {
        Genome::random(LocusCount::new(loci), &mut Prng::from_seed(seed))
    }

    #[test]
    fn without_deletion_nothing_changes_and_nothing_is_drawn() {
        for (loci, chance) in [(4, 0.0), (4, -1.0), (1, 1.0)] {
            let original = genome(loci, 1);
            let mut prng = Prng::from_seed(9);
            assert_eq!(
                original.clone().pruned(chance, &mut prng),
                original,
                "{loci} genes, chance {chance}: unchanged"
            );
            assert_eq!(prng, Prng::from_seed(9), "{loci} genes, chance {chance}: nothing drawn");
        }
    }

    #[test]
    fn a_lost_gene_leaves_the_others_untouched_and_in_order() {
        let original = genome(5, 2);
        let mut lost_places = [false; 5];
        for seed in 0..80 {
            let pruned = original.clone().pruned(1.0, &mut Prng::from_seed(seed));
            assert_eq!(pruned.motor().len(), 4, "seed {seed}: one gene fewer");
            assert_eq!(pruned.temperament(), original.temperament(), "the temperament stays");
            let at = (0..5)
                .find(|&at| {
                    let mut without = original.motor().to_vec();
                    without.remove(at);
                    without == pruned.motor()
                })
                .unwrap_or_else(|| panic!("seed {seed}: the parent's genes minus one"));
            lost_places[at] = true;
        }
        assert!(lost_places.iter().all(|lost| *lost), "any gene can be the one: {lost_places:?}");
    }

    #[test]
    fn the_chance_decides_how_often_a_gene_is_lost() {
        let original = genome(6, 3);
        let mut prng = Prng::from_seed(4);
        let shorter = (0..2_000)
            .filter(|_| original.clone().pruned(0.25, &mut prng).motor().len() == 5)
            .count();
        assert!((400..600).contains(&shorter), "about a quarter of 2000: {shorter}");
    }

    #[test]
    fn a_genome_never_loses_its_last_gene() {
        let mut current = genome(4, 5);
        let mut prng = Prng::from_seed(6);
        for _ in 0..50 {
            current = current.pruned(1.0, &mut prng);
        }
        assert_eq!(current.motor().len(), 1, "one gene is left and stays");
    }
}
