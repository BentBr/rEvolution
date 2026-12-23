//! An experiment: one population evolving through consecutive generations in
//! one habitat, from one seed.
//!
//! The loop is `begin` (birth) -> step the [`Generation`] to its end -> `conclude`
//! (cull, record, reproduce). The windowed game steps a generation tick by tick
//! between `begin` and `conclude`; the headless runner uses [`Experiment::advance`],
//! which does all three at once. Both produce the identical chronicle.

use domain_chronicle::{Chronicle, GenerationRecord};
use domain_genetics::{Genome, LocusCount};
use domain_habitat::{Habitat, HabitatId};
use domain_math::count;
use domain_prng::Prng;
use domain_selection::{Reproduction, offspring};
use domain_simulation::{Generation, Lifecycle};

/// Simulation ticks per simulated second.
pub const TICKS_PER_SECOND: u32 = 30;
/// Distance per tick at full thrust. Must stay below the thinnest barrier (40).
pub const STRIDE: f32 = 6.0;

/// Everything that defines an experiment. Same config, same evolution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExperimentConfig {
    pub seed: u64,
    pub habitat: HabitatId,
    /// Size of the founder population (generation 1) and of every recolonisation.
    pub founders: u32,
    /// Motor genes per genome: the Evolies' degrees of freedom.
    pub loci: LocusCount,
    /// Length of one generation in simulated seconds.
    pub lifespan_seconds: u32,
    pub reproduction: Reproduction,
}

impl Default for ExperimentConfig {
    fn default() -> Self {
        Self {
            seed: 1,
            habitat: HabitatId::TheWall,
            founders: 100,
            loci: LocusCount::new(4),
            lifespan_seconds: 20,
            reproduction: Reproduction::default(),
        }
    }
}

impl ExperimentConfig {
    #[must_use]
    pub const fn lifecycle(&self) -> Lifecycle {
        Lifecycle {
            lifespan_ticks: self.lifespan_seconds.saturating_mul(TICKS_PER_SECOND),
            stride: STRIDE,
        }
    }
}

/// A running experiment.
#[derive(Debug, Clone, PartialEq)]
pub struct Experiment {
    config: ExperimentConfig,
    habitat: Habitat,
    prng: Prng,
    population: Vec<Genome>,
    chronicle: Chronicle,
}

fn found(config: &ExperimentConfig, prng: &mut Prng) -> Vec<Genome> {
    (0..config.founders).map(|_| Genome::random(config.loci, prng)).collect()
}

impl Experiment {
    #[must_use]
    pub fn new(config: ExperimentConfig) -> Self {
        let mut prng = Prng::from_seed(config.seed);
        let population = found(&config, &mut prng);
        Self {
            config,
            habitat: config.habitat.build(),
            prng,
            population,
            chronicle: Chronicle::new(),
        }
    }

    #[must_use]
    pub const fn config(&self) -> &ExperimentConfig {
        &self.config
    }

    #[must_use]
    pub const fn habitat(&self) -> &Habitat {
        &self.habitat
    }

    #[must_use]
    pub const fn chronicle(&self) -> &Chronicle {
        &self.chronicle
    }

    /// Size of the population waiting to be born into the next generation.
    #[must_use]
    pub fn population(&self) -> u32 {
        count(self.population.len())
    }

    /// 1-based number of the generation that `begin` would start.
    #[must_use]
    pub fn upcoming_generation(&self) -> u32 {
        self.chronicle.generations().saturating_add(1)
    }

    /// Births the waiting population into the nursery.
    #[must_use]
    pub fn begin(&mut self) -> Generation {
        Generation::spawn(
            self.population.clone(),
            &self.habitat,
            self.config.lifecycle(),
            &mut self.prng,
        )
    }

    /// Culls a generation, records it and breeds the next population.
    ///
    /// On extinction the habitat is *recolonised* by fresh random founders, so a
    /// long unattended run never just stops; the chronicle keeps the extinction.
    pub fn conclude(&mut self, generation: Generation) -> GenerationRecord {
        let population = count(generation.evolies().len());
        let verdict = generation.conclude();
        let record = GenerationRecord {
            generation: self.upcoming_generation(),
            population,
            capacity: self.config.reproduction.carrying_capacity,
            survivors: count(verdict.survivors.len()),
            perished: verdict.perished,
            eaten: verdict.eaten,
        };
        self.chronicle.record(record);
        let parents: Vec<Genome> =
            verdict.survivors.into_iter().map(|survivor| survivor.genome).collect();
        self.population = if parents.is_empty() {
            found(&self.config, &mut self.prng)
        } else {
            offspring(&parents, &self.config.reproduction, &mut self.prng)
        };
        record
    }

    /// Runs one whole generation without stopping: birth, lifespan, cull, reproduction.
    pub fn advance(&mut self) -> GenerationRecord {
        let mut generation = self.begin();
        generation.run_to_end(&self.habitat);
        self.conclude(generation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small(habitat: HabitatId) -> ExperimentConfig {
        ExperimentConfig {
            habitat,
            founders: 30,
            lifespan_seconds: 12,
            reproduction: Reproduction { carrying_capacity: 60, ..Reproduction::default() },
            ..ExperimentConfig::default()
        }
    }

    #[test]
    fn default_lifecycle_converts_seconds_to_ticks() {
        let lifecycle = ExperimentConfig::default().lifecycle();
        assert_eq!(lifecycle.lifespan_ticks, 600, "20 s at 30 ticks per second");
    }

    #[test]
    fn a_new_experiment_holds_the_founder_population() {
        let experiment = Experiment::new(small(HabitatId::OpenPlain));
        assert_eq!(experiment.population(), 30, "founders");
        assert_eq!(experiment.upcoming_generation(), 1, "generation numbering is 1-based");
        assert_eq!(experiment.chronicle().generations(), 0, "nothing recorded yet");
    }

    #[test]
    fn advance_records_a_consistent_generation() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let record = experiment.advance();
        assert_eq!(record.generation, 1, "first generation");
        assert_eq!(record.population, 30, "everyone was born");
        assert_eq!(
            record.survivors.saturating_add(record.deaths()),
            record.population,
            "survivors + deaths = population"
        );
        assert_eq!(
            experiment.chronicle().latest(),
            Some(&record),
            "the record is in the chronicle"
        );
        assert_eq!(experiment.upcoming_generation(), 2, "the next generation is queued");
    }

    #[test]
    fn stepping_manually_matches_advance() {
        let mut stepped = Experiment::new(small(HabitatId::OpenPlain));
        let mut advanced = stepped.clone();
        let mut generation = stepped.begin();
        while !generation.is_finished() {
            generation.step(stepped.habitat());
        }
        assert_eq!(
            stepped.conclude(generation),
            advanced.advance(),
            "windowed and headless paths agree"
        );
        assert_eq!(stepped, advanced, "and leave the experiment in the same state");
    }

    #[test]
    fn extinction_recolonises_with_fresh_founders() {
        // A lifespan of zero ticks: nobody can reach the refuge.
        let config = ExperimentConfig { lifespan_seconds: 0, ..small(HabitatId::OpenPlain) };
        let mut experiment = Experiment::new(config);
        let record = experiment.advance();
        assert!(record.is_extinction(), "nobody survives a zero-length lifespan");
        assert_eq!(experiment.population(), 30, "fresh founders recolonise the habitat");
        assert_eq!(experiment.chronicle().extinctions(), 1, "the chronicle remembers");
    }
}
