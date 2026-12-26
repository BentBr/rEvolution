//! Census: what a set of genomes looks like as a whole.
//!
//! A [`Census`] gives, for every heritable trait, the lowest, average and
//! highest value found in a group of genomes - the living population, or the
//! survivors of a cull. It only describes; nothing in the simulation reads it,
//! so it can never become a hidden fitness score.

use domain_genetics::Genome;
use domain_math::{count, ratio};
use serde::{Deserialize, Serialize};

/// Lowest, average and highest value of one trait within a group.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spread {
    pub min: f32,
    pub mean: f32,
    pub max: f32,
}

/// How one locus (motor gene position) varies within a group.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocusSpread {
    /// Net eastward thrust (east minus west), `-1.0..=1.0`.
    pub east: Spread,
    /// Net northward thrust (north minus south), `-1.0..=1.0`.
    pub north: Spread,
    /// Share of the lifespan this gene is expressed for, `0.0..=1.0`.
    pub share: Spread,
    /// How many genomes of the group have a gene at this locus at all. Genomes
    /// can differ in length; the spreads describe the carriers only.
    #[serde(default)]
    pub carriers: u32,
}

/// The traits of a group of genomes, summarised.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Census {
    /// How many genomes were counted.
    pub count: u32,
    pub vitality: Spread,
    pub aggression: Spread,
    pub community: Spread,
    pub erraticism: Spread,
    /// One entry per locus, in expression order.
    pub loci: Vec<LocusSpread>,
}

#[derive(Debug, Clone, Copy)]
struct Tally {
    min: f32,
    max: f32,
    sum: f32,
}

impl Tally {
    const EMPTY: Self = Self { min: f32::INFINITY, max: f32::NEG_INFINITY, sum: 0.0 };

    fn of(values: impl Iterator<Item = f32>) -> Self {
        values.fold(Self::EMPTY, Self::with)
    }

    const fn with(self, value: f32) -> Self {
        Self { min: self.min.min(value), max: self.max.max(value), sum: self.sum + value }
    }

    fn spread(self, counted: u32) -> Spread {
        Spread { min: self.min, mean: self.sum * ratio(1, counted), max: self.max }
    }
}

impl Census {
    /// How many motor genes a genome of the group has on average.
    #[must_use]
    pub fn average_genes(&self) -> f32 {
        let genes = self.loci.iter().fold(0_u32, |sum, locus| sum.saturating_add(locus.carriers));
        ratio(genes, self.count.max(1))
    }

    /// Summarises `genomes`. `None` for an empty group: there is nothing to describe.
    #[must_use]
    pub fn of<'a>(genomes: impl IntoIterator<Item = &'a Genome>) -> Option<Self> {
        let group: Vec<&Genome> = genomes.into_iter().collect();
        let longest = group.iter().map(|g| g.motor().len()).max()?;
        let counted = count(group.len());
        let trait_spread =
            |read: fn(&Genome) -> f32| Tally::of(group.iter().map(|g| read(g))).spread(counted);
        // Every genome's weights are added up once, not once for every locus.
        let totals: Vec<f32> = group.iter().map(|g| g.span_total()).collect();
        let loci = (0..longest)
            .map(|locus| {
                let (mut east, mut north, mut share) = (Tally::EMPTY, Tally::EMPTY, Tally::EMPTY);
                let mut carriers = 0_u32;
                for (genome, total) in group.iter().zip(&totals) {
                    let Some(gene) = genome.motor().get(locus) else { continue };
                    let thrust = gene.thrust();
                    east = east.with(thrust.x);
                    north = north.with(thrust.y);
                    share = share.with(gene.weight() / total);
                    carriers = carriers.saturating_add(1);
                }
                LocusSpread {
                    east: east.spread(carriers),
                    north: north.spread(carriers),
                    share: share.spread(carriers),
                    carriers,
                }
            })
            .collect();
        Some(Self {
            count: counted,
            vitality: trait_spread(|g| g.temperament().vitality.get()),
            aggression: trait_spread(|g| g.temperament().aggression.get()),
            community: trait_spread(|g| g.temperament().community.get()),
            erraticism: trait_spread(|g| g.temperament().erraticism.get()),
            loci,
        })
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::{Allele, LocusCount, MotorGene, Temperament};
    use domain_prng::Prng;

    use super::*;

    fn genome(east: f32, vitality: f32) -> Genome {
        let gene = MotorGene {
            west: Allele::new(0.0),
            east: Allele::new(east),
            north: Allele::new(0.5),
            south: Allele::new(0.25),
            span: Allele::new(0.5),
        };
        let temperament = Temperament {
            vitality: Allele::new(vitality),
            aggression: Allele::new(0.2),
            community: Allele::new(0.8),
            erraticism: Allele::new(0.6),
        };
        Genome::new(vec![gene, gene], temperament)
    }

    fn close(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 1e-5
    }

    #[test]
    fn an_empty_group_has_no_census() {
        assert_eq!(Census::of(std::iter::empty()), None, "nothing to describe");
    }

    #[test]
    fn a_single_genome_has_no_spread() {
        let only = genome(0.75, 0.4);
        let census = Census::of([&only]).unwrap();
        assert_eq!(census.count, 1, "one genome");
        assert!(
            close(census.vitality.min, 0.4) && close(census.vitality.max, 0.4),
            "min = max: {:?}",
            census.vitality
        );
        assert!(close(census.vitality.mean, 0.4), "mean of one value");
        assert_eq!(census.loci.len(), 2, "two loci");
    }

    #[test]
    fn spreads_cover_the_whole_group() {
        let group = [genome(1.0, 0.1), genome(0.5, 0.3), genome(0.0, 0.8)];
        let census = Census::of(&group).unwrap();
        assert_eq!(census.count, 3, "three genomes");
        assert!(
            close(census.vitality.min, 0.1) && close(census.vitality.max, 0.8),
            "vitality range: {:?}",
            census.vitality
        );
        assert!(close(census.vitality.mean, 0.4), "vitality mean: {}", census.vitality.mean);
        assert!(
            close(census.aggression.mean, 0.2) && close(census.community.mean, 0.8),
            "shared traits"
        );
        let first = census.loci[0];
        assert!(
            close(first.east.min, 0.0) && close(first.east.max, 1.0),
            "east thrust range: {:?}",
            first.east
        );
        assert!(close(first.east.mean, 0.5), "east thrust mean");
        assert!(close(first.north.mean, 0.25), "north minus south");
        assert!(close(first.share.mean, 0.5), "two equal genes share the lifespan");
    }

    #[test]
    fn a_random_population_stays_within_the_allele_range() {
        let mut prng = Prng::from_seed(11);
        let group: Vec<Genome> =
            (0..50).map(|_| Genome::random(LocusCount::new(4), &mut prng)).collect();
        let census = Census::of(&group).unwrap();
        assert_eq!(census.loci.len(), 4, "one entry per locus");
        for spread in [census.vitality, census.aggression, census.community, census.erraticism] {
            assert!(spread.min >= 0.0 && spread.max <= 1.0, "traits are alleles: {spread:?}");
            assert!(
                spread.min <= spread.mean && spread.mean <= spread.max,
                "mean lies in the range: {spread:?}"
            );
        }
        let shares: f32 = census.loci.iter().map(|locus| locus.share.mean).sum();
        assert!(close(shares, 1.0), "mean shares add up to the whole lifespan, got {shares}");
    }

    #[test]
    fn genomes_of_different_length_are_described_by_who_carries_each_gene() {
        use domain_genetics::LocusCount;
        let mut prng = Prng::from_seed(21);
        let short = Genome::random(LocusCount::new(2), &mut prng);
        let long = Genome::random(LocusCount::new(4), &mut prng);
        for group in [vec![&short, &long, &short], vec![&long, &short, &short]] {
            let census = Census::of(group).unwrap();
            assert_eq!(census.loci.len(), 4, "as many loci as the longest genome, in any order");
            assert_eq!(
                census.loci.iter().map(|locus| locus.carriers).collect::<Vec<_>>(),
                [3, 3, 1, 1],
                "everybody has the first two genes, one genome the last two"
            );
            let rare = census.loci[3];
            let gene = long.motor()[3].thrust();
            assert_eq!(
                (rare.east.min, rare.east.mean, rare.east.max),
                (gene.x, gene.x, gene.x),
                "a gene only one carries is described by that one, not averaged over all"
            );
            assert_eq!(rare.share.mean, long.span_share(3), "its share of life as well");
        }
    }

    #[test]
    fn the_average_number_of_genes_counts_every_genome_with_its_own_length() {
        let mut prng = Prng::from_seed(5);
        let mut of_length = |genes: u8| Genome::random(LocusCount::new(genes), &mut prng);
        let group = [of_length(2), of_length(2), of_length(4), of_length(8)];
        let census = Census::of(&group).unwrap();
        assert!((census.average_genes() - 4.0).abs() < 1e-6, "(2 + 2 + 4 + 8) / 4");
        let alike = [of_length(3), of_length(3)];
        let same = Census::of(&alike).unwrap().average_genes();
        assert!((same - 3.0).abs() < 1e-6, "all the same length: that length");
    }

    /// The census as it was taken before: every share asked of the genome itself.
    fn plainly(group: &[Genome], locus: usize) -> Option<LocusSpread> {
        let carrying = || group.iter().filter(|g| g.motor().len() > locus);
        let thrusts = || carrying().filter_map(|g| g.motor().get(locus)).map(|gene| gene.thrust());
        let carriers = count(carrying().count());
        (carriers > 0).then(|| LocusSpread {
            east: Tally::of(thrusts().map(|thrust| thrust.x)).spread(carriers),
            north: Tally::of(thrusts().map(|thrust| thrust.y)).spread(carriers),
            share: Tally::of(carrying().map(|g| g.span_share(locus))).spread(carriers),
            carriers,
        })
    }

    #[test]
    fn one_pass_over_a_locus_counts_what_asking_every_genome_counted() {
        let mut prng = Prng::from_seed(9);
        let group: Vec<Genome> = [3_u8, 40, 1, 100, 17, 40, 8]
            .into_iter()
            .map(|loci| Genome::random(LocusCount::new(loci), &mut prng))
            .collect();
        let census = Census::of(&group).expect("a group");
        assert_eq!(census.loci.len(), 100, "as many loci as the longest genome has");
        for (locus, spread) in census.loci.iter().enumerate() {
            assert_eq!(Some(*spread), plainly(&group, locus), "locus {locus}: to the last bit");
        }
    }
}
