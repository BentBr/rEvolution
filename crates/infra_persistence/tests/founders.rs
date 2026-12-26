//! Integration: a save keeps the founders an experiment has chosen and what the
//! player answered after an extinction.

use std::collections::BTreeSet;
use std::fs;

use domain_experiment::{Experiment, ExperimentConfig};
use domain_habitat::HabitatId;
use infra_persistence::{SaveGame, load, save};

fn experiment(generations: u32) -> Experiment {
    let config = ExperimentConfig {
        habitat: HabitatId::OpenPlain.into(),
        founders: 12,
        lifespan_seconds: 5,
        ..ExperimentConfig::default()
    };
    let mut experiment = Experiment::new(config);
    for _ in 0..generations {
        experiment.advance();
    }
    experiment
}

#[test]
fn a_save_keeps_the_founders_and_the_answer_after_an_extinction() {
    let folder = std::env::temp_dir().join(format!("revolution-founders-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("folder");
    let others = experiment(0).genomes().to_vec();
    let mut founded = experiment(2);
    founded.resettle("Trained", others.clone());
    founded.advance();
    let game = SaveGame::new("Founded", founded, None, BTreeSet::new());
    assert!(!game.random_for_good, "nobody said random for good");
    save(&folder.join("founded.revo"), &game).expect("save");
    let loaded = load(&folder.join("founded.revo")).expect("load").expect("there");
    assert_eq!(loaded, game, "the same save");
    let kept = loaded.experiment.founders().expect("the founders are part of the experiment");
    assert_eq!(kept.from, "Trained", "with the save they came from");
    assert_eq!(kept.evolies, others, "themselves: they come back after an extinction");
    // An experiment of random founders whose player wants no question again.
    let random = SaveGame {
        random_for_good: true,
        ..SaveGame::new("Random", experiment(3), None, BTreeSet::new())
    };
    save(&folder.join("random.revo"), &random).expect("save");
    let again = load(&folder.join("random.revo")).expect("load").expect("there");
    assert!(again.random_for_good, "the answer is kept");
    assert_eq!(again.experiment.founders(), None, "and nobody was chosen");
    // Best effort: nothing depends on the folder being gone.
    drop(fs::remove_dir_all(&folder));
}
