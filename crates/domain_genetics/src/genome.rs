//! Genes and the genome built from them.

use domain_math::Vec2;
use domain_prng::Prng;
use serde::{Deserialize, Serialize};

use crate::mutation::copy_allele;
use crate::{Allele, MutationConfig};

/// Every motor gene gets at least this share weight, so no gene can be silenced
/// completely and the programme can never have zero total duration.
const SPAN_FLOOR: f32 = 0.05;

/// How many motor genes a genome carries: the Evoly's degrees of freedom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "u8", into = "u8")]
pub struct LocusCount(u8);

impl From<u8> for LocusCount {
    fn from(count: u8) -> Self {
        Self::new(count)
    }
}

impl From<LocusCount> for u8 {
    fn from(count: LocusCount) -> Self {
        count.0
    }
}

impl LocusCount {
    pub const MIN: Self = Self(1);
    pub const MAX: Self = Self(100);

    /// Clamps into `1..=100`.
    #[must_use]
    pub const fn new(count: u8) -> Self {
        if count < Self::MIN.0 {
            Self::MIN
        } else if count > Self::MAX.0 {
            Self::MAX
        } else {
            Self(count)
        }
    }

    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// One step of the motor programme: where to push, how hard, and for how long.
///
/// The four drives pull against each other: net thrust is `east - west` and
/// `north - south`. Two opposed high drives cancel out (the Evoly stands still),
/// so both direction and pace are heritable through the same four alleles.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotorGene {
    pub west: Allele,
    pub east: Allele,
    pub north: Allele,
    pub south: Allele,
    /// Relative share of the lifespan this gene is expressed for.
    pub span: Allele,
}

impl MotorGene {
    #[must_use]
    pub fn random(prng: &mut Prng) -> Self {
        Self {
            west: Allele::random(prng),
            east: Allele::random(prng),
            north: Allele::random(prng),
            south: Allele::random(prng),
            span: Allele::random(prng),
        }
    }

    /// Net thrust, each axis in `-1.0..=1.0`.
    #[must_use]
    pub const fn thrust(self) -> Vec2 {
        Vec2::new(self.east.get() - self.west.get(), self.north.get() - self.south.get())
    }

    /// Share weight of this gene within the motor programme (always positive).
    #[must_use]
    pub const fn weight(self) -> f32 {
        SPAN_FLOOR + self.span.get()
    }

    /// One of the two genes this gene becomes when it is duplicated: the same
    /// drives, half the time. Two halves in a row steer exactly like the original,
    /// as long as it was long enough to be halved - a gene already near the
    /// shortest possible share keeps that share, so the pair then lasts a little longer.
    #[must_use]
    pub(crate) fn halved(self) -> Self {
        Self { span: Allele::new(self.weight() / 2.0 - SPAN_FLOOR), ..self }
    }

    fn copied(self, config: MutationConfig, prng: &mut Prng) -> Self {
        Self {
            west: copy_allele(self.west, config, prng),
            east: copy_allele(self.east, config, prng),
            north: copy_allele(self.north, config, prng),
            south: copy_allele(self.south, config, prng),
            span: copy_allele(self.span, config, prng),
        }
    }
}

/// Scalar traits that shape how an Evoly moves and deals with others.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Temperament {
    /// Speed and strength: faster, longer-lived in tar, wins fights - and burns
    /// its energy sooner.
    pub vitality: Allele,
    /// Readiness to attack an Evoly it touches.
    pub aggression: Allele,
    /// How much it holds with others of its kind: it spares them, and is defended
    /// by the community-minded around it.
    pub community: Allele,
    /// How sharply its course may change from one motor gene to the next, and how
    /// far its children's mutations reach.
    pub erraticism: Allele,
}

impl Temperament {
    /// Every trait at its lowest.
    pub const CALM: Self = Self {
        vitality: Allele::MIN,
        aggression: Allele::MIN,
        community: Allele::MIN,
        erraticism: Allele::MIN,
    };

    #[must_use]
    pub fn random(prng: &mut Prng) -> Self {
        Self {
            vitality: Allele::random(prng),
            aggression: Allele::random(prng),
            community: Allele::random(prng),
            erraticism: Allele::random(prng),
        }
    }

    fn copied(self, config: MutationConfig, prng: &mut Prng) -> Self {
        Self {
            vitality: copy_allele(self.vitality, config, prng),
            aggression: copy_allele(self.aggression, config, prng),
            community: copy_allele(self.community, config, prng),
            erraticism: copy_allele(self.erraticism, config, prng),
        }
    }
}

/// The complete heritable makeup of one Evoly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Genome {
    motor: Vec<MotorGene>,
    temperament: Temperament,
}

impl Genome {
    /// Builds a genome; an empty motor programme is replaced by one resting gene.
    #[must_use]
    pub fn new(motor: Vec<MotorGene>, temperament: Temperament) -> Self {
        if motor.is_empty() {
            let rest = MotorGene {
                west: Allele::MIN,
                east: Allele::MIN,
                north: Allele::MIN,
                south: Allele::MIN,
                span: Allele::MAX,
            };
            Self { motor: vec![rest], temperament }
        } else {
            Self { motor, temperament }
        }
    }

    /// A founder genome: every allele drawn uniformly at random.
    #[must_use]
    pub fn random(loci: LocusCount, prng: &mut Prng) -> Self {
        let motor = (0..loci.get()).map(|_| MotorGene::random(prng)).collect();
        Self::new(motor, Temperament::random(prng))
    }

    #[must_use]
    pub fn motor(&self) -> &[MotorGene] {
        &self.motor
    }

    #[must_use]
    pub const fn temperament(&self) -> Temperament {
        self.temperament
    }

    /// Index of the motor gene expressed at `phase` of the lifespan (`0.0` birth, `1.0` end).
    ///
    /// Genes play in order; each lasts its [`MotorGene::weight`] share of the
    /// lifespan, so a genome behaves the same whatever the lifespan length.
    #[must_use]
    pub fn gene_index_at(&self, phase: f32) -> usize {
        let total: f32 = self.motor.iter().map(|gene| gene.weight()).sum();
        let target = phase.clamp(0.0, 1.0) * total;
        let mut elapsed = 0.0_f32;
        for (index, gene) in self.motor.iter().enumerate() {
            elapsed += gene.weight();
            if target < elapsed {
                return index;
            }
        }
        self.motor.len().saturating_sub(1)
    }

    /// The thrust the gene at `index` gives when the course may change by at most
    /// `turn` on each axis from one gene to the next: the first gene steers as it
    /// says, every later one as far towards what it says as `turn` lets it. With a
    /// `turn` of 2 or more - the whole range of a thrust - every gene steers as it
    /// says.
    #[must_use]
    pub fn course_at(&self, index: usize, turn: f32) -> Vec2 {
        let wanted = |gene: &MotorGene| gene.thrust();
        if turn >= 2.0 {
            return self.motor.get(index).map_or(Vec2::ZERO, wanted);
        }
        let turn = turn.max(0.0);
        let mut genes = self.motor.iter().take(index.saturating_add(1)).map(wanted);
        let first = genes.next().unwrap_or(Vec2::ZERO);
        genes.fold(first, |course, next| {
            Vec2::new(
                course.x + (next.x - course.x).clamp(-turn, turn),
                course.y + (next.y - course.y).clamp(-turn, turn),
            )
        })
    }

    /// The motor gene expressed at `phase` of the lifespan.
    #[must_use]
    pub fn gene_at(&self, phase: f32) -> Option<&MotorGene> {
        self.motor.get(self.gene_index_at(phase))
    }

    /// Share of the lifespan the gene at `index` is expressed for, `0.0..=1.0`.
    #[must_use]
    pub fn span_share(&self, index: usize) -> f32 {
        let total = self.span_total();
        self.motor.get(index).map_or(0.0, |gene| gene.weight() / total)
    }

    /// The weights of all genes added up: what a gene's weight is a share of. Who
    /// asks for the share of many genes divides by this instead of asking each time.
    #[must_use]
    pub fn span_total(&self) -> f32 {
        self.motor.iter().map(|gene| gene.weight()).sum()
    }

    /// An offspring copy: every allele copied, each mutating with `config.rate`.
    #[must_use]
    pub fn mutated(&self, config: MutationConfig, prng: &mut Prng) -> Self {
        Self {
            motor: self.motor.iter().map(|gene| gene.copied(config, prng)).collect(),
            temperament: self.temperament.copied(config, prng),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gene(east: f32, span: f32) -> MotorGene {
        MotorGene {
            west: Allele::MIN,
            east: Allele::new(east),
            north: Allele::MIN,
            south: Allele::MIN,
            span: Allele::new(span),
        }
    }

    fn calm() -> Temperament {
        Temperament::CALM
    }

    #[test]
    fn locus_count_clamps() {
        assert_eq!(LocusCount::new(0), LocusCount::MIN, "zero loci clamps up");
        assert_eq!(LocusCount::new(200), LocusCount::MAX, "too many loci clamps down");
        assert_eq!(LocusCount::new(4).get(), 4, "in-range count is kept");
    }

    #[test]
    fn thrust_is_the_difference_of_opposed_drives() {
        let gene = MotorGene {
            west: Allele::new(0.25),
            east: Allele::new(1.0),
            north: Allele::new(0.5),
            south: Allele::new(0.5),
            span: Allele::MIN,
        };
        let thrust = gene.thrust();
        assert!((thrust.x - 0.75).abs() < 1e-6, "east minus west, got {}", thrust.x);
        assert!(thrust.y.abs() < 1e-6, "equal north and south cancel, got {}", thrust.y);
    }

    #[test]
    fn random_genome_has_requested_locus_count() {
        let mut prng = Prng::from_seed(1);
        let genome = Genome::random(LocusCount::new(5), &mut prng);
        assert_eq!(genome.motor().len(), 5, "motor programme length");
    }

    #[test]
    fn empty_motor_programme_gets_a_resting_gene() {
        let genome = Genome::new(Vec::new(), calm());
        assert_eq!(genome.motor().len(), 1, "one resting gene");
        assert_eq!(
            genome.gene_at(0.5).map(|g| g.thrust()),
            Some(Vec2::ZERO),
            "resting gene does not move"
        );
    }

    #[test]
    fn gene_at_follows_span_shares() {
        // Weights 0.05+0.95 = 1.0 and 0.05+0.45 = 0.5: the first gene owns the first two thirds.
        let genome = Genome::new(vec![gene(0.1, 0.95), gene(0.9, 0.45)], calm());
        let east_at = |phase: f32| genome.gene_at(phase).map(|g| g.east.get());
        assert_eq!(east_at(0.0), Some(0.1), "birth expresses the first gene");
        assert_eq!(east_at(0.6), Some(0.1), "still the first gene before two thirds");
        assert_eq!(east_at(0.7), Some(0.9), "second gene after two thirds");
        assert_eq!(east_at(1.0), Some(0.9), "end of life expresses the last gene");
        assert_eq!(east_at(7.0), Some(0.9), "phase beyond 1 clamps to the last gene");
        assert_eq!(east_at(-1.0), Some(0.1), "negative phase clamps to the first gene");
    }

    #[test]
    fn gene_index_and_span_share_agree_with_gene_at() {
        let genome = Genome::new(vec![gene(0.1, 0.95), gene(0.9, 0.45)], calm());
        assert_eq!(genome.gene_index_at(0.0), 0, "first gene at birth");
        assert_eq!(genome.gene_index_at(0.9), 1, "second gene late in life");
        assert!((genome.span_share(0) - 2.0 / 3.0).abs() < 1e-6, "first gene owns two thirds");
        assert!((genome.span_share(1) - 1.0 / 3.0).abs() < 1e-6, "second gene owns one third");
        assert!(genome.span_share(9).abs() < 1e-6, "an index beyond the programme has no share");
    }

    #[test]
    fn genome_survives_a_serde_round_trip() {
        let mut prng = Prng::from_seed(8);
        let genome = Genome::random(LocusCount::new(3), &mut prng);
        let json = serde_json::to_string(&genome).unwrap();
        assert_eq!(serde_json::from_str::<Genome>(&json).unwrap(), genome, "round trip");
        assert_eq!(
            serde_json::from_str::<LocusCount>("201").unwrap(),
            LocusCount::MAX,
            "locus count is clamped"
        );
    }

    #[test]
    fn mutated_without_mutation_is_a_clone() {
        let mut prng = Prng::from_seed(3);
        let genome = Genome::random(LocusCount::new(4), &mut prng);
        assert_eq!(genome.mutated(MutationConfig::NONE, &mut prng), genome, "rate 0 clones");
    }

    #[test]
    fn mutated_keeps_shape_and_drifts_slightly() {
        let mut prng = Prng::from_seed(4);
        let genome = Genome::random(LocusCount::new(8), &mut prng);
        let child = genome.mutated(MutationConfig { rate: 1.0, step: 0.05 }, &mut prng);
        assert_eq!(child.motor().len(), genome.motor().len(), "locus count is inherited");
        assert_ne!(child, genome, "rate 1 changes the genome");
        let max_shift = genome
            .motor()
            .iter()
            .zip(child.motor())
            .map(|(parent, kid)| (parent.east.get() - kid.east.get()).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_shift < 0.2, "mutation must be gradual, max shift {max_shift}");
    }

    #[test]
    fn a_limited_turn_lets_the_course_follow_the_genes_only_so_fast() {
        let east = gene(1.0, 0.5);
        let west = MotorGene { west: Allele::MAX, east: Allele::MIN, ..east };
        let genome = Genome::new(vec![east, west, west, west], calm());
        for index in 0..4 {
            assert_eq!(
                genome.course_at(index, 2.0),
                genome.motor()[index].thrust(),
                "gene {index}: with the whole range to turn, every gene steers as it says"
            );
        }
        let xs: Vec<f32> = (0..4).map(|index| genome.course_at(index, 0.5).x).collect();
        assert_eq!(xs, vec![1.0, 0.5, 0.0, -0.5], "half a thrust per gene: east fades into west");
        assert!(
            (genome.course_at(3, 0.0).x - 1.0).abs() < f32::EPSILON,
            "no turn: the first gene for life"
        );
        assert!(
            (genome.course_at(9, 0.5).x + 0.5).abs() < f32::EPSILON,
            "past the end: where it got to"
        );
    }
}
