//! Save and load of what outlives a session: experiments, custom habitats and
//! settings.
//!
//! Experiments and achievements are binary files (`.revo`, see [`binary`]):
//! compressed and compact, but tied to the exact layout of the stored types. A
//! file in another [`SAVE_FORMAT`] cannot be read and is removed by
//! [`Library::discard_outdated`]. Custom habitats and the settings are JSON:
//! small, hand-editable, and kept across versions.
//!
//! Every file carries the [`SAVE_FORMAT`] it was written in and the game
//! version that wrote it ([`GAME_VERSION`], the workspace version that
//! release-please maintains). A file in another format is refused with
//! [`PersistenceError::Incompatible`] instead of being misread.

mod binary;
mod habitat_file;
mod library;
mod seal;
mod settings;

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub use binary::BINARY;
use domain_achievements::AchievementId;
use domain_experiment::{Experiment, ExperimentConfig, Founders, limits};
use domain_habitat::HabitatId;
use domain_simulation::Generation;
pub use library::{Library, SavedHabitat, Unlocked, file_stem};
pub use seal::digest;
use serde::{Deserialize, Serialize};
pub use settings::{
    AfterExtinction, DisplayMode, Level, RESOLUTIONS, Settings, UI_SCALE_MAX, UI_SCALE_MIN,
    WINDOW_MAX, WINDOW_MIN,
};
use thiserror::Error;

/// Layout version of the saved experiments.
///
/// **Raise it with every change to a stored type** - a field added, removed,
/// reordered or retyped anywhere inside a saved experiment. Files of another format
/// are refused and removed. A test pins the layout and fails when this was forgotten.
pub const SAVE_FORMAT: u32 = 9;
/// Layout version of the achievements file.
///
/// It has its own number so that a new layout of the saves does not cost the player
/// what they unlocked. An achievement is stored as its position in `AchievementId`:
/// appending one changes nothing here.
pub const ACHIEVEMENTS_FORMAT: u32 = 2;
/// Layout version of the career file: what the player did over all experiments.
pub const CAREER_FORMAT: u32 = 3;
/// Layout version of the custom habitat files (JSON).
pub const HABITAT_FORMAT: u32 = 1;
/// Layout version of the settings file (JSON).
pub const SETTINGS_FORMAT: u32 = 1;
/// The game version written into every save file.
pub const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");
/// The largest JSON file the game reads (a habitat, the settings), in bytes.
const MOST_JSON: u64 = 1024 * 1024;
/// The longest name a saved experiment carries, in characters.
const MOST_NAME: usize = 64;

/// One saved experiment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveGame {
    /// The [`SAVE_FORMAT`] this file was written in.
    pub format: u32,
    /// The game version that wrote this file.
    pub game_version: String,
    /// The name the player gave this save.
    pub name: String,
    /// Finished generations at the time of saving, for listings.
    pub generations: u32,
    /// The complete state of the experiment.
    pub experiment: Experiment,
    /// The generation that was on screen, if the save was made mid-lifespan.
    pub in_progress: Option<Generation>,
    pub achievements: BTreeSet<AchievementId>,
    /// The Evolies the experiment was founded by, if they were not random ones, with
    /// the name of the save they came from: they found the habitat again after an
    /// extinction. Appended to the layout of format 9: a save written before it
    /// existed has none and is still read (see [`load`]).
    pub founders: Option<Founders>,
}

/// A save as it was written before the founders were kept: the same, without them.
#[derive(Deserialize)]
struct SaveGameBefore {
    format: u32,
    game_version: String,
    name: String,
    generations: u32,
    experiment: Experiment,
    in_progress: Option<Generation>,
    achievements: BTreeSet<AchievementId>,
}

impl From<SaveGameBefore> for SaveGame {
    fn from(before: SaveGameBefore) -> Self {
        Self {
            format: before.format,
            game_version: before.game_version,
            name: before.name,
            generations: before.generations,
            experiment: before.experiment,
            in_progress: before.in_progress,
            achievements: before.achievements,
            founders: None,
        }
    }
}

impl SaveGame {
    /// A save of `experiment` in the current format and game version.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        experiment: Experiment,
        in_progress: Option<Generation>,
        achievements: BTreeSet<AchievementId>,
    ) -> Self {
        Self {
            format: SAVE_FORMAT,
            game_version: GAME_VERSION.to_owned(),
            name: name.into(),
            generations: experiment.chronicle().generations(),
            founders: experiment.founders().cloned(),
            experiment,
            in_progress,
            achievements,
        }
    }
}

/// What the player did over all experiments, beyond the achievements themselves.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Career {
    /// The [`fingerprint`] of every experiment that reached total adaptation.
    pub adapted: BTreeSet<u64>,
    /// The built-in habitats in which a full population got home completely.
    pub mastered: BTreeSet<HabitatId>,
    /// Whether an experiment of the player reached ten generations.
    pub patience: bool,
    /// Whether at least half of a full population survived a generation.
    pub half_home: bool,
    /// The steps of the opening the game has explained to the player, by number.
    pub explained: BTreeSet<u8>,
}

/// A number that stands for an experiment's seed and settings.
///
/// The same for the same experiment, different (for all practical purposes) for any
/// other. FNV-1a over the stored form of the settings, so it does not depend on the
/// machine.
///
/// A release that changes what the settings hold changes the numbers: an experiment
/// adapted before and again after it then counts twice.
#[must_use]
pub fn fingerprint(config: &ExperimentConfig) -> u64 {
    postcard::to_allocvec(config)
        .unwrap_or_default()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

/// What a listing shows of a save file, read without loading the whole experiment.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SaveSummary {
    pub format: u32,
    pub game_version: String,
    pub name: String,
    pub generations: u32,
    /// Size of the file on disk in bytes. Not part of the file itself.
    #[serde(skip)]
    pub bytes: u64,
}

/// Why a file could not be written or read.
#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("file could not be accessed: {0}")]
    Io(#[from] std::io::Error),
    #[error("file is not valid: {0}")]
    Format(#[from] serde_json::Error),
    #[error("file could not be encoded or decoded: {0}")]
    Encoding(#[from] postcard::Error),
    #[error("file has format {found}; this version reads format {supported}")]
    Incompatible { found: u32, supported: u32 },
    #[error("file is damaged: {0}")]
    Damaged(String),
}

/// The part of a JSON file that says whether the rest can be read.
#[derive(Debug, Deserialize)]
struct Header {
    format: u32,
}

/// Reads a JSON file (custom habitats, settings) and checks that it is in format
/// `supported`. A missing file yields `None`.
fn read_json<T: for<'de> Deserialize<'de>>(
    path: &Path,
    supported: u32,
) -> Result<Option<T>, PersistenceError> {
    // A file of this game is small. One that is not is not read at all.
    if fs::metadata(path).is_ok_and(|file| file.len() > MOST_JSON) {
        return Err(PersistenceError::Damaged("larger than any file of the game".to_owned()));
    }
    match fs::read_to_string(path) {
        Ok(json) => {
            let header: Header = serde_json::from_str(&json)?;
            if header.format != supported {
                return Err(PersistenceError::Incompatible { found: header.format, supported });
            }
            Ok(Some(serde_json::from_str(&json)?))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PersistenceError::Io(error)),
    }
}

/// Writes a JSON file. It replaces the one that was there only after it was written
/// beside it, read back and found to hold a `T` again.
fn write_json<T: Serialize + for<'de> Deserialize<'de>>(
    path: &Path,
    value: &T,
) -> Result<(), PersistenceError> {
    seal::replace(path, &serde_json::to_vec(value)?, |read| {
        serde_json::from_slice::<T>(read)?;
        Ok(())
    })
}

/// Whether everything in `game` is something an experiment of this game can hold.
/// A save comes from a file, and a file can come from anywhere.
fn sound(game: &SaveGame) -> Result<(), PersistenceError> {
    game.experiment.check().map_err(|flaw| PersistenceError::Damaged(flaw.to_string()))?;
    if game.in_progress.as_ref().is_some_and(|generation| !Experiment::admits(generation)) {
        return Err(PersistenceError::Damaged("the generation on screen is not valid".to_owned()));
    }
    if game.founders.as_ref().is_some_and(|chosen| chosen.evolies.len() > limits::POPULATION) {
        return Err(PersistenceError::Damaged("more founders than a habitat holds".to_owned()));
    }
    if game.name.chars().count() > MOST_NAME || game.name.chars().any(char::is_control) {
        return Err(PersistenceError::Damaged("the name is not one the game gives".to_owned()));
    }
    Ok(())
}

/// Writes a save file (binary, compressed), replacing any existing one.
///
/// # Errors
/// [`PersistenceError::Io`] when the file cannot be written.
pub fn save(path: &Path, game: &SaveGame) -> Result<(), PersistenceError> {
    binary::write(path, game, SAVE_FORMAT, sound)
}

/// Reads a save file. A missing file is not an error: it yields `None`.
///
/// # Errors
/// [`PersistenceError::Io`] when the file exists but cannot be read,
/// [`PersistenceError::Damaged`] when it is not a file of this game or cannot be unpacked,
/// [`PersistenceError::Encoding`] when its content is not a valid save,
/// [`PersistenceError::Incompatible`] when it was written in another format.
pub fn load(path: &Path) -> Result<Option<SaveGame>, PersistenceError> {
    let read = match binary::read::<SaveGame>(path, SAVE_FORMAT) {
        // Written before the founders were kept: the file ends where they would begin.
        Err(PersistenceError::Encoding(_)) => binary::read::<SaveGameBefore>(path, SAVE_FORMAT)?
            .map(|(before, size)| (SaveGame::from(before), size)),
        other => other?,
    };
    let Some((mut game, _)) = read else { return Ok(None) };
    // The experiment does not store its founders itself: they stand beside it.
    game.experiment.found_again_by(game.founders.clone());
    sound(&game)?;
    Ok(Some(game))
}

/// Reads only the summary of a save file.
///
/// # Errors
/// As [`load`].
pub fn summary(path: &Path) -> Result<Option<SaveSummary>, PersistenceError> {
    Ok(binary::read::<SaveSummary>(path, SAVE_FORMAT)?
        .map(|(found, bytes)| SaveSummary { bytes, ..found }))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("revolution-sound-{name}"));
        drop(fs::remove_dir_all(&folder));
        fs::create_dir_all(&folder).expect("a folder");
        folder
    }

    /// A file exactly as the game writes it - but holding `game`, whatever that is.
    fn forged(path: &Path, game: &SaveGame) {
        fs::write(path, binary::encode(game, SAVE_FORMAT, true).expect("encode")).expect("write");
    }

    fn game(config: ExperimentConfig) -> SaveGame {
        SaveGame::new("Shared", Experiment::new(config), None, BTreeSet::new())
    }

    #[test]
    fn a_save_with_settings_no_experiment_can_have_is_neither_read_nor_written() {
        let folder = folder("settings");
        let path = folder.join("shared.revo");
        let endless =
            ExperimentConfig { lifespan_seconds: 4_000_000, ..ExperimentConfig::default() };
        forged(&path, &game(endless.clone()));
        let read = load(&path);
        assert!(
            matches!(&read, Err(PersistenceError::Damaged(why)) if why.contains("lifespan")),
            "a well-formed file with a lifespan of weeks is refused by name: {read:?}"
        );
        save(&path, &game(ExperimentConfig::default())).expect("a sound one is written");
        let refused = save(&path, &game(endless));
        assert!(matches!(refused, Err(PersistenceError::Damaged(_))), "nor is one written");
        let kept = load(&path).expect("reads").expect("there");
        assert_eq!(kept.experiment.config(), &ExperimentConfig::default(), "the good file stays");
        drop(fs::remove_dir_all(&folder));
    }

    #[test]
    fn a_save_with_a_name_no_dialog_gives_is_refused() {
        let folder = folder("name");
        let path = folder.join("shared.revo");
        for name in ["x".repeat(MOST_NAME + 1), "two\nlines".to_owned()] {
            let named = SaveGame { name, ..game(ExperimentConfig::default()) };
            forged(&path, &named);
            assert!(matches!(load(&path), Err(PersistenceError::Damaged(_))), "{:?}", named.name);
        }
        let longest = SaveGame { name: "x".repeat(MOST_NAME), ..game(ExperimentConfig::default()) };
        forged(&path, &longest);
        assert!(load(&path).is_ok(), "the longest name there is");
        drop(fs::remove_dir_all(&folder));
    }

    #[test]
    fn a_json_file_larger_than_any_of_the_game_is_not_read() {
        let folder = folder("json");
        let path = folder.join("huge.json");
        let padding = " ".repeat(usize::try_from(MOST_JSON).expect("fits") + 1);
        fs::write(&path, format!("{{\"format\":1}}{padding}")).expect("write");
        let read = read_json::<Header>(&path, 1);
        assert!(matches!(read, Err(PersistenceError::Damaged(_))), "refused unread");
        drop(fs::remove_dir_all(&folder));
    }
}
