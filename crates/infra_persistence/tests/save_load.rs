//! Integration: save files on a real file system.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use domain_achievements::AchievementId;
use domain_experiment::{Experiment, ExperimentConfig};
use domain_habitat::HabitatId;
use domain_i18n::{DateTime, Locale};
use infra_persistence::{
    GAME_VERSION, Library, PersistenceError, SAVE_FORMAT, SaveGame, Settings, Unlocked, load, save,
    summary,
};

/// A unique scratch folder per test, removed when the guard drops.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("revolution-{}-{name}", std::process::id()));
        // If this fails, the test using the folder fails with the real reason.
        drop(fs::create_dir_all(&path));
        Self(path)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Best effort: nothing depends on the folder being gone.
        drop(fs::remove_dir_all(&self.0));
    }
}

fn experiment(generations: u32) -> Experiment {
    let config = ExperimentConfig {
        habitat: HabitatId::OpenPlain.into(),
        founders: 12,
        lifespan_seconds: 2,
        ..ExperimentConfig::default()
    };
    let mut experiment = Experiment::new(config);
    for _ in 0..generations {
        experiment.advance();
    }
    experiment
}

fn sample(name: &str) -> SaveGame {
    let achievements = BTreeSet::from([AchievementId::Abiogenesis, AchievementId::Bottleneck]);
    SaveGame::new(name, experiment(3), None, achievements)
}

#[test]
fn a_saved_game_loads_back_identically() {
    let scratch = Scratch::new("round-trip");
    let game = sample("round trip");
    save(&scratch.file("a.json"), &game).expect("save");
    let loaded = load(&scratch.file("a.json")).expect("load");
    assert_eq!(loaded, Some(game), "load returns exactly what was saved");
}

#[test]
fn a_save_made_mid_lifespan_resumes_at_the_same_tick() {
    let scratch = Scratch::new("mid-life");
    let mut experiment = experiment(2);
    let mut generation = experiment.begin();
    for _ in 0..17 {
        generation.step(experiment.habitat());
    }
    let game = SaveGame::new("mid", experiment, Some(generation.clone()), BTreeSet::new());
    save(&scratch.file("mid.json"), &game).expect("save");
    let loaded = load(&scratch.file("mid.json")).expect("load").expect("file exists");
    assert_eq!(loaded.in_progress, Some(generation), "the generation on screen is restored");
    assert_eq!(loaded.in_progress.map(|g| g.tick()), Some(17), "at the tick it was saved");
}

#[test]
fn a_save_records_format_version_and_progress() {
    let scratch = Scratch::new("header");
    let game = sample("header");
    assert_eq!(game.format, SAVE_FORMAT, "current format");
    assert_eq!(game.game_version, GAME_VERSION, "the version that wrote it");
    assert_eq!(game.game_version, env!("CARGO_PKG_VERSION"), "which is the workspace version");
    save(&scratch.file("h.json"), &game).expect("save");
    let found = summary(&scratch.file("h.json")).expect("summary").expect("file exists");
    assert_eq!(
        (found.name.as_str(), found.generations),
        ("header", 3),
        "name and progress without a full load"
    );
}

#[test]
fn saving_replaces_the_previous_file() {
    let scratch = Scratch::new("replace");
    save(&scratch.file("a.json"), &sample("first")).expect("first save");
    let second = SaveGame::new("second", experiment(1), None, BTreeSet::new());
    save(&scratch.file("a.json"), &second).expect("second save");
    assert_eq!(load(&scratch.file("a.json")).expect("load"), Some(second), "the later save wins");
}

#[test]
fn a_missing_file_is_no_save_not_an_error() {
    let scratch = Scratch::new("missing");
    assert_eq!(
        load(&scratch.file("nope.json")).expect("missing file is fine"),
        None,
        "no file, no save"
    );
}

#[test]
fn a_corrupt_file_is_a_format_error() {
    let scratch = Scratch::new("corrupt");
    fs::write(scratch.file("a.json"), "{ this is not json").expect("write");
    let result = load(&scratch.file("a.json"));
    assert!(
        matches!(result, Err(PersistenceError::Format(_))),
        "expected a format error, got {result:?}"
    );
}

#[test]
fn an_unknown_achievement_is_a_format_error() {
    let scratch = Scratch::new("unknown-achievement");
    let json =
        serde_json::to_string(&sample("x")).expect("json").replace("Abiogenesis", "TimeTravel");
    fs::write(scratch.file("a.json"), json).expect("write");
    let result = load(&scratch.file("a.json"));
    assert!(
        matches!(result, Err(PersistenceError::Format(_))),
        "expected a format error, got {result:?}"
    );
}

#[test]
fn a_file_in_another_format_is_refused_with_its_version() {
    let scratch = Scratch::new("incompatible");
    let mut game = sample("future");
    game.format = SAVE_FORMAT + 1;
    game.game_version = "9.9.9".to_owned();
    save(&scratch.file("a.json"), &game).expect("save");
    match load(&scratch.file("a.json")) {
        Err(PersistenceError::Incompatible { found, supported, game_version }) => {
            assert_eq!(
                (found, supported),
                (SAVE_FORMAT + 1, SAVE_FORMAT),
                "both formats are named"
            );
            assert_eq!(game_version, "9.9.9", "and the version that wrote the file");
        }
        other => panic!("expected an incompatible-format error, got {other:?}"),
    }
}

#[test]
fn an_unwritable_path_is_an_io_error() {
    let scratch = Scratch::new("unwritable");
    let result = save(&scratch.file("no-such-folder/a.json"), &sample("x"));
    assert!(matches!(result, Err(PersistenceError::Io(_))), "expected an io error, got {result:?}");
}

#[test]
fn saved_experiments_are_compressed_and_say_how_big_they_are() {
    let scratch = Scratch::new("compressed");
    let library = Library::new(&scratch.0);
    let game = sample("Big");
    let path = library.save_game(&game).expect("save");
    let packed = fs::read(&path).expect("read");
    assert_eq!(packed.get(..2), Some([0x1f_u8, 0x8b].as_slice()), "a gzip file");
    save(&scratch.file("plain.json"), &game).expect("plain save");
    let plain = fs::metadata(scratch.file("plain.json")).expect("metadata").len();
    let on_disk = fs::metadata(&path).expect("metadata").len();
    assert!(
        on_disk.saturating_mul(3) < plain,
        "at most a third of the plain file: {on_disk} of {plain} bytes"
    );
    assert_eq!(load(&path).expect("load"), Some(game), "and it reads back unchanged");
    let listed = library.games().expect("list");
    assert_eq!(listed.len(), 1, "one save");
    assert_eq!(listed[0].1.bytes, on_disk, "the listing knows the size on disk");
    assert_eq!(
        summary(&scratch.file("plain.json")).expect("summary").map(|found| found.bytes),
        Some(plain),
        "of a plain file as well"
    );
}

#[test]
fn a_save_from_before_compression_still_loads_and_is_replaced_by_the_next_save() {
    let scratch = Scratch::new("legacy");
    let library = Library::new(&scratch.0);
    fs::create_dir_all(scratch.0.join("saves")).expect("folder");
    let old = scratch.0.join("saves/old-run.json");
    save(&old, &sample("Old run")).expect("plain save, as earlier versions wrote it");
    let listed = library.games().expect("list");
    assert_eq!(listed.len(), 1, "the plain save is listed");
    assert_eq!(load(&listed[0].0).expect("load"), Some(sample("Old run")), "and loads");
    let path = library.save_game(&sample("Old run")).expect("save again");
    assert!(path.ends_with("saves/old-run.json.gz"), "now compressed: {}", path.display());
    assert!(!old.exists(), "the plain file does not stay behind as a second entry");
    assert_eq!(library.games().expect("list").len(), 1, "still one save");
}

#[test]
fn a_damaged_compressed_file_is_an_error_not_a_crash() {
    let scratch = Scratch::new("damaged");
    let library = Library::new(&scratch.0);
    let path = library.save_game(&sample("Cut")).expect("save");
    let bytes = fs::read(&path).expect("read");
    fs::write(&path, bytes.get(..bytes.len() / 2).expect("half")).expect("write");
    assert!(
        matches!(load(&path), Err(PersistenceError::Damaged(_))),
        "a file cut in half: {:?}",
        load(&path)
    );
    fs::write(&path, [0xff_u8, 0xfe, 0x00]).expect("write");
    assert!(
        matches!(load(&path), Err(PersistenceError::Damaged(_))),
        "bytes that are no text: {:?}",
        load(&path)
    );
    assert!(library.games().expect("list").is_empty(), "the listing leaves it out");
}

#[test]
fn the_library_lists_named_saves_and_skips_broken_files() {
    let scratch = Scratch::new("library");
    let library = Library::new(&scratch.0);
    assert!(library.games().expect("empty library").is_empty(), "nothing saved yet");
    let path = library.save_game(&sample("Wall Run #2")).expect("save");
    assert!(
        path.ends_with("saves/wall-run-2.json.gz"),
        "file name from the save name: {}",
        path.display()
    );
    library.save_game(&sample("Alpha")).expect("save");
    fs::write(scratch.0.join("saves/broken.json"), "nope").expect("write");
    fs::write(scratch.0.join("saves/notes.txt"), "not a save").expect("write");
    let names: Vec<String> =
        library.games().expect("list").into_iter().map(|(_, found)| found.name).collect();
    assert_eq!(names, vec!["Alpha", "Wall Run #2"], "readable saves, sorted by file name");
}

#[test]
fn saving_under_the_same_name_keeps_one_file() {
    let scratch = Scratch::new("same-name");
    let library = Library::new(&scratch.0);
    library.save_game(&sample("Run")).expect("first");
    library.save_game(&SaveGame::new("Run", experiment(5), None, BTreeSet::new())).expect("second");
    let games = library.games().expect("list");
    assert_eq!(games.len(), 1, "one file per name");
    assert_eq!(games[0].1.generations, 5, "holding the later save");
}

#[test]
fn the_library_keeps_custom_habitats_and_drops_invalid_ones() {
    let scratch = Scratch::new("habitats");
    let library = Library::new(&scratch.0);
    assert!(library.habitats().expect("empty").is_empty(), "no habitats yet");
    let mire = HabitatId::TheMire.build();
    library.save_habitat("My Bog", &mire).expect("save");
    // Written around validation on purpose: a hand-edited file must not get into the game.
    let flawed = serde_json::to_string(&infra_persistence::SavedHabitat {
        format: SAVE_FORMAT,
        name: "Thin".to_owned(),
        habitat: HabitatId::TheWall.build(),
    })
    .expect("json")
    .replace("780.0", "815.0");
    fs::write(scratch.0.join("habitats/thin.json"), flawed).expect("write");
    let habitats = library.habitats().expect("list");
    assert_eq!(habitats.len(), 1, "only the valid habitat is offered");
    assert_eq!(
        (habitats[0].name.as_str(), &habitats[0].habitat),
        ("My Bog", &mire),
        "as it was saved"
    );
}

#[test]
fn settings_default_until_saved() {
    let scratch = Scratch::new("settings");
    let library = Library::new(scratch.0.join("fresh"));
    assert_eq!(library.settings(), Settings::default(), "no file yet");
    library.save_settings(Settings { locale: Locale::De }).expect("save");
    assert_eq!(library.settings().locale, Locale::De, "the chosen language is remembered");
    fs::write(scratch.0.join("fresh/settings.json"), "garbage").expect("write");
    assert_eq!(
        library.settings(),
        Settings::default(),
        "an unreadable file falls back to the defaults"
    );
}

#[test]
fn unlocked_achievements_are_remembered_across_experiments() {
    let scratch = Scratch::new("achievements");
    let library = Library::new(scratch.0.join("fresh"));
    assert_eq!(library.achievements(), Unlocked::new(), "nothing unlocked before the first save");
    let moment = DateTime::new(2026, 12, 23, 18, 4, 11);
    assert!(moment.is_some(), "a valid moment");
    let unlocked =
        Unlocked::from([(AchievementId::Abiogenesis, moment), (AchievementId::Century, None)]);
    library.save_achievements(&unlocked).expect("save");
    assert_eq!(library.achievements(), unlocked, "read back as stored");
    let stored = fs::read_to_string(scratch.0.join("fresh/achievements.json")).expect("read");
    assert!(
        stored.contains("\"Abiogenesis\":\"2026-12-23T18:04:11\""),
        "date and time are in the file, readable: {stored}"
    );
    library.save_achievements(&Unlocked::new()).expect("reset");
    assert_eq!(library.achievements(), Unlocked::new(), "an empty set removes them all");
    fs::write(scratch.0.join("fresh/achievements.json"), "garbage").expect("write");
    assert_eq!(library.achievements(), Unlocked::new(), "an unreadable file counts as none");
    let blocked = Library::new(scratch.file("fresh/achievements.json"));
    assert!(
        matches!(blocked.save_achievements(&unlocked), Err(PersistenceError::Io(_))),
        "a folder that cannot be created is an I/O error"
    );
}

#[test]
fn achievements_stored_without_moments_are_still_read() {
    let scratch = Scratch::new("plain-achievements");
    let library = Library::new(&scratch.0);
    let old = r#"{"format":1,"achievements":["Abiogenesis","MassExtinction"]}"#;
    fs::write(scratch.file("achievements.json"), old).expect("write");
    assert_eq!(
        library.achievements(),
        Unlocked::from([(AchievementId::Abiogenesis, None), (AchievementId::MassExtinction, None)]),
        "the first way of storing them is understood; the moment is unknown"
    );
    let wrong = r#"{"format":1,"achievements":{"Abiogenesis":"some day"}}"#;
    fs::write(scratch.file("achievements.json"), wrong).expect("write");
    assert_eq!(
        library.achievements(),
        Unlocked::new(),
        "a moment that is none counts as unreadable"
    );
}

#[test]
fn the_platform_library_ends_in_the_game_folder() {
    if let Some(library) = Library::in_platform_folder() {
        let folder = library.root().file_name().and_then(|name| name.to_str()).unwrap_or_default();
        assert!(
            folder == "rEvolution" || folder == ".rEvolution",
            "the game's own folder (hidden on macOS), got {}",
            library.root().display()
        );
    }
}
