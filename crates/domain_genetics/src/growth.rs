//! Gene duplication: how a genome gains motor genes between generations.
//!
//! A child may be born with one of its parent's motor genes split in two: the
//! gene and a copy right behind it, each lasting half as long as the original
//! did. The child moves exactly like one without the split; from then on the
//! two halves mutate on their own, so the genome has one more degree of
//! freedom. Which gene is split, and whether any is, is pure chance - selection
//! decides afterwards whether the longer genome was worth it.

use domain_prng::Prng;
use serde::{Deserialize, Serialize};

use crate::{Genome, LocusCount};

/// How many genes a child gains when it gains any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Burst {
    /// One gene.
    #[default]
    One,
    /// Always this many.
    Several(u8),
    /// A random number from one to this many.
    UpTo(u8),
}

/// The rules of gene duplication.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Growth {
    /// Probability that a mutating child gains genes at its birth.
    pub chance: f32,
    /// The most motor genes a genome can ever have.
    pub limit: LocusCount,
    pub burst: Burst,
}

impl Growth {
    /// Genomes keep the length they start with.
    pub const NONE: Self = Self { chance: 0.0, limit: LocusCount::MIN, burst: Burst::One };
}

impl Default for Growth {
    fn default() -> Self {
        Self::NONE
    }
}

impl Genome {
    /// This genome after its chance to gain motor genes under `growth`.
    ///
    /// Draws no random number at all when growth is switched off or the genome is
    /// already at its limit, so experiments without growth replay exactly as before.
    #[must_use]
    pub fn grown(self, growth: Growth, prng: &mut Prng) -> Self {
        let limit = usize::from(growth.limit.get());
        if growth.chance <= 0.0 || self.motor().len() >= limit || !prng.chance(growth.chance) {
            return self;
        }
        let wanted = match growth.burst {
            Burst::One => 1,
            Burst::Several(count) => u32::from(count),
            Burst::UpTo(most) => prng.below(u32::from(most)).saturating_add(1),
        };
        let temperament = self.temperament();
        let mut motor = self.motor().to_vec();
        for _ in 0..wanted {
            if motor.len() >= limit {
                break;
            }
            let carried = u32::try_from(motor.len()).unwrap_or(u32::MAX);
            let source = usize::try_from(prng.below(carried)).unwrap_or(0);
            if let Some(original) = motor.get_mut(source) {
                let half = original.halved();
                *original = half;
                motor.insert(source.saturating_add(1), half);
            }
        }
        Self::new(motor, temperament)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Allele, MotorGene};

    fn genome(loci: u8, seed: u64) -> Genome {
        Genome::random(LocusCount::new(loci), &mut Prng::from_seed(seed))
    }

    fn always(limit: u8, burst: Burst) -> Growth {
        Growth { chance: 1.0, limit: LocusCount::new(limit), burst }
    }

    #[test]
    fn without_growth_nothing_changes_and_nothing_is_drawn() {
        let original = genome(4, 1);
        for growth in
            [Growth::NONE, Growth::default(), always(4, Burst::One), always(2, Burst::One)]
        {
            let mut prng = Prng::from_seed(9);
            assert_eq!(
                original.clone().grown(growth, &mut prng),
                original,
                "{growth:?}: unchanged"
            );
            assert_eq!(prng, Prng::from_seed(9), "{growth:?}: the random stream is untouched");
        }
    }

    #[test]
    fn a_gained_gene_is_one_gene_split_into_two_equal_halves() {
        let original = genome(3, 2);
        for seed in 0..40 {
            let grown = original.clone().grown(always(16, Burst::One), &mut Prng::from_seed(seed));
            assert_eq!(grown.motor().len(), 4, "seed {seed}: one gene more");
            assert_eq!(grown.temperament(), original.temperament(), "the temperament is untouched");
            let twin = (0..3).find(|&at| grown.motor()[at] == grown.motor()[at + 1]);
            let at =
                twin.unwrap_or_else(|| panic!("seed {seed}: two equal genes next to each other"));
            let (source, half) = (original.motor()[at], grown.motor()[at]);
            assert_eq!(half.thrust(), source.thrust(), "seed {seed}: the halves steer as it did");
            assert!(
                half.weight().mul_add(2.0, -source.weight()).abs() < 1e-6,
                "seed {seed}: together they last as long as it did: 2 x {} vs {}",
                half.weight(),
                source.weight()
            );
            let mut without = grown.motor().to_vec();
            without.remove(at);
            without[at] = source;
            assert_eq!(without, original.motor(), "seed {seed}: the rest is untouched, in order");
        }
    }

    #[test]
    fn a_child_with_a_split_gene_moves_exactly_like_one_without() {
        for seed in 0..40 {
            let original = genome(4, seed);
            if original.motor().iter().any(|gene| gene.weight() < 0.1) {
                // Too short to be halved exactly: covered by the next test.
                continue;
            }
            let grown = original.clone().grown(always(16, Burst::One), &mut Prng::from_seed(seed));
            assert_eq!(grown.motor().len(), 5, "seed {seed}: one gene gained");
            for step in 0..997_u16 {
                // Between the points where one gene hands over to the next.
                let phase = (f32::from(step) + 0.37) / 997.0;
                let (before, after) = (original.gene_at(phase), grown.gene_at(phase));
                let on_a_handover =
                    original.gene_at(phase - 1e-4) != original.gene_at(phase + 1e-4);
                assert!(
                    on_a_handover
                        || before.map(|gene| gene.thrust()) == after.map(|gene| gene.thrust()),
                    "seed {seed}, phase {phase}: the same thrust at every moment of its life"
                );
            }
        }
    }

    #[test]
    fn a_gene_at_the_shortest_share_keeps_it_when_split() {
        let shortest = MotorGene {
            west: Allele::new(0.2),
            east: Allele::new(0.9),
            north: Allele::new(0.4),
            south: Allele::new(0.1),
            span: Allele::new(0.0),
        };
        let half = shortest.halved();
        assert_eq!(half, shortest, "nothing shorter exists: both halves keep the shortest share");
        let long = MotorGene { span: Allele::new(1.0), ..shortest };
        assert!(
            (long.halved().weight() - long.weight() / 2.0).abs() < 1e-6,
            "the longest gene halves exactly"
        );
    }

    #[test]
    fn every_gene_can_be_the_one_that_is_copied() {
        let original = genome(3, 2);
        let mut copied = [false; 3];
        for seed in 0..60 {
            let grown = original.clone().grown(always(16, Burst::One), &mut Prng::from_seed(seed));
            let at = (0..3).find(|&at| grown.motor()[at] == grown.motor()[at + 1]).unwrap();
            copied[at] = true;
        }
        assert_eq!(copied, [true; 3], "no gene is favoured out of the choice");
    }

    #[test]
    fn the_burst_says_how_many_and_the_limit_is_never_passed() {
        let original = genome(2, 3);
        let mut prng = Prng::from_seed(4);
        let several = original.clone().grown(always(16, Burst::Several(3)), &mut prng);
        assert_eq!(several.motor().len(), 5, "always three");
        let capped = original.clone().grown(always(4, Burst::Several(3)), &mut prng);
        assert_eq!(capped.motor().len(), 4, "but never past the limit");
        let mut seen = [false; 3];
        for seed in 0..60 {
            let grown =
                original.clone().grown(always(16, Burst::UpTo(3)), &mut Prng::from_seed(seed));
            let gained = grown.motor().len() - 2;
            assert!((1..=3).contains(&gained), "seed {seed}: one to three, got {gained}");
            seen[gained - 1] = true;
        }
        assert_eq!(seen, [true; 3], "every amount from one to three happens");
        let none = original.grown(always(16, Burst::Several(0)), &mut prng);
        assert_eq!(none.motor().len(), 2, "a burst of nothing gains nothing");
    }

    #[test]
    fn the_chance_decides_how_often() {
        let original = genome(4, 5);
        let rare = Growth { chance: 0.1, limit: LocusCount::MAX, burst: Burst::One };
        let mut prng = Prng::from_seed(6);
        let grown = (0..2000)
            .filter(|_| original.clone().grown(rare, &mut prng).motor().len() == 5)
            .count();
        assert!((140..=260).contains(&grown), "about one birth in ten: {grown} of 2000");
    }

    #[test]
    fn growth_reads_back_and_is_off_when_a_save_does_not_mention_it() {
        let growth = always(9, Burst::UpTo(3));
        let json = serde_json::to_string(&growth).unwrap();
        assert_eq!(serde_json::from_str::<Growth>(&json).unwrap(), growth, "round trip");
        assert_eq!(Growth::default(), Growth::NONE, "the default is no growth");
    }
}
