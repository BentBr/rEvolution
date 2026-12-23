//! An experiment: one population evolving through consecutive generations in
//! one habitat, from one seed.
//!
//! The loop is `begin` (birth) -> step the [`Generation`] to its end -> `conclude`
//! (cull, record, reproduce). The windowed game steps a generation tick by tick
//! between `begin` and `conclude`; the headless runner uses [`Experiment::advance`],
//! which does all three at once. Both produce the identical chronicle.

mod config;

pub use config::{ExperimentConfig, HabitatChoice};
use domain_census::Census;
use domain_chronicle::{Chronicle, GenerationRecord};
use domain_genetics::Genome;
use domain_habitat::Habitat;
use domain_math::count;
use domain_prng::Prng;
use domain_selection::offspring;
use domain_simulation::Generation;
use serde::{Deserialize, Serialize};

/// Simulation ticks per simulated second.
pub const TICKS_PER_SECOND: u32 = 30;
/// Distance per tick at full thrust. Must stay below the thinnest barrier (40).
pub const STRIDE: f32 = 6.0;

/// A running experiment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    config: ExperimentConfig,
    habitat: Habitat,
    prng: Prng,
    population: Vec<Genome>,
    chronicle: Chronicle,
    /// Census of the survivors of the latest generation; `None` before the first cull and after an extinction.
    #[serde(default)]
    survivors: Option<Census>,
}

fn found(config: &ExperimentConfig, prng: &mut Prng) -> Vec<Genome> {
    (0..config.founders).map(|_| Genome::random(config.loci, prng)).collect()
}

impl Experiment {
    #[must_use]
    pub fn new(config: ExperimentConfig) -> Self {
        let mut prng = Prng::from_seed(config.seed);
        let population = found(&config, &mut prng);
        let habitat = config.habitat.build();
        Self { config, habitat, prng, population, chronicle: Chronicle::new(), survivors: None }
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

    /// What the survivors of the latest generation look like: the range of genomes that made it.
    #[must_use]
    pub const fn survivor_census(&self) -> Option<&Census> {
        self.survivors.as_ref()
    }

    /// 1-based number of the upcoming generation within the current lineage.
    ///
    /// An extinction ends a lineage: the recolonising founders start again at generation 1.
    #[must_use]
    pub fn lineage_generation(&self) -> u32 {
        self.chronicle.lineage_generations().saturating_add(1)
    }

    /// Size of the population waiting to be born into the next generation.
    #[must_use]
    pub fn population(&self) -> u32 {
        count(self.population.len())
    }

    /// 1-based number of the generation that `begin` would start, counted over all lineages.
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
        self.survivors = Census::of(verdict.survivors.iter().map(|survivor| &survivor.genome));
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
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;

    fn small(habitat: HabitatId) -> ExperimentConfig {
        ExperimentConfig {
            habitat: habitat.into(),
            founders: 30,
            lifespan_seconds: 12,
            reproduction: Reproduction { carrying_capacity: 60, ..Reproduction::default() },
            ..ExperimentConfig::default()
        }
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
        assert_eq!(experiment.lineage_generation(), 1, "the new lineage starts at generation 1");
        assert_eq!(experiment.upcoming_generation(), 2, "the overall count keeps running");
        assert_eq!(experiment.survivor_census(), None, "nobody survived to be counted");
    }

    #[test]
    fn the_survivor_census_describes_who_made_it() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        assert_eq!(experiment.survivor_census(), None, "no cull yet");
        // Founders are random: advance until a generation gets somebody home.
        let record = (0..30).map(|_| experiment.advance()).find(|record| record.survivors > 0);
        let record =
            record.expect("somebody reaches the refuge on the open plain within 30 generations");
        let census = experiment.survivor_census().unwrap();
        assert_eq!(census.count, record.survivors, "one genome per survivor");
        assert_eq!(census.loci.len(), 4, "the default four loci");
    }

    #[test]
    fn an_experiment_survives_a_serde_round_trip_mid_run() {
        let mut experiment = Experiment::new(small(HabitatId::TheMire));
        experiment.advance();
        let json = serde_json::to_string(&experiment).unwrap();
        let mut restored: Experiment = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, experiment, "the restored experiment is identical");
        assert_eq!(restored.advance(), experiment.advance(), "and evolves identically from there");
    }
}
