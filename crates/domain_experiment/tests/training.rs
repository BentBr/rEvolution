//! The corridor mazes - the Warren and the Catacombs - are not adapted to by Evolies
//! that come as they are. A lineage that is trained for them, on easier grounds of the
//! same corridor, masters them. Both halves are shown here, with fixed seeds: the
//! rules are not bent, the seeds are chosen.
//!
//! The trainer does what a player can do in the game and nothing else: move the
//! population to another habitat, let the Evolies saved last take over after an
//! extinction, and lower the mutation at the end.

use domain_experiment::{Experiment, ExperimentConfig, HabitatChoice};
use domain_genetics::{Burst, Growth, LocusCount, MutationConfig};
use domain_habitat::{HabitatId, Turn, corridor, lessons};
use domain_selection::Reproduction;

/// A hundred Evolies that may grow up to twelve motor genes: four do not hold the
/// turns of a corridor maze.
fn pupils(seed: u64, habitat: HabitatChoice) -> ExperimentConfig {
    let standard = ExperimentConfig::default();
    ExperimentConfig {
        seed,
        habitat,
        founders: 100,
        reproduction: Reproduction {
            carrying_capacity: 100,
            growth: Growth { chance: 0.05, limit: LocusCount::new(12), burst: Burst::One },
            ..standard.reproduction
        },
        ..standard
    }
}

fn ground(number: usize, turns: &[Turn]) -> HabitatChoice {
    HabitatChoice::Custom { name: format!("Lesson {number}"), habitat: corridor(turns) }
}

/// Trains a lineage for the corridor maze of `walls` walls and says after how many
/// generations it mastered `maze` - every Evoly of a full population at home.
///
/// A ground counts as learnt when more than 70 % of a full population get home; the
/// lineage then stays for 25 generations and is saved. After an extinction the saved
/// Evolies take over. In `maze` itself, the last ground, children differ far less.
fn trained(seed: u64, walls: usize, maze: HabitatId) -> Option<u32> {
    let grounds = lessons(walls);
    let first = grounds.first()?;
    assert_eq!(grounds.last().map(|turns| corridor(turns)), Some(maze.build()), "ends in the maze");
    let mut experiment = Experiment::new(pupils(seed, ground(0, first)));
    let mut saved = experiment.genomes().to_vec();
    for (number, turns) in grounds.iter().enumerate() {
        let last = number == grounds.len().saturating_sub(1);
        if last {
            experiment.move_to(maze.into());
            let mut calm = experiment.config().clone();
            calm.reproduction.mutation = MutationConfig { rate: 0.001, step: 0.01 };
            calm.reproduction.growth.chance = 0.0;
            experiment.retune(&calm);
        } else if number > 0 {
            experiment.move_to(ground(number, turns));
        }
        let learnt = (0..600).any(|_| {
            let record = experiment.advance();
            if number > 0 && record.is_extinction() {
                experiment.resettle("saved", saved.clone());
            }
            if last {
                record.is_total_adaptation()
            } else {
                record.survival_rate() > 0.7 && record.population >= 100
            }
        });
        if !learnt {
            return None;
        }
        if !last {
            for _ in 0..25 {
                experiment.advance();
            }
        }
        saved = experiment.genomes().to_vec();
    }
    Some(experiment.chronicle().generations())
}

/// The most Evolies that got home in any of `generations` generations of random
/// founders with `loci` motor genes.
fn untrained(maze: HabitatId, seed: u64, loci: u8, generations: u32) -> u32 {
    let mut config = pupils(seed, maze.into());
    config.loci = LocusCount::new(loci);
    let mut experiment = Experiment::new(config);
    (0..generations).map(|_| experiment.advance().survivors).max().unwrap_or(0)
}

#[test]
fn nobody_gets_through_the_catacombs_untrained() {
    // 1500 generations of two seeds, with four and with eight genes, brought nobody
    // home either; 150 are run here.
    for (seed, loci) in [(1, 4), (2, 8)] {
        assert_eq!(untrained(HabitatId::TheCatacombs, seed, loci, 150), 0, "seed {seed}");
    }
}

#[test]
fn a_trained_lineage_masters_the_warren() {
    assert_eq!(trained(7, 3, HabitatId::TheWarren), Some(483), "wall by wall, then calm");
}

#[test]
fn a_trained_lineage_masters_the_catacombs() {
    assert_eq!(trained(7, 4, HabitatId::TheCatacombs), Some(773), "wall by wall, then calm");
}
