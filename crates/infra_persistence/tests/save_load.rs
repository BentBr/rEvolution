//! Integration: save files on a real file system.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use domain_achievements::AchievementId;
use domain_chronicle::{Chronicle, GenerationRecord};
use infra_persistence::{PersistenceError, SaveGame, load, save};

/// A unique scratch file per test, removed when the guard drops.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("revolution-{}-{name}.json", std::process::id()));
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Best effort: the file may never have been created.
        drop(fs::remove_file(&self.0));
    }
}

fn sample() -> SaveGame {
    let mut chronicle = Chronicle::new();
    chronicle.record(GenerationRecord {
        generation: 1,
        population: 100,
        capacity: 48,
        survivors: 12,
        perished: 85,
        eaten: 3,
    });
    chronicle.record(GenerationRecord {
        generation: 2,
        population: 48,
        capacity: 48,
        survivors: 48,
        perished: 0,
        eaten: 0,
    });
    SaveGame {
        chronicle,
        achievements: BTreeSet::from([AchievementId::Abiogenesis, AchievementId::TotalAdaptation]),
    }
}

#[test]
fn a_saved_game_loads_back_identically() {
    let scratch = Scratch::new("round-trip");
    let game = sample();
    save(&scratch.0, &game).expect("saving to the temp dir works");
    let loaded = load(&scratch.0).expect("the file is readable");
    assert_eq!(loaded, Some(game), "load returns exactly what was saved");
}

#[test]
fn saving_replaces_the_previous_file() {
    let scratch = Scratch::new("replace");
    save(&scratch.0, &sample()).expect("first save");
    save(&scratch.0, &SaveGame::default()).expect("second save");
    assert_eq!(
        load(&scratch.0).expect("readable"),
        Some(SaveGame::default()),
        "the newer save wins"
    );
}

#[test]
fn a_missing_file_is_no_save_not_an_error() {
    let scratch = Scratch::new("missing");
    assert_eq!(load(&scratch.0).expect("missing file is fine"), None, "no file, no save");
}

#[test]
fn a_corrupt_file_is_a_format_error() {
    let scratch = Scratch::new("corrupt");
    fs::write(&scratch.0, "{ not json").expect("writing the corrupt fixture");
    let result = load(&scratch.0);
    assert!(
        matches!(result, Err(PersistenceError::Format(_))),
        "expected a format error, got {result:?}"
    );
}

#[test]
fn an_unknown_achievement_is_a_format_error() {
    let scratch = Scratch::new("unknown-achievement");
    fs::write(&scratch.0, r#"{"chronicle":{"records":[]},"achievements":["Teleportation"]}"#)
        .expect("fixture");
    let result = load(&scratch.0);
    assert!(
        matches!(result, Err(PersistenceError::Format(_))),
        "expected a format error, got {result:?}"
    );
}

#[test]
fn an_unwritable_path_is_an_io_error() {
    let path = std::env::temp_dir().join("revolution-no-such-dir").join("save.json");
    let result = save(&path, &sample());
    assert!(matches!(result, Err(PersistenceError::Io(_))), "expected an io error, got {result:?}");
}
