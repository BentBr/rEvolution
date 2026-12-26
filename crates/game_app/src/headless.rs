//! Headless mode: fast-forward generations, print the chronicle, optionally save the experiment.

use std::io::{self, Write};
use std::path::Path;

use domain_achievements::{AchievementId, earned};
use domain_experiment::{Experiment, ExperimentConfig, seed_text};
use infra_persistence::{SaveGame, load, save};

/// About how many progress lines a run prints, however long it is.
const PROGRESS_LINES: u32 = 20;

fn summarize(experiment: &Experiment, out: &mut impl Write) -> io::Result<()> {
    let chronicle = experiment.chronicle();
    let (killed, mired) =
        chronicle.records().iter().fold((0_u64, 0_u64), |(killed, mired), record| {
            (
                killed.saturating_add(u64::from(record.eaten)),
                mired.saturating_add(u64::from(record.mired)),
            )
        });
    writeln!(
        out,
        "total deaths: {} (killed by others {killed}, in tar {mired}) | extinctions: {}",
        chronicle.total_deaths(),
        chronicle.extinctions()
    )?;
    match chronicle.total_adaptation() {
        Some(adaptation) => writeln!(
            out,
            "total adaptation in generation {} after {} deaths",
            adaptation.generation, adaptation.deaths
        )?,
        None => writeln!(out, "total adaptation not reached")?,
    }
    let titles: Vec<&str> = earned(chronicle).into_iter().map(AchievementId::title).collect();
    writeln!(
        out,
        "achievements: {}",
        if titles.is_empty() { "-".to_owned() } else { titles.join(", ") }
    )
}

/// The average temperament of the survivors of the last generation, for a progress line.
fn temperament(experiment: &Experiment) -> String {
    experiment.survivor_census().map_or_default(|census| {
        format!(
            " | vitality {:.2}, aggression {:.2}, community {:.2}, erraticism {:.2}",
            census.vitality.mean,
            census.aggression.mean,
            census.community.mean,
            census.erraticism.mean
        )
    })
}

/// How long a headless run goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limit {
    /// The number of generations to simulate - at most, with `until_adapted`.
    pub(crate) generations: u32,
    /// Stop after the first generation in which a full population survived.
    pub(crate) until_adapted: bool,
}

/// Simulates generations up to `limit`, reporting progress and a summary to `out`.
///
/// With `founders_from`, the first generation is the population of that saved experiment.
/// With `save_to`, the experiment is written there afterwards as a save the game can load.
pub(crate) fn run(
    config: &ExperimentConfig,
    limit: Limit,
    (founders_from, save_to): (Option<&Path>, Option<&Path>),
    out: &mut impl Write,
) -> io::Result<()> {
    let Limit { generations, until_adapted } = limit;
    let founders = match founders_from {
        None => Vec::new(),
        Some(path) => load(path)
            .map_err(io::Error::other)?
            .ok_or_else(|| io::Error::other(format!("{}: not a saved experiment", path.display())))?
            .experiment
            .genomes()
            .to_vec(),
    };
    if let Some(path) = founders_from {
        writeln!(out, "founders: {} from {}", founders.len(), path.display())?;
    }
    let mut experiment = Experiment::founded_by(config.clone(), founders);
    let every = generations.checked_div(PROGRESS_LINES).unwrap_or(0).max(1);
    writeln!(
        out,
        "habitat {} | seed {} | {} {} generations",
        config.habitat.name(),
        seed_text(config.seed),
        if until_adapted { "until every Evoly survives, at most" } else { "for" },
        generations
    )?;
    for _ in 0..generations {
        let record = experiment.advance();
        let adapted = until_adapted && record.is_total_adaptation();
        if record.generation == 1
            || record.generation.is_multiple_of(every)
            || record.generation == generations
            || adapted
        {
            writeln!(
                out,
                "generation {:>6}: {:>5} of {:>5} survived | killed {:>4}, tar {:>4}{}",
                record.generation,
                record.survivors,
                record.population,
                record.eaten,
                record.mired,
                temperament(&experiment)
            )?;
        }
        if adapted {
            writeln!(out, "stopped: every Evoly survived generation {}", record.generation)?;
            break;
        }
    }
    summarize(&experiment, out)?;
    if let Some(path) = save_to {
        let achievements = earned(experiment.chronicle());
        let game = SaveGame::new(
            format!("{} seed {}", config.habitat.name(), seed_text(config.seed)),
            experiment,
            None,
            achievements,
        );
        save(path, &game).map_err(io::Error::other)?;
        writeln!(out, "saved to {}", path.display())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;

    fn config() -> ExperimentConfig {
        // A small carrying capacity keeps the 200-generation test fast in debug builds.
        let reproduction = Reproduction { carrying_capacity: 80, ..Reproduction::default() };
        ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 20,
            reproduction,
            ..ExperimentConfig::default()
        }
    }

    fn output(generations: u32) -> String {
        let mut buffer = Vec::new();
        run(&config(), Limit { generations, until_adapted: false }, (None, None), &mut buffer)
            .unwrap();
        String::from_utf8(buffer).unwrap()
    }

    #[test]
    fn prints_header_progress_and_summary() {
        let text = output(3);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 7, "header + 3 generations + 3 summary lines:\n{text}");
        assert_eq!(lines[0], "habitat Open Plain | seed 0000000001 | for 3 generations", "header");
        assert!(lines[1].starts_with("generation      1:"), "first generation line: {}", lines[1]);
        assert!(lines[1].contains(" survived | killed "), "with the causes: {}", lines[1]);
        assert!(lines[1].contains(", tar "), "tar among them: {}", lines[1]);
        assert!(
            lines
                .iter()
                .take(4)
                .skip(1)
                .any(|line| line.contains(" | vitality 0.") && line.contains(", erraticism ")),
            "where somebody survived, their average temperament:\n{text}"
        );
        assert!(lines[4].starts_with("total deaths: "), "death summary: {}", lines[4]);
        assert!(lines[4].contains("(killed by others "), "by cause: {}", lines[4]);
        assert!(lines[5].starts_with("total adaptation"), "adaptation summary: {}", lines[5]);
        assert!(lines[6].starts_with("achievements: Abiogenesis"), "achievements: {}", lines[6]);
    }

    #[test]
    fn long_runs_print_a_bounded_number_of_progress_lines() {
        let text = output(200);
        let progress = text.lines().filter(|line| line.starts_with("generation ")).count();
        assert!((20..=22).contains(&progress), "expected about 20 progress lines, got {progress}");
        assert!(text.contains("generation    200:"), "the last generation is always reported");
    }

    #[test]
    fn zero_generations_prints_only_header_and_summary() {
        let text = output(0);
        assert_eq!(text.lines().count(), 4, "header + 3 summary lines:\n{text}");
        assert!(text.contains("total adaptation not reached\n"), "nothing was simulated");
        assert!(text.ends_with("achievements: -\n"), "nothing was earned");
    }

    #[test]
    fn save_writes_chronicle_and_achievements() {
        let path =
            std::env::temp_dir().join(format!("revolution-headless-{}.json", std::process::id()));
        let mut buffer = Vec::new();
        run(
            &config(),
            Limit { generations: 4, until_adapted: false },
            (None, Some(&path)),
            &mut buffer,
        )
        .unwrap();
        let loaded = load(&path).unwrap().unwrap();
        drop(std::fs::remove_file(&path));
        let chronicle = loaded.experiment.chronicle();
        assert_eq!(chronicle.generations(), 4, "all generations are saved");
        assert_eq!(loaded.generations, 4, "and listed in the summary");
        assert_eq!(loaded.name, "Open Plain seed 0000000001", "named after habitat and seed");
        assert_eq!(loaded.in_progress, None, "saved between two generations");
        assert_eq!(loaded.achievements, earned(chronicle), "achievements match the chronicle");
        assert!(String::from_utf8(buffer).unwrap().contains("saved to "), "the save is reported");
    }

    #[test]
    fn an_unwritable_save_path_fails_the_run() {
        let path = std::env::temp_dir().join("revolution-no-such-dir").join("save.json");
        assert!(
            run(
                &config(),
                Limit { generations: 1, until_adapted: false },
                (None, Some(&path)),
                &mut Vec::new()
            )
            .is_err(),
            "the error is not swallowed"
        );
    }

    #[test]
    fn a_run_until_adapted_stops_at_the_first_generation_all_survive() {
        // Without the temperament at work the open plain is adapted to within a few
        // dozen generations; with it, it takes thousands or does not happen.
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            traits: domain_genetics::TraitImpact::NONE,
            reproduction: Reproduction { erraticism: 0.0, ..Reproduction::default() },
            ..ExperimentConfig::default()
        };
        let mut buffer = Vec::new();
        run(&config, Limit { generations: 500, until_adapted: true }, (None, None), &mut buffer)
            .unwrap();
        let text = String::from_utf8(buffer).unwrap();
        assert!(
            text.starts_with(
                "habitat Open Plain | seed 0000000001 | until every Evoly survives, at most 500 generations"
            ),
            "the header names the goal:\n{text}"
        );
        let stopped = text
            .lines()
            .find_map(|line| line.strip_prefix("stopped: every Evoly survived generation "))
            .expect("it says where it stopped")
            .parse::<u32>()
            .unwrap();
        assert!(stopped < 500, "well before the limit, got {stopped}");
        assert!(
            text.contains(&format!("total adaptation in generation {stopped} ")),
            "no generation was simulated after it:\n{text}"
        );
        assert!(
            text.contains(&format!("generation {stopped:>6}: ")),
            "the generation it stopped at is reported:\n{text}"
        );
    }

    #[test]
    fn a_run_until_adapted_gives_up_at_its_limit() {
        let mut buffer = Vec::new();
        run(&config(), Limit { generations: 2, until_adapted: true }, (None, None), &mut buffer)
            .unwrap();
        let text = String::from_utf8(buffer).unwrap();
        assert!(!text.contains("stopped:"), "two generations are not enough:\n{text}");
        assert!(text.contains("generation      2:"), "it ran to the limit:\n{text}");
    }

    #[test]
    fn a_run_can_be_founded_by_the_population_of_a_save() {
        let path =
            std::env::temp_dir().join(format!("revolution-founders-{}.revo", std::process::id()));
        let limit = Limit { generations: 6, until_adapted: false };
        run(&config(), limit, (None, Some(&path)), &mut Vec::new()).unwrap();
        let saved = load(&path).unwrap().unwrap();
        let founders = saved.experiment.genomes().len();
        assert!(founders > 0, "the open plain leaves somebody to found with");

        let mut buffer = Vec::new();
        let outcome = run(&config(), limit, (Some(&path), None), &mut buffer);
        drop(std::fs::remove_file(&path));
        outcome.unwrap();
        let text = String::from_utf8(buffer).unwrap();
        assert!(
            text.contains(&format!("founders: {founders} from ")),
            "the run says where its founders come from:\n{text}"
        );
        let first = text.lines().find(|line| line.starts_with("generation      1:")).unwrap();
        assert!(
            first.contains(&format!("of {founders:>5} survived")),
            "generation 1 is the saved population, not {} random founders: {first}",
            config().founders
        );

        let missing = std::env::temp_dir().join("revolution-no-such-save.revo");
        let error = run(&config(), limit, (Some(&missing), None), &mut Vec::new()).unwrap_err();
        assert!(error.to_string().contains("not a saved experiment"), "no save: {error}");
    }
}
