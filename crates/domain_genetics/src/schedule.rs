//! A genome laid out for playing: which gene is expressed when, and where each gene
//! steers, worked out once instead of at every tick.
//!
//! [`Genome::gene_index_at`] adds up the shares of all genes and [`Genome::course_at`]
//! walks every gene up to the one that plays - at every tick of every Evoly. A
//! [`Schedule`] holds the same sums and the same courses, computed in the same order,
//! so what it answers is the same to the last bit.

use domain_math::Vec2;

use crate::Genome;

/// The motor programme of one genome for one `turn` (see [`Genome::course_at`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    turn: f32,
    /// The shares of all genes, added up as [`Genome::gene_index_at`] adds them.
    total: f32,
    /// Where each gene ends on that scale.
    ends: Vec<f32>,
    /// The thrust each gene gives, as [`Genome::course_at`] says.
    courses: Vec<Vec2>,
}

impl Genome {
    /// This genome laid out for playing with the given `turn`.
    #[must_use]
    pub fn schedule(&self, turn: f32) -> Schedule {
        let total: f32 = self.motor().iter().map(|gene| gene.weight()).sum();
        let mut elapsed = 0.0_f32;
        let ends = self
            .motor()
            .iter()
            .map(|gene| {
                elapsed += gene.weight();
                elapsed
            })
            .collect();
        let courses = if turn >= 2.0 {
            self.motor().iter().map(|gene| gene.thrust()).collect()
        } else {
            let turn = turn.max(0.0);
            let mut course = None;
            self.motor()
                .iter()
                .map(|gene| {
                    let next = gene.thrust();
                    let steered = course.map_or(next, |course: Vec2| {
                        Vec2::new(
                            course.x + (next.x - course.x).clamp(-turn, turn),
                            course.y + (next.y - course.y).clamp(-turn, turn),
                        )
                    });
                    course = Some(steered);
                    steered
                })
                .collect()
        };
        Schedule { turn, total, ends, courses }
    }
}

impl Schedule {
    /// Whether this schedule was laid out for exactly this `turn`.
    #[must_use]
    pub const fn is_for(&self, turn: f32) -> bool {
        self.turn.to_bits() == turn.to_bits()
    }

    /// What [`Genome::gene_index_at`] says. Every share is positive, so the ends rise
    /// and the first one beyond the target is found by halving.
    #[must_use]
    pub fn gene_index_at(&self, phase: f32) -> usize {
        let target = phase.clamp(0.0, 1.0) * self.total;
        let index = self.ends.partition_point(|end| target >= *end);
        index.min(self.ends.len().saturating_sub(1))
    }

    /// What [`Genome::course_at`] says for the turn of this schedule.
    #[must_use]
    pub fn course_at(&self, index: usize) -> Vec2 {
        // Beyond the last gene a course that is limited stays where the last gene left
        // it; one that is not limited has nothing to say there.
        let beyond = if self.turn >= 2.0 { None } else { self.courses.last() };
        self.courses.get(index).or(beyond).copied().unwrap_or(Vec2::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use domain_prng::Prng;

    use super::*;
    use crate::LocusCount;

    #[test]
    fn a_schedule_answers_exactly_what_the_genome_answers() {
        let mut prng = Prng::from_seed(11);
        for loci in [1, 2, 4, 9, 33, 100] {
            for turn in [0.0, 0.05, 0.3, 1.0, 1.999, 2.0, 2.5] {
                let genome = Genome::random(LocusCount::new(loci), &mut prng);
                let schedule = genome.schedule(turn);
                assert!(schedule.is_for(turn), "laid out for this turn");
                assert!(!schedule.is_for(turn + 0.01), "and for no other");
                for tick in 0..=1200_u16 {
                    let phase = f32::from(tick) / 1200.0;
                    let index = genome.gene_index_at(phase);
                    assert_eq!(schedule.gene_index_at(phase), index, "{loci} genes, phase {phase}");
                }
                for index in 0..usize::from(loci) + 2 {
                    let (slow, fast) = (genome.course_at(index, turn), schedule.course_at(index));
                    assert_eq!(
                        (fast.x.to_bits(), fast.y.to_bits()),
                        (slow.x.to_bits(), slow.y.to_bits()),
                        "{loci} genes, turn {turn}, gene {index}: the same to the last bit"
                    );
                }
            }
        }
    }

    #[test]
    fn a_phase_outside_a_life_plays_the_first_or_the_last_gene() {
        let genome = Genome::random(LocusCount::new(5), &mut Prng::from_seed(3));
        let schedule = genome.schedule(2.0);
        for phase in [-1.0, 0.0, 1.0, 7.0] {
            assert_eq!(schedule.gene_index_at(phase), genome.gene_index_at(phase), "phase {phase}");
        }
        assert_eq!(schedule.gene_index_at(-1.0), 0, "before birth: the first");
        assert_eq!(schedule.gene_index_at(7.0), 4, "after the end: the last");
    }
}
