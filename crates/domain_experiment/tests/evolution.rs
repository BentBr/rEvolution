//! Integration: the crates together actually evolve a population.
//!
//! These tests are the proof of the concept: with nothing but culling,
//! fair-share reproduction and small mutations, survival goes up.

use domain_chronicle::GenerationRecord;
use domain_experiment::{Experiment, ExperimentConfig};
use domain_habitat::HabitatId;
use domain_selection::Reproduction;

fn config(habitat: HabitatId, seed: u64) -> ExperimentConfig {
    ExperimentConfig {
        seed,
        habitat: habitat.into(),
        founders: 100,
        reproduction: Reproduction { carrying_capacity: 200, ..Reproduction::default() },
        ..ExperimentConfig::default()
    }
}

fn run(config: ExperimentConfig, generations: u32) -> Experiment {
    let mut experiment = Experiment::new(config);
    for _ in 0..generations {
        experiment.advance();
    }
    experiment
}

#[test]
fn the_same_seed_replays_the_same_evolution() {
    let a = run(config(HabitatId::TheWall, 7), 15);
    let b = run(config(HabitatId::TheWall, 7), 15);
    assert_eq!(a.chronicle(), b.chronicle(), "an experiment is fully determined by its config");
}

#[test]
fn different_seeds_take_different_paths() {
    let a = run(config(HabitatId::OpenPlain, 1), 10);
    let b = run(config(HabitatId::OpenPlain, 2), 10);
    assert_ne!(a.chronicle(), b.chronicle(), "seeds 1 and 2 should not evolve identically");
}

#[test]
fn survival_improves_on_the_open_plain() {
    let experiment = run(config(HabitatId::OpenPlain, 3), 40);
    let records = experiment.chronicle().records();
    let first = records.first().map(GenerationRecord::survival_rate).unwrap();
    let last = records.last().map(GenerationRecord::survival_rate).unwrap();
    assert!(last > first, "survival should rise: generation 1 {first}, generation 40 {last}");
    assert!(last > 0.8, "after 40 generations most Evolies reach the refuge, got {last}");
}

#[test]
fn the_population_never_exceeds_carrying_capacity() {
    let experiment = run(config(HabitatId::OpenPlain, 5), 30);
    for record in experiment.chronicle().records() {
        assert!(
            record.population <= 200,
            "generation {} has {} Evolies",
            record.generation,
            record.population
        );
        assert_eq!(
            record.survivors + record.perished + record.eaten,
            record.population,
            "generation {}: every Evoly has exactly one fate",
            record.generation
        );
    }
}

#[test]
fn every_built_in_habitat_can_be_adapted_to() {
    for habitat in HabitatId::ALL {
        let adapted = (1..=5).any(|seed| {
            let experiment = run(config(habitat, seed), 150);
            experiment.chronicle().records().iter().any(|record| record.survival_rate() > 0.5)
        });
        assert!(
            adapted,
            "{}: no seed in 1..=5 got half the population home within 150 generations",
            habitat.name()
        );
    }
}
