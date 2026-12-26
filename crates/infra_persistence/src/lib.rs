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
mod library;
mod settings;

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub use binary::BINARY;
use domain_achievements::AchievementId;
use domain_experiment::{Experiment, ExperimentConfig};
use domain_habitat::HabitatId;
use domain_simulation::Generation;
pub use library::{Library, SavedHabitat, Unlocked, file_stem};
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
pub const SAVE_FORMAT: u32 = 8;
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

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), PersistenceError> {
    fs::write(path, serde_json::to_vec(value)?)?;
    Ok(())
}

/// Writes a save file (binary, compressed), replacing any existing one.
///
/// # Errors
/// [`PersistenceError::Io`] when the file cannot be written.
pub fn save(path: &Path, game: &SaveGame) -> Result<(), PersistenceError> {
    binary::write(path, game, SAVE_FORMAT)
}

/// Reads a save file. A missing file is not an error: it yields `None`.
///
/// # Errors
/// [`PersistenceError::Io`] when the file exists but cannot be read,
/// [`PersistenceError::Damaged`] when it is not a file of this game or cannot be unpacked,
/// [`PersistenceError::Encoding`] when its content is not a valid save,
/// [`PersistenceError::Incompatible`] when it was written in another format.
pub fn load(path: &Path) -> Result<Option<SaveGame>, PersistenceError> {
    Ok(binary::read(path, SAVE_FORMAT)?.map(|(game, _)| game))
}

/// Reads only the summary of a save file.
///
/// # Errors
/// As [`load`].
pub fn summary(path: &Path) -> Result<Option<SaveSummary>, PersistenceError> {
    Ok(binary::read::<SaveSummary>(path, SAVE_FORMAT)?
        .map(|(found, bytes)| SaveSummary { bytes, ..found }))
}
