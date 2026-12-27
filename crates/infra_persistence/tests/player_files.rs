//! Integration: the files that belong to the player and not to one experiment -
//! settings, unlocked achievements and the career - on a real file system.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use domain_achievements::AchievementId;
use domain_experiment::ExperimentConfig;
use domain_habitat::HabitatId;
use domain_i18n::{DateTime, Locale};
use infra_persistence::{
    Career, DisplayMode, Library, PersistenceError, Settings, UI_SCALE_MIN, Unlocked, Volume,
    fingerprint as fingerprint_of,
};

/// A unique scratch folder per test, removed when the guard drops.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("revolution-player-{}-{name}", std::process::id()));
        // If this fails, the test using the folder fails with the real reason.
        drop(fs::create_dir_all(&path));
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Best effort: nothing depends on the folder being gone.
        drop(fs::remove_dir_all(&self.0));
    }
}

#[test]
fn an_achievement_is_stored_as_its_position_which_never_changes() {
    // Unlocked achievements are kept across versions: a variant that moved would turn
    // one achievement into another. Append new ones at the end of `AchievementId`.
    let position = |id: AchievementId| postcard::to_allocvec(&id).expect("encode");
    assert_eq!(position(AchievementId::Abiogenesis), [0], "the first");
    assert_eq!(position(AchievementId::Hecatomb), [11], "the last of the first twelve");
    assert_eq!(position(AchievementId::Eon), [12], "the first appended one");
    assert_eq!(position(AchievementId::TarPit), [17], "the last that a chronicle earns");
    assert_eq!(position(AchievementId::TreeOfLife), [22], "the last of the first 23");
    assert_eq!(
        position(AchievementId::Mastered(HabitatId::OpenPlain)),
        [23, 0],
        "a habitat achievement: its own position, then that of the habitat"
    );
    assert_eq!(position(AchievementId::Mastered(HabitatId::TarFields)), [23, 6], "the seventh");
    assert_eq!(position(AchievementId::Ontogeny), [25], "the last of the first 26");
    assert_eq!(position(AchievementId::Extremophile), [26], "the last one");
    assert_eq!(
        position(AchievementId::Mastered(HabitatId::TheCatacombs)),
        [23, 10],
        "a habitat appended later: the same position, its own place among the habitats"
    );
}

#[test]
fn the_career_is_remembered_and_starts_empty() {
    let scratch = Scratch::new("career");
    let library = Library::new(scratch.0.join("fresh"));
    assert_eq!(library.career(), Career::default(), "nothing before the first save");
    let career = Career {
        adapted: BTreeSet::from([7, 9]),
        mastered: BTreeSet::from([HabitatId::OpenPlain, HabitatId::TheWall]),
        patience: true,
        half_home: false,
        explained: BTreeSet::from([0, 3]),
    };
    library.save_career(&career).expect("save");
    assert_eq!(library.career(), career, "read back as stored");
    fs::write(scratch.0.join("fresh/career.revo"), "garbage").expect("write");
    assert_eq!(library.career(), Career::default(), "an unreadable file counts as none");
}

#[test]
fn a_fingerprint_stands_for_seed_and_settings() {
    let config =
        ExperimentConfig { habitat: HabitatId::OpenPlain.into(), ..ExperimentConfig::default() };
    let base = fingerprint_of(&config);
    assert_eq!(base, fingerprint_of(&config), "the same experiment");
    let other_seed = ExperimentConfig { seed: config.seed.wrapping_add(1), ..config.clone() };
    assert_ne!(base, fingerprint_of(&other_seed), "another seed");
    let longer =
        ExperimentConfig { lifespan_seconds: config.lifespan_seconds + 1, ..config.clone() };
    assert_ne!(base, fingerprint_of(&longer), "another lifespan");
    let other_habitat = ExperimentConfig { habitat: HabitatId::TheWall.into(), ..config };
    assert_ne!(base, fingerprint_of(&other_habitat), "another habitat");
}

#[test]
fn settings_default_until_saved() {
    let scratch = Scratch::new("settings");
    let library = Library::new(scratch.0.join("fresh"));
    assert_eq!(library.settings(), Settings::default(), "no file yet");
    assert!(library.settings().language_from_system, "a first start: the system's language");
    let chosen = Settings {
        locale: Locale::De,
        language_from_system: false,
        display: DisplayMode::Borderless,
        resolution: (1920, 1080),
        ui_scale: 115,
        music: Volume { percent: 35, muted: true },
        everything_open: true,
        ..Settings::default()
    };
    library.save_settings(chosen).expect("save");
    assert_eq!(library.settings(), chosen, "everything chosen is remembered");
    let stored = fs::read_to_string(scratch.0.join("fresh/settings.json")).expect("read");
    assert_eq!(
        stored,
        concat!(
            r#"{"format":1,"locale":"De","language_from_system":false,"display":"borderless","#,
            r#""resolution":[1920,1080],"#,
            r#""ui_scale":115,"overall":{"percent":80,"muted":false},"#,
            r#""music":{"percent":35,"muted":true},"effects":{"percent":70,"muted":false},"#,
            r#""everything_open":true,"ask_unsaved":true}"#
        ),
        "plain JSON, readable and editable"
    );
    // A file that still names what the game once remembered after an extinction: the
    // answer belongs to one experiment now, and the rest of the file is read as it is.
    fs::write(
        scratch.0.join("fresh/settings.json"),
        r#"{"format":1,"locale":"De","ui_scale":115,"after_extinction":"last_save"}"#,
    )
    .expect("write");
    assert_eq!(
        library.settings(),
        Settings {
            locale: Locale::De,
            language_from_system: false,
            ui_scale: 115,
            ..Settings::default()
        },
        "a line the game no longer knows spoils nothing"
    );
    // A file from before the window and sound settings existed.
    fs::write(scratch.0.join("fresh/settings.json"), r#"{"format":1,"locale":"De"}"#)
        .expect("write");
    assert_eq!(
        library.settings(),
        Settings { locale: Locale::De, language_from_system: false, ..Settings::default() },
        "an older file keeps its language - it was chosen - and gets the defaults for the rest"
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
    assert_eq!(bytes.get(8), Some(&3), "with a compressed body, and sealed");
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
