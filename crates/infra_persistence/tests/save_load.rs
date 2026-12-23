//! Integration: save files on a real file system.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use domain_achievements::AchievementId;
use domain_experiment::{Experiment, ExperimentConfig};
use domain_habitat::HabitatId;
use domain_i18n::{DateTime, Locale};
use infra_persistence::{
    BINARY, DisplayMode, GAME_VERSION, HABITAT_FORMAT, Level, Library, PersistenceError,
    SAVE_FORMAT, SaveGame, Settings, UI_SCALE_MIN, Unlocked, load, save, summary,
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
    save(&scratch.file("a.revo"), &game).expect("save");
    let loaded = load(&scratch.file("a.revo")).expect("load");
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
    save(&scratch.file("mid.revo"), &game).expect("save");
    let loaded = load(&scratch.file("mid.revo")).expect("load").expect("file exists");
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
    save(&scratch.file("h.revo"), &game).expect("save");
    let found = summary(&scratch.file("h.revo")).expect("summary").expect("file exists");
    assert_eq!(
        (found.name.as_str(), found.generations),
        ("header", 3),
        "name and progress without a full load"
    );
}

#[test]
fn saving_replaces_the_previous_file() {
    let scratch = Scratch::new("replace");
    save(&scratch.file("a.revo"), &sample("first")).expect("first save");
    let second = SaveGame::new("second", experiment(1), None, BTreeSet::new());
    save(&scratch.file("a.revo"), &second).expect("second save");
    assert_eq!(load(&scratch.file("a.revo")).expect("load"), Some(second), "the later save wins");
}

#[test]
fn a_missing_file_is_no_save_not_an_error() {
    let scratch = Scratch::new("missing");
    assert_eq!(
        load(&scratch.file("nope.revo")).expect("missing file is fine"),
        None,
        "no file, no save"
    );
}

#[test]
fn an_unwritable_path_is_an_io_error() {
    let scratch = Scratch::new("unwritable");
    let result = save(&scratch.file("no-such-folder/a.revo"), &sample("x"));
    assert!(matches!(result, Err(PersistenceError::Io(_))), "expected an io error, got {result:?}");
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
        format: HABITAT_FORMAT,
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

/// A stable fingerprint of some bytes (FNV-1a), to notice a changed layout.
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn the_binary_layout_is_pinned_to_the_save_format() {
    // Everything that is stored, with fixed content. If this fails you changed a stored
    // type (a field added, removed, moved or retyped): raise SAVE_FORMAT, then update the
    // expected value. Older files are then removed instead of being misread.
    let moment = DateTime::new(2026, 12, 23, 18, 4, 11);
    let unlocked =
        Unlocked::from([(AchievementId::Abiogenesis, moment), (AchievementId::Century, None)]);
    let tree = ExperimentConfig {
        habitat: HabitatId::OpenPlain.into(),
        founders: 12,
        lifespan_seconds: 2,
        ancestry: domain_experiment::AncestryRecord::Tree,
        ..ExperimentConfig::default()
    };
    let mut experiment = Experiment::new(tree);
    for _ in 0..3 {
        experiment.advance();
    }
    let in_progress = Some(experiment.begin());
    // The game version is part of the file but not of the layout: keep it fixed here.
    let game = SaveGame {
        game_version: "pinned".to_owned(),
        ..SaveGame::new("Layout", experiment, in_progress, BTreeSet::new())
    };
    let plain = postcard::to_allocvec(&game).expect("encode");
    let mut all = plain;
    all.extend(postcard::to_allocvec(&unlocked).expect("encode"));
    assert_eq!(
        (SAVE_FORMAT, fingerprint(&all)),
        (2, EXPECTED_LAYOUT),
        "the stored layout changed: raise SAVE_FORMAT and update EXPECTED_LAYOUT"
    );
}

const EXPECTED_LAYOUT: u64 = 10_134_416_381_741_109_170;

#[test]
fn a_file_that_is_not_ours_is_damaged_not_a_crash() {
    let scratch = Scratch::new("corrupt");
    for (content, what) in [
        (b"{ this is not ours".to_vec(), "text"),
        (Vec::new(), "an empty file"),
        (br#"{"format":1,"name":"old"}"#.to_vec(), "a JSON save of an earlier version"),
    ] {
        fs::write(scratch.file("a.revo"), content).expect("write");
        let result = load(&scratch.file("a.revo"));
        assert!(matches!(result, Err(PersistenceError::Damaged(_))), "{what}: {result:?}");
    }
}

#[test]
fn a_file_in_another_format_is_refused_with_both_numbers() {
    let scratch = Scratch::new("format");
    save(&scratch.file("a.revo"), &sample("x")).expect("save");
    let mut bytes = fs::read(scratch.file("a.revo")).expect("read");
    bytes[4] = 99;
    fs::write(scratch.file("a.revo"), bytes).expect("write");
    match load(&scratch.file("a.revo")) {
        Err(PersistenceError::Incompatible { found, supported }) => {
            assert_eq!((found, supported), (99, SAVE_FORMAT), "both formats are named");
        }
        other => panic!("expected Incompatible, got {other:?}"),
    }
    let summary = summary(&scratch.file("a.revo"));
    assert!(matches!(summary, Err(PersistenceError::Incompatible { .. })), "the summary as well");
}

#[test]
fn a_cut_off_or_scrambled_save_is_an_error_not_a_crash() {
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
    let mut scrambled = bytes.get(..9).expect("header").to_vec();
    scrambled[8] = 0;
    scrambled.extend([0xff_u8; 40]);
    fs::write(&path, scrambled).expect("write");
    assert!(
        matches!(load(&path), Err(PersistenceError::Encoding(_))),
        "a body that is no save: {:?}",
        load(&path)
    );
    assert!(library.games().expect("list").is_empty(), "the listing leaves it out");
}

#[test]
fn saves_are_binary_compressed_and_say_how_big_they_are() {
    let scratch = Scratch::new("binary");
    let library = Library::new(&scratch.0);
    let game = sample("Big");
    let path = library.save_game(&game).expect("save");
    assert!(path.ends_with("saves/big.revo"), "file name from the save name: {}", path.display());
    let bytes = fs::read(&path).expect("read");
    assert_eq!(bytes.get(..4), Some(b"rEvo".as_slice()), "our kind of file");
    let json = serde_json::to_vec(&game).expect("json").len();
    assert!(
        bytes.len() * 4 < json,
        "less than a quarter of the same save as JSON: {} of {json} bytes",
        bytes.len()
    );
    let listed = library.games().expect("list");
    assert_eq!(listed.len(), 1, "one save");
    assert_eq!(
        listed[0].1.bytes,
        u64::try_from(bytes.len()).expect("size"),
        "the listing knows the size on disk"
    );
    assert_eq!(listed[0].1.name, "Big", "and reads the name without loading the experiment");
}

#[test]
fn the_library_lists_named_saves_and_skips_broken_files() {
    let scratch = Scratch::new("library");
    let library = Library::new(&scratch.0);
    assert!(library.games().expect("empty library").is_empty(), "nothing saved yet");
    library.save_game(&sample("Wall Run #2")).expect("save");
    library.save_game(&sample("Alpha")).expect("save");
    fs::write(scratch.0.join("saves/broken.revo"), "nope").expect("write");
    fs::write(scratch.0.join("saves/notes.txt"), "not a save").expect("write");
    let names: Vec<String> =
        library.games().expect("list").into_iter().map(|(_, found)| found.name).collect();
    assert_eq!(names, vec!["Alpha", "Wall Run #2"], "readable saves, sorted by file name");
}

#[test]
fn settings_default_until_saved() {
    let scratch = Scratch::new("settings");
    let library = Library::new(scratch.0.join("fresh"));
    assert_eq!(library.settings(), Settings::default(), "no file yet");
    let chosen = Settings {
        locale: Locale::De,
        display: DisplayMode::Borderless,
        resolution: (1920, 1080),
        ui_scale: 115,
        music: Level { percent: 35, muted: true },
        ..Settings::default()
    };
    library.save_settings(chosen).expect("save");
    assert_eq!(library.settings(), chosen, "everything chosen is remembered");
    let stored = fs::read_to_string(scratch.0.join("fresh/settings.json")).expect("read");
    assert_eq!(
        stored,
        concat!(
            r#"{"format":1,"locale":"De","display":"borderless","resolution":[1920,1080],"#,
            r#""ui_scale":115,"overall":{"percent":80,"muted":false},"#,
            r#""music":{"percent":35,"muted":true},"effects":{"percent":70,"muted":false}}"#
        ),
        "plain JSON, readable and editable"
    );
    // A file from before the window and sound settings existed.
    fs::write(scratch.0.join("fresh/settings.json"), r#"{"format":1,"locale":"De"}"#)
        .expect("write");
    assert_eq!(
        library.settings(),
        Settings { locale: Locale::De, ..Settings::default() },
        "an older file keeps its language and gets the defaults for the rest"
    );
    // A file edited by hand to something the game does not offer.
    fs::write(scratch.0.join("fresh/settings.json"), r#"{"format":1,"ui_scale":3}"#)
        .expect("write");
    assert_eq!(library.settings().ui_scale, UI_SCALE_MIN, "out of range: brought back");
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
    assert_eq!(library.achievements(), unlocked, "read back as stored, moments included");
    let bytes = fs::read(scratch.0.join("fresh/achievements.revo")).expect("read");
    assert_eq!(bytes.get(..4), Some(b"rEvo".as_slice()), "a binary file of ours");
    assert_eq!(bytes.get(8), Some(&1), "with a compressed body");
    library.save_achievements(&Unlocked::new()).expect("reset");
    assert_eq!(library.achievements(), Unlocked::new(), "an empty set removes them all");
    fs::write(scratch.0.join("fresh/achievements.revo"), "garbage").expect("write");
    assert_eq!(library.achievements(), Unlocked::new(), "an unreadable file counts as none");
    let blocked = Library::new(scratch.0.join("fresh/achievements.revo"));
    assert!(
        matches!(blocked.save_achievements(&unlocked), Err(PersistenceError::Io(_))),
        "a folder that cannot be made is an io error"
    );
}

#[test]
fn files_of_another_version_are_removed_and_everything_else_stays() {
    let scratch = Scratch::new("outdated");
    let library = Library::new(&scratch.0);
    assert_eq!(library.discard_outdated().expect("empty folder"), Vec::<PathBuf>::new(), "nothing");
    let current = library.save_game(&sample("Current")).expect("save");
    library
        .save_settings(Settings { locale: Locale::De, ..Settings::default() })
        .expect("settings");
    library.save_achievements(&Unlocked::from([(AchievementId::Century, None)])).expect("save");
    library.save_habitat("My Bog", &HabitatId::TheMire.build()).expect("habitat");
    assert_eq!(library.discard_outdated().expect("all current"), Vec::<PathBuf>::new(), "all fine");

    // What the versions before the binary format left behind.
    for old in ["saves/old.json", "saves/older.json.gz", "achievements.json"] {
        fs::write(scratch.file(old), r#"{"format":1}"#).expect("write");
    }
    // A binary save of another format, and one that only carries our name.
    let mut other = fs::read(&current).expect("read");
    other[4] = 1;
    fs::write(scratch.file("saves/other.revo"), other).expect("write");
    fs::write(scratch.file("saves/fake.revo"), "not ours at all").expect("write");
    fs::write(scratch.file("saves/notes.txt"), "mine").expect("write");

    let mut removed: Vec<String> = library
        .discard_outdated()
        .expect("discard")
        .iter()
        .map(|path| path.strip_prefix(&scratch.0).expect("inside").display().to_string())
        .map(|path| path.replace('\\', "/"))
        .collect();
    removed.sort();
    assert_eq!(
        removed,
        [
            "achievements.json",
            "saves/fake.revo",
            "saves/old.json",
            "saves/older.json.gz",
            "saves/other.revo"
        ],
        "exactly what this version can never read"
    );
    assert!(removed.iter().all(|path| !scratch.file(path).exists()), "and it is gone");
    assert_eq!(library.games().expect("list").len(), 1, "the current save stays");
    assert_eq!(library.settings().locale, Locale::De, "the settings are never touched");
    assert_eq!(library.achievements().len(), 1, "and the achievements");
    assert_eq!(library.habitats().expect("list").len(), 1, "habitats are never touched");
    assert!(scratch.file("saves/notes.txt").exists(), "nor is a file that is not ours");
    assert_eq!(BINARY, "revo", "the extension of our files");
}

#[test]
fn a_habitat_file_in_another_format_is_left_out_and_kept() {
    let scratch = Scratch::new("habitat-format");
    let library = Library::new(&scratch.0);
    let path = library.save_habitat("My Bog", &HabitatId::TheMire.build()).expect("save");
    let other = fs::read_to_string(&path).expect("read").replacen(
        &format!("\"format\":{HABITAT_FORMAT}"),
        "\"format\":99",
        1,
    );
    fs::write(&path, other).expect("write");
    assert!(library.habitats().expect("list").is_empty(), "a format we cannot read is not offered");
    assert_eq!(library.discard_outdated().expect("discard"), Vec::<PathBuf>::new(), "nor removed");
    assert!(path.exists(), "the file stays for a version that can read it");
}
