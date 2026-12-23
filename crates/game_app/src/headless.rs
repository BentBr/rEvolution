//! Headless mode: fast-forward generations, print the chronicle, optionally save the experiment.

use std::io::{self, Write};
use std::path::Path;

use domain_achievements::{AchievementId, earned};
use domain_experiment::{Experiment, ExperimentConfig};
use infra_persistence::{SaveGame, save};

/// About how many progress lines a run prints, however long it is.
const PROGRESS_LINES: u32 = 20;

fn summarize(experiment: &Experiment, out: &mut impl Write) -> io::Result<()> {
    let chronicle = experiment.chronicle();
    writeln!(
        out,
        "total deaths: {} | extinctions: {}",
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

/// Simulates `generations` generations, reporting progress and a summary to `out`.
///
/// With `save_to`, the experiment is written there afterwards as a save the game can load.
pub(crate) fn run(
    config: &ExperimentConfig,
    generations: u32,
    save_to: Option<&Path>,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut experiment = Experiment::new(config.clone());
    let every = generations.checked_div(PROGRESS_LINES).unwrap_or(0).max(1);
    writeln!(
        out,
        "habitat {} | seed {} | {} generations",
        config.habitat.name(),
        config.seed,
        generations
    )?;
    for _ in 0..generations {
        let record = experiment.advance();
        if record.generation == 1
            || record.generation.is_multiple_of(every)
            || record.generation == generations
        {
            writeln!(
                out,
                "generation {:>6}: {:>5} of {:>5} survived",
                record.generation, record.survivors, record.population
            )?;
        }
    }
    summarize(&experiment, out)?;
    if let Some(path) = save_to {
        let achievements = earned(experiment.chronicle());
        let game = SaveGame::new(
            format!("{} seed {}", config.habitat.name(), config.seed),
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
    use infra_persistence::load;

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
        run(&config(), generations, None, &mut buffer).unwrap();
        String::from_utf8(buffer).unwrap()
    }

    #[test]
    fn prints_header_progress_and_summary() {
        let text = output(3);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 7, "header + 3 generations + 3 summary lines:\n{text}");
        assert_eq!(lines[0], "habitat Open Plain | seed 1 | 3 generations", "header");
        assert!(lines[1].starts_with("generation      1:"), "first generation line: {}", lines[1]);
        assert!(lines[4].starts_with("total deaths: "), "death summary: {}", lines[4]);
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
        run(&config(), 4, Some(&path), &mut buffer).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        drop(std::fs::remove_file(&path));
        let chronicle = loaded.experiment.chronicle();
        assert_eq!(chronicle.generations(), 4, "all generations are saved");
        assert_eq!(loaded.generations, 4, "and listed in the summary");
        assert_eq!(loaded.name, "Open Plain seed 1", "named after habitat and seed");
        assert_eq!(loaded.in_progress, None, "saved between two generations");
        assert_eq!(loaded.achievements, earned(chronicle), "achievements match the chronicle");
        assert!(String::from_utf8(buffer).unwrap().contains("saved to "), "the save is reported");
    }

    #[test]
    fn an_unwritable_save_path_fails_the_run() {
        let path = std::env::temp_dir().join("revolution-no-such-dir").join("save.json");
        assert!(
            run(&config(), 1, Some(&path), &mut Vec::new()).is_err(),
            "the error is not swallowed"
        );
    }
}
