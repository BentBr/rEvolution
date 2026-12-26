//! The mazes - the Warren, the Catacombs and the Minotaur - are not adapted to by Evolies
//! that come as they are. A lineage that is trained for them, on easier grounds of the
//! same kind, masters them. Both halves are shown here, with fixed seeds: the
//! rules are not bent, the seeds are chosen.
//!
//! The trainer does what a player can do in the game and nothing else: move the
//! population to another habitat, let the Evolies saved last take over after an
//! extinction, and lower the mutation at the end.

use domain_experiment::{Experiment, ExperimentConfig, HabitatChoice};
use domain_genetics::{Burst, Growth, LocusCount, MutationConfig};
use domain_habitat::{Habitat, HabitatId, corridor, lessons, minotaur_lessons};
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

fn ground(number: usize, habitat: &Habitat) -> HabitatChoice {
    HabitatChoice::Custom { name: format!("Lesson {number}"), habitat: habitat.clone() }
}

fn calm(experiment: &mut Experiment) {
    let mut calm = experiment.config().clone();
    calm.reproduction.mutation = MutationConfig { rate: 0.001, step: 0.01 };
    calm.reproduction.growth.chance = 0.0;
    experiment.retune(&calm);
}

/// How a lineage is taken through the last ground, the maze itself.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Finish {
    /// Children differ far less from the first generation in the maze on.
    CalmAtOnce,
    /// The maze is learnt like every ground before it; only then do children differ
    /// far less, for up to 1500 generations.
    LearnThenCalm,
}

/// Trains a lineage on `grounds`, the last of which is `maze`, and says after how many
/// generations it mastered `maze` - every Evoly of a full population at home.
///
/// A ground counts as learnt when more than 70 % of a full population get home; the
/// lineage then stays for 25 generations and is saved. After an extinction the saved
/// Evolies take over.
fn trained(
    config: ExperimentConfig,
    grounds: &[Habitat],
    maze: HabitatId,
    finish: Finish,
) -> Option<u32> {
    assert_eq!(grounds.last(), Some(&maze.build()), "ends in the maze");
    let mut experiment = Experiment::new(config);
    let mut saved = experiment.genomes().to_vec();
    for (number, habitat) in grounds.iter().enumerate() {
        let last = number == grounds.len().saturating_sub(1);
        let mastery = last && finish == Finish::CalmAtOnce;
        if last {
            experiment.move_to(maze.into());
        } else if number > 0 {
            experiment.move_to(ground(number, habitat));
        }
        if mastery {
            calm(&mut experiment);
        }
        let learnt = (0..600).any(|_| {
            let record = experiment.advance();
            if number > 0 && record.is_extinction() {
                experiment.resettle("saved", saved.clone());
            }
            if mastery {
                record.is_total_adaptation()
            } else {
                record.survival_rate() > 0.7 && record.population >= 100
            }
        });
        if !learnt {
            return None;
        }
        if !mastery {
            for _ in 0..25 {
                experiment.advance();
            }
        }
        saved = experiment.genomes().to_vec();
    }
    if finish == Finish::LearnThenCalm {
        calm(&mut experiment);
        if !(0..1500).any(|_| experiment.advance().is_total_adaptation()) {
            return None;
        }
    }
    Some(experiment.chronicle().generations())
}

/// The corridor maze of `walls` walls, trained for on its lessons.
fn corridor_trained(seed: u64, walls: usize, maze: HabitatId) -> Option<u32> {
    let grounds: Vec<Habitat> = lessons(walls).iter().map(|turns| corridor(turns)).collect();
    let first = ground(0, grounds.first()?);
    trained(pupils(seed, first), &grounds, maze, Finish::CalmAtOnce)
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
    assert_eq!(corridor_trained(7, 3, HabitatId::TheWarren), Some(507), "wall by wall, then calm");
}

#[test]
fn a_trained_lineage_masters_the_catacombs() {
    assert_eq!(
        corridor_trained(7, 4, HabitatId::TheCatacombs),
        Some(669),
        "wall by wall, then calm"
    );
}

/// The way through the Minotaur is about twice as long as the habitat is wide: a
/// life of 40 seconds, twice the usual one, is part of what a player has to find.
const LONG_LIFE: u32 = 40;

#[test]
fn nobody_gets_through_the_minotaur_untrained() {
    for (seed, loci) in [(1, 4), (2, 8)] {
        let mut config = pupils(seed, HabitatId::TheMinotaur.into());
        config.loci = LocusCount::new(loci);
        config.lifespan_seconds = LONG_LIFE;
        let mut experiment = Experiment::new(config);
        let most = (0..100).map(|_| experiment.advance().survivors).max();
        assert_eq!(most, Some(0), "seed {seed}: nobody home in a hundred generations");
    }
}

#[test]
fn a_trained_lineage_masters_the_minotaur() {
    let grounds = minotaur_lessons();
    let first = ground(0, &grounds[0]);
    let config = ExperimentConfig { lifespan_seconds: LONG_LIFE, ..pupils(1, first) };
    let mastered = trained(config, &grounds, HabitatId::TheMinotaur, Finish::LearnThenCalm);
    assert_eq!(mastered, Some(1815), "wall by wall, the maze itself learnt, then calm");
}
