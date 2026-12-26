//! Integration: a save keeps the founders an experiment has chosen, beside the
//! experiment, and a file written before they were kept is still read.

use std::collections::BTreeSet;
use std::fs;

use domain_experiment::{Experiment, ExperimentConfig};
use domain_habitat::HabitatId;
use infra_persistence::{SAVE_FORMAT, SaveGame, load, save};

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
fn a_save_keeps_the_founders_and_one_written_before_them_is_still_read() {
    let folder = std::env::temp_dir().join(format!("revolution-founders-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("folder");
    let others = experiment(0).genomes().to_vec();
    let mut founded = experiment(2);
    founded.resettle("Trained", others.clone());
    founded.advance();
    let game = SaveGame::new("Founded", founded, None, BTreeSet::new());
    assert_eq!(game.founders.as_ref().map(|chosen| chosen.from.as_str()), Some("Trained"), "kept");
    save(&folder.join("founded.revo"), &game).expect("save");
    let loaded = load(&folder.join("founded.revo")).expect("load").expect("there");
    assert_eq!(loaded, game, "the same save, founders included");
    assert_eq!(
        loaded.experiment.founders().map(|chosen| chosen.evolies.as_slice()),
        Some(others.as_slice()),
        "and the experiment knows them again: they come back after an extinction"
    );
    // A save of the same format from before the founders were kept: it ends earlier.
    let plain = SaveGame::new("Before", experiment(3), None, BTreeSet::new());
    let mut before = postcard::to_allocvec(&plain).expect("encode");
    assert_eq!(before.pop(), Some(0), "no founders: one byte at the very end");
    let mut file = b"rEvo".to_vec();
    file.extend(SAVE_FORMAT.to_le_bytes());
    file.push(0);
    file.extend(before);
    fs::write(folder.join("before.revo"), file).expect("write");
    let read = load(&folder.join("before.revo")).expect("load").expect("there");
    assert_eq!(read, plain, "read as a save without founders");
    // Best effort: nothing depends on the folder being gone.
    drop(fs::remove_dir_all(&folder));
}
