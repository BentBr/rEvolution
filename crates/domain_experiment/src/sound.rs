//! What an experiment may hold. A saved experiment comes from a file, and a file can
//! come from anywhere: before it is used, every setting has to lie within the bounds
//! the setup allows, its habitats have to be valid and nothing in it may be larger
//! than an experiment can make it.

use domain_genetics::{Genome, LocusCount};
use domain_habitat::HabitatFlaw;
use domain_simulation::Generation;

use crate::{Experiment, ExperimentConfig, HabitatChoice, Motion};

/// The smallest and the largest value of every setting that is a number. The setup
/// form offers exactly these.
pub mod limits {
    pub const FOUNDERS: (u32, u32) = (10, 1000);
    pub const CAPACITY: (u32, u32) = (10, 2000);
    pub const BROOD: (u32, u32) = (1, 8);
    /// In seconds.
    pub const LIFESPAN: (u32, u32) = (5, 120);
    /// The largest mutation step, as a share of the range of an allele.
    pub const MUTATION_STEP: f32 = 0.5;
    /// The most Evolies an experiment ever holds at once.
    pub const POPULATION: usize = 2000;
    /// The most deeds the history of an experiment is read with.
    pub const HISTORY: usize = 100_000;
}

/// Why an experiment cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsound {
    /// One of its habitats breaks a rule.
    Habitat(HabitatFlaw),
    /// The named setting lies outside what an experiment can be set to.
    Setting(&'static str),
    /// More Evolies than an experiment can hold, or a genome no birth can make.
    Population,
    /// A longer history than any experiment has.
    History,
}

impl std::fmt::Display for Unsound {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Habitat(flaw) => write!(out, "a habitat is not valid ({flaw:?})"),
            Self::Setting(name) => write!(out, "the setting '{name}' is out of range"),
            Self::Population => write!(out, "the population is not one an experiment can have"),
            Self::History => write!(out, "the history is longer than an experiment can have"),
        }
    }
}

fn within(value: u32, (least, most): (u32, u32), name: &'static str) -> Result<(), Unsound> {
    if (least..=most).contains(&value) { Ok(()) } else { Err(Unsound::Setting(name)) }
}

/// A share: `0.0..=most`. Not-a-number lies in no range.
fn share(value: f32, most: f32, name: &'static str) -> Result<(), Unsound> {
    if (0.0..=most).contains(&value) { Ok(()) } else { Err(Unsound::Setting(name)) }
}

fn habitat(choice: &HabitatChoice) -> Result<(), Unsound> {
    match choice {
        HabitatChoice::Preset(_) => Ok(()),
        HabitatChoice::Custom { habitat, .. } => habitat.validate().map_err(Unsound::Habitat),
    }
}

/// Whether a birth can make `genome`: at least one motor gene, at most the limit.
fn is_born(genome: &Genome) -> bool {
    (1..=usize::from(LocusCount::MAX.get())).contains(&genome.motor().len())
}

fn population(genomes: &[Genome]) -> Result<(), Unsound> {
    if genomes.len() <= limits::POPULATION && genomes.iter().all(is_born) {
        Ok(())
    } else {
        Err(Unsound::Population)
    }
}

impl ExperimentConfig {
    /// Checks that every setting lies within what the setup allows.
    ///
    /// # Errors
    /// The first setting that does not, or the flaw of its habitat.
    pub fn check(&self) -> Result<(), Unsound> {
        let reproduction = &self.reproduction;
        within(self.founders, limits::FOUNDERS, "founders")?;
        within(reproduction.carrying_capacity, limits::CAPACITY, "carrying capacity")?;
        within(reproduction.max_brood, limits::BROOD, "offspring")?;
        within(self.lifespan_seconds, limits::LIFESPAN, "lifespan")?;
        share(reproduction.mutation.rate, 1.0, "mutation rate")?;
        share(reproduction.mutation.step, limits::MUTATION_STEP, "mutation step")?;
        share(reproduction.growth.chance, 1.0, "gene gain")?;
        share(reproduction.deletion, 1.0, "gene loss")?;
        share(reproduction.erraticism, 1.0, "erraticism")?;
        share(self.traits.vitality, 1.0, "vitality")?;
        share(self.traits.erraticism, 1.0, "erraticism")?;
        share(self.traits.community, 1.0, "community")?;
        share(self.traits.aggression, 1.0, "aggression")?;
        share(self.motion.refuge_pace, 1.0, "pace in the refuge")?;
        if !(Motion::SLOWEST..=Motion::FASTEST).contains(&self.motion.speed) {
            return Err(Unsound::Setting("top speed"));
        }
        habitat(&self.habitat)
    }
}

impl Experiment {
    /// Checks everything a file could have put into this experiment: the settings
    /// (also those that wait for the next birth), every habitat, the size of every
    /// population and of every genome, the length of the history.
    ///
    /// # Errors
    /// The first thing that no experiment of this game can hold.
    pub fn check(&self) -> Result<(), Unsound> {
        self.config.check()?;
        self.habitat.validate().map_err(Unsound::Habitat)?;
        population(&self.population)?;
        for start in [&self.born, &self.culled, &self.full, &self.kept].into_iter().flatten() {
            population(&start.population)?;
        }
        if let Some(wanted) = &self.retuning {
            wanted.check()?;
        }
        if let Some(choice) = &self.moving {
            habitat(choice)?;
        }
        if let Some((_, founders)) = &self.settling {
            population(founders)?;
        }
        if let Some(founders) = &self.founding {
            population(&founders.evolies)?;
        }
        if self.history.len() > limits::HISTORY {
            return Err(Unsound::History);
        }
        Ok(())
    }

    /// Whether `generation` is one this experiment could have on screen: no more
    /// Evolies than a population holds, each with a genome a birth can make.
    #[must_use]
    pub fn admits(generation: &Generation) -> bool {
        let evolies = generation.evolies();
        evolies.len() <= limits::POPULATION && evolies.iter().all(|evoly| is_born(evoly.genome()))
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::{MutationConfig, TraitImpact};
    use domain_habitat::{Habitat, HabitatId};
    use domain_math::{Rect, Vec2};
    use domain_selection::Reproduction;

    use super::*;

    #[test]
    fn the_standard_experiment_and_one_that_ran_are_sound() {
        assert_eq!(ExperimentConfig::default().check(), Ok(()), "the standard settings");
        let mut experiment = Experiment::new(ExperimentConfig::default());
        assert_eq!(experiment.check(), Ok(()), "a new experiment");
        experiment.preserve(true);
        experiment.move_to(HabitatId::Chicane.into());
        let generation = experiment.begin();
        assert!(Experiment::admits(&generation), "the generation it begins");
        experiment.conclude(generation);
        assert_eq!(experiment.check(), Ok(()), "also after it ran, preserved and moved");
    }

    #[test]
    fn a_setting_outside_what_the_setup_allows_is_refused() {
        let standard = ExperimentConfig::default();
        let breeding =
            |reproduction: Reproduction| ExperimentConfig { reproduction, ..standard.clone() };
        let cases = [
            (ExperimentConfig { founders: 9, ..standard.clone() }, "founders"),
            (ExperimentConfig { founders: 1_000_000, ..standard.clone() }, "founders"),
            (ExperimentConfig { lifespan_seconds: 0, ..standard.clone() }, "lifespan"),
            (ExperimentConfig { lifespan_seconds: 100_000, ..standard.clone() }, "lifespan"),
            (
                breeding(Reproduction { carrying_capacity: 4_000_000, ..standard.reproduction }),
                "carrying capacity",
            ),
            (breeding(Reproduction { max_brood: 0, ..standard.reproduction }), "offspring"),
            (
                breeding(Reproduction {
                    mutation: MutationConfig { rate: f32::NAN, step: 0.05 },
                    ..standard.reproduction
                }),
                "mutation rate",
            ),
            (
                breeding(Reproduction {
                    mutation: MutationConfig { rate: 0.1, step: 3.0 },
                    ..standard.reproduction
                }),
                "mutation step",
            ),
            (
                ExperimentConfig {
                    traits: TraitImpact { aggression: -1.0, ..TraitImpact::FULL },
                    ..standard.clone()
                },
                "aggression",
            ),
            (
                ExperimentConfig {
                    motion: Motion { speed: 50.0, refuge_pace: 1.0 },
                    ..standard.clone()
                },
                "top speed",
            ),
            (
                ExperimentConfig {
                    motion: Motion { speed: 1.0, refuge_pace: f32::INFINITY },
                    ..standard.clone()
                },
                "pace in the refuge",
            ),
        ];
        for (config, name) in cases {
            assert_eq!(config.check(), Err(Unsound::Setting(name)), "{name}");
        }
    }

    #[test]
    fn a_habitat_that_breaks_a_rule_is_refused_wherever_it_hides() {
        let rect = |x0, y0, x1, y1| Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1));
        // The refuge lies outside the bounds.
        let broken = Habitat::new(
            rect(0.0, 0.0, 400.0, 200.0),
            rect(10.0, 10.0, 90.0, 190.0),
            rect(500.0, 10.0, 590.0, 190.0),
            Vec::new(),
            Vec::new(),
        );
        let flaw = broken.validate().expect_err("not a valid habitat");
        let choice = HabitatChoice::Custom { name: "Trap".to_owned(), habitat: broken };
        let config = ExperimentConfig { habitat: choice.clone(), ..ExperimentConfig::default() };
        assert_eq!(config.check(), Err(Unsound::Habitat(flaw)), "in the settings");
        let mut moving = Experiment::new(ExperimentConfig::default());
        moving.move_to(choice);
        assert_eq!(moving.check(), Err(Unsound::Habitat(flaw)), "waiting for the next birth");
    }

    #[test]
    fn too_many_evolies_or_a_genome_no_birth_makes_are_refused() {
        let founders = Experiment::new(ExperimentConfig::default()).genomes().to_vec();
        let crowd: Vec<Genome> =
            founders.iter().cycle().take(limits::POPULATION + 1).cloned().collect();
        let mut crowded = Experiment::new(ExperimentConfig::default());
        crowded.resettle("Crowd", crowd);
        assert_eq!(crowded.check(), Err(Unsound::Population), "more than any population");
        let first = founders.first().expect("a founder");
        let gene = *first.motor().first().expect("a motor gene");
        let long = Genome::new(vec![gene; 101], first.temperament());
        let mut bloated = Experiment::new(ExperimentConfig::default());
        bloated.resettle("Bloated", vec![long]);
        assert_eq!(bloated.check(), Err(Unsound::Population), "more genes than a genome holds");
    }
}
