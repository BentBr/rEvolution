//! Every achievement can really be got: an experiment a player could set up is run
//! here, generation by generation, until it earns the achievement.
//!
//! `domain_achievements` proves that the *rules* can be met (a witness per
//! achievement). This is the other half: that the *simulation* meets them. [`route`]
//! has no catch-all arm, so a new achievement does not compile into the tests before
//! somebody has said how a player gets it. The two largest numbers - a million
//! generations, ten million deaths - take a tenth of them simulated and read ten times.
#![cfg(test)]

use domain_achievements::{AchievementId, Progress};
use domain_experiment::{Experiment, ExperimentConfig, HabitatChoice, seed_from_text};
use domain_genetics::{Burst, Growth, LocusCount, MutationConfig, TraitImpact};
use domain_habitat::HabitatId;
use domain_math::{Rect, Vec2};
use domain_opening::FIRST_SEED;
use domain_selection::Reproduction;

/// How a player gets an achievement.
enum Route {
    /// Run this experiment for at most this many generations.
    Run(Box<ExperimentConfig>, u32),
    /// Run this experiment for this many generations, and take what it recorded ten
    /// times over: ten such experiments in a row, simulated once. For the two
    /// achievements whose numbers would otherwise cost most of a minute per test run.
    TenTimes(Box<ExperimentConfig>, u32),
    /// Master a built-in habitat: these experiments one after the other, each until
    /// every Evoly of a full population survives, each founded by the Evolies of the
    /// one before it. The last one runs in the habitat that is asked for.
    Master(Vec<(ExperimentConfig, u32)>),
    /// Master a corridor maze: no row of built-in habitats leads there, only a lineage
    /// trained on habitats of the player's own. That takes some 1300 generations for
    /// both and is run once, where the rules of evolution are tested:
    /// `crates/domain_experiment/tests/training.rs`.
    Trained,
    /// Earned outside an experiment; `domain_achievements` holds its witness.
    Player,
}

/// A built-in habitat with the temperament at rest, as it is before the last step of
/// the opening, with a seed that is known to work and this mutation in percent.
fn proof(habitat: HabitatId, seed: &str, (rate, step): (f32, f32)) -> ExperimentConfig {
    let seed = seed_from_text(seed).unwrap_or_default();
    let mutation = MutationConfig { rate: rate / 100.0, step: step / 100.0 };
    let reproduction = Reproduction { mutation, ..plain(seed).reproduction };
    ExperimentConfig { habitat: habitat.into(), reproduction, ..plain(seed) }
}

/// What every player starts with: a child differs in every tenth allele, by 5 %.
const USUAL: (f32, f32) = (10.0, 5.0);

/// How a player masters `habitat`: the seeds are chosen, the rules are not bent. No
/// catch-all arm: a new built-in habitat needs its proof. Nothing for the corridor
/// mazes, which are trained for.
fn mastery(habitat: HabitatId) -> Vec<(ExperimentConfig, u32)> {
    let chicane = (proof(HabitatId::Chicane, "B2", USUAL), 80);
    match habitat {
        // The first experiment of every player.
        HabitatId::OpenPlain => vec![(proof(habitat, FIRST_SEED, USUAL), 40)],
        HabitatId::TheMire | HabitatId::TheWall => vec![(proof(habitat, "C3", USUAL), 25)],
        HabitatId::Chicane => vec![chicane],
        // From here on children have to differ less, or what was learnt does not last.
        HabitatId::TheIsland => vec![(proof(habitat, "A1", (3.0, 1.0)), 10)],
        HabitatId::TarFields => vec![(proof(habitat, "A1", (2.0, 2.0)), 60)],
        // Random founders practically never find the way: Evolies raised on the Chicane do.
        HabitatId::TheMaze => vec![chicane, (proof(habitat, "A1", (3.0, 1.0)), 150)],
        // The same again, one step further: Evolies of the Tar Fields for the Gauntlet,
        // Evolies of the Maze - themselves raised on the Chicane - for the Labyrinth.
        HabitatId::TheGauntlet => vec![
            (proof(HabitatId::TarFields, "A1", (2.0, 2.0)), 60),
            (proof(habitat, "A1", (2.0, 2.0)), 40),
        ],
        HabitatId::TheWarren | HabitatId::TheCatacombs | HabitatId::TheMinotaur => Vec::new(),
        HabitatId::TheLabyrinth => vec![
            chicane,
            (proof(HabitatId::TheMaze, "A1", (3.0, 1.0)), 150),
            (proof(habitat, "C3", (3.0, 1.0)), 40),
        ],
    }
}

/// Whether the experiments of `stages`, each founded by the Evolies of the one
/// before, all reach total adaptation within their limits.
fn mastered(stages: Vec<(ExperimentConfig, u32)>) -> bool {
    let mut founders = Vec::new();
    stages.into_iter().all(|(config, limit)| {
        let mut experiment = Experiment::founded_by(config, std::mem::take(&mut founders));
        let adapted = (0..limit).any(|_| experiment.advance().is_total_adaptation());
        founders = experiment.genomes().to_vec();
        adapted
    })
}

/// The Open Plain with the temperament at rest: the quickest habitat to adapt to.
fn plain(seed: u64) -> ExperimentConfig {
    ExperimentConfig {
        seed,
        habitat: HabitatId::OpenPlain.into(),
        traits: TraitImpact::NONE,
        reproduction: Reproduction { erraticism: 0.0, ..Reproduction::default() },
        ..ExperimentConfig::default()
    }
}

/// Ten Evolies with a life of three seconds: generations pass quickly.
fn brief() -> ExperimentConfig {
    let reproduction = Reproduction { carrying_capacity: 10, ..plain(1).reproduction };
    ExperimentConfig { founders: 10, lifespan_seconds: 3, reproduction, ..plain(1) }
}

/// Two Evolies with a life of one second: the quickest way through very many generations.
fn fleeting() -> ExperimentConfig {
    let reproduction = Reproduction { carrying_capacity: 2, ..plain(1).reproduction };
    ExperimentConfig { founders: 2, lifespan_seconds: 1, reproduction, ..plain(1) }
}

/// A thousand Evolies with one second to live: all of them die, every time.
fn crowd() -> ExperimentConfig {
    let reproduction = Reproduction { carrying_capacity: 1_000, ..plain(1).reproduction };
    ExperimentConfig { founders: 1_000, lifespan_seconds: 1, reproduction, ..plain(1) }
}

fn run(config: ExperimentConfig, generations: u32) -> Route {
    Route::Run(Box::new(config), generations)
}

/// How a player gets `id`. No catch-all arm: every achievement has its route.
fn route(id: AchievementId) -> Route {
    match id {
        AchievementId::Abiogenesis | AchievementId::FirstRefuge | AchievementId::Bottleneck => {
            run(plain(1), 3)
        }
        // The Chicane is too hard for random founders.
        AchievementId::MassExtinction => {
            run(ExperimentConfig { habitat: HabitatId::Chicane.into(), ..plain(1) }, 1)
        }
        AchievementId::LazarusTaxon
        | AchievementId::TotalAdaptation
        | AchievementId::Punctuated => run(plain(1), 25),
        // Rare, small mutations: once everybody gets home, everybody keeps getting home.
        AchievementId::Stasis => {
            let mutation = MutationConfig { rate: 0.005, step: 0.02 };
            let reproduction = Reproduction { mutation, ..plain(7).reproduction };
            run(ExperimentConfig { reproduction, ..plain(7) }, 400)
        }
        AchievementId::Century => run(brief(), 100),
        AchievementId::Millennium => run(brief(), 1_000),
        AchievementId::DeepTime => run(brief(), 10_000),
        AchievementId::Eon => run(fleeting(), 100_000),
        AchievementId::Supereon => Route::TenTimes(Box::new(fleeting()), 100_000),
        AchievementId::Hecatomb => run(crowd(), 100),
        AchievementId::Megadeath => run(crowd(), 1_000),
        AchievementId::GreatDying => Route::TenTimes(Box::new(crowd()), 1_000),
        // Every child gets three more genes until the genome is full.
        AchievementId::CValueParadox => {
            let growth =
                Growth { chance: 1.0, limit: LocusCount::new(16), burst: Burst::Several(3) };
            let reproduction = Reproduction { growth, ..plain(1).reproduction };
            run(ExperimentConfig { reproduction, ..plain(1) }, 60)
        }
        // Tar from north to south right beside the nursery: whoever sets out east dies in it.
        AchievementId::TarPit => {
            let pit = Rect::new(Vec2::new(300.0, 0.0), Vec2::new(1_300.0, 900.0));
            let habitat = HabitatId::OpenPlain.build().with_tar_pits(vec![pit]);
            assert_eq!(habitat.validate(), Ok(()), "a habitat the creator would save");
            let habitat = HabitatChoice::Custom { name: "Tar".to_owned(), habitat };
            run(ExperimentConfig { habitat, ..plain(1) }, 20)
        }
        AchievementId::NicheConstruction
        | AchievementId::AdaptiveRadiation
        | AchievementId::CambrianExplosion
        | AchievementId::LongTermExperiment
        | AchievementId::TreeOfLife
        // Every habitat has its own route; the opening is proven in `domain_opening`.
        | AchievementId::Cosmopolitan
        | AchievementId::Ontogeny
        // What needs a store is done with it: `trade.rs` proves the way there.
        | AchievementId::Panspermia
        | AchievementId::InvasiveSpecies => Route::Player,
        // Mastering the Catacombs is what earns Extremophile.
        AchievementId::Extremophile
        | AchievementId::Mastered(
            HabitatId::TheWarren | HabitatId::TheCatacombs | HabitatId::TheMinotaur,
        ) => Route::Trained,
        AchievementId::Mastered(habitat) => Route::Master(mastery(habitat)),
    }
}

/// Whether the records of `generations` generations of `config`, read ten times in a
/// row, earn `id` - and nine times do not: the tenth is needed.
fn earned_tenfold(config: ExperimentConfig, generations: u32, id: AchievementId) -> bool {
    let mut experiment = Experiment::new(config);
    let records: Vec<_> = (0..generations).map(|_| experiment.advance()).collect();
    let mut progress = Progress::default();
    let mut earned_after = |times: usize| {
        for record in records.iter().cycle().take(records.len().saturating_mul(times)) {
            progress.observe(record);
        }
        progress.earned().contains(&id)
    };
    !earned_after(9) && earned_after(1)
}

/// The generation in which `config` earns `id`, if it does within `limit`.
fn earned_in(config: ExperimentConfig, limit: u32, id: AchievementId) -> Option<u32> {
    let mut experiment = Experiment::new(config);
    let mut progress = Progress::default();
    (1..=limit).find(|_| {
        progress.observe(&experiment.advance());
        progress.earned().contains(&id)
    })
}

#[test]
fn every_achievement_of_an_experiment_is_earned_by_a_real_one() {
    // Side by side: the longest route, a million deaths, takes a few seconds.
    let missed: Vec<String> = std::thread::scope(|scope| {
        #[expect(
            clippy::needless_collect,
            reason = "every route has to be started before the first one is waited for"
        )]
        let runs: Vec<_> = AchievementId::ALL
            .into_iter()
            .map(|id| {
                scope.spawn(move || match route(id) {
                    Route::Run(..) if id.is_of_the_player() => {
                        Some(format!("{}: an experiment cannot earn it", id.title()))
                    }
                    Route::TenTimes(config, generations) => (id.is_of_the_player()
                        || !earned_tenfold(*config, generations, id))
                    .then(|| format!("{}: not with ten times {generations}", id.title())),
                    Route::Run(config, limit) => earned_in(*config, limit, id)
                        .is_none()
                        .then(|| format!("{}: not within {limit} generations", id.title())),
                    Route::Master(stages) => (!id.is_of_the_player() || !mastered(stages))
                        .then(|| format!("{}: the habitat is not mastered", id.title())),
                    Route::Trained | Route::Player => (!id.is_of_the_player())
                        .then(|| format!("{}: only an experiment earns it", id.title())),
                })
            })
            .collect();
        runs.into_iter()
            .filter_map(|run| run.join().unwrap_or_else(|_| Some("a route panicked".to_owned())))
            .collect()
    });
    assert_eq!(missed, Vec::<String>::new(), "every achievement has a route that earns it");
}
