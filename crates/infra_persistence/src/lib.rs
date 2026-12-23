//! Save and load of what outlives a session: experiments, custom habitats and
//! settings. JSON, one file each. Saved experiments are gzip-compressed JSON
//! (`.json.gz`): still readable with any tool once unpacked, still tolerant of
//! fields added later, at a fraction of the size.
//!
//! Every file carries the [`SAVE_FORMAT`] it was written in and the game
//! version that wrote it ([`GAME_VERSION`], the workspace version that
//! release-please maintains). A file in another format is refused with
//! [`PersistenceError::Incompatible`] instead of being misread.

mod library;

use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;

use domain_achievements::AchievementId;
use domain_experiment::Experiment;
use domain_simulation::Generation;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
pub use library::{Library, SavedHabitat, Settings, Unlocked, file_stem};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Layout version of the save files. Raise it when an old file can no longer be read.
pub const SAVE_FORMAT: u32 = 1;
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
    #[error(
        "file has format {found}, written by version {game_version}; this version reads format {supported}"
    )]
    Incompatible { found: u32, supported: u32, game_version: String },
    #[error("file is damaged: {0}")]
    Damaged(String),
}

/// The file extension that makes [`save`] compress what it writes.
pub const COMPRESSED: &str = "gz";
/// How every gzip file starts.
const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];

/// The JSON in `bytes`, unpacked first when they are gzip.
fn text(bytes: Vec<u8>) -> Result<String, PersistenceError> {
    if bytes.starts_with(&GZIP_MAGIC) {
        let mut json = String::new();
        GzDecoder::new(bytes.as_slice())
            .read_to_string(&mut json)
            .map_err(|error| PersistenceError::Damaged(error.to_string()))?;
        Ok(json)
    } else {
        String::from_utf8(bytes).map_err(|error| PersistenceError::Damaged(error.to_string()))
    }
}

fn packed(json: &[u8]) -> Result<Vec<u8>, PersistenceError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(json)?;
    Ok(encoder.finish()?)
}

/// The part of any file of ours that says whether the rest can be read.
#[derive(Debug, Deserialize)]
struct Header {
    format: u32,
    #[serde(default)]
    game_version: String,
}

fn check_format(json: &str) -> Result<(), PersistenceError> {
    let header: Header = serde_json::from_str(json)?;
    if header.format == SAVE_FORMAT {
        Ok(())
    } else {
        Err(PersistenceError::Incompatible {
            found: header.format,
            supported: SAVE_FORMAT,
            game_version: header.game_version,
        })
    }
}

/// Reads and format-checks `path`, then parses it as `T`; also returns the size of
/// the file on disk. Plain and gzip-compressed JSON are both read. A missing file
/// yields `None`.
fn read_sized<T: for<'de> Deserialize<'de>>(
    path: &Path,
) -> Result<Option<(T, u64)>, PersistenceError> {
    match fs::read(path) {
        Ok(bytes) => {
            let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            let json = text(bytes)?;
            check_format(&json)?;
            Ok(Some((serde_json::from_str(&json)?, size)))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PersistenceError::Io(error)),
    }
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, PersistenceError> {
    Ok(read_sized(path)?.map(|(value, _)| value))
}

/// Writes `value` as JSON; compressed when the file name ends in `.gz`.
fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), PersistenceError> {
    let json = serde_json::to_vec(value)?;
    let compress = path.extension().is_some_and(|extension| extension == COMPRESSED);
    fs::write(path, if compress { packed(&json)? } else { json })?;
    Ok(())
}

/// Writes a save file, replacing any existing one. A path ending in `.gz` is
/// written gzip-compressed, any other as plain JSON.
///
/// # Errors
/// [`PersistenceError::Io`] when the file cannot be written.
pub fn save(path: &Path, game: &SaveGame) -> Result<(), PersistenceError> {
    write(path, game)
}

/// Reads a save file. A missing file is not an error: it yields `None`.
///
/// # Errors
/// [`PersistenceError::Io`] when the file exists but cannot be read,
/// [`PersistenceError::Damaged`] when it cannot be unpacked,
/// [`PersistenceError::Format`] when its content is not a valid save,
/// [`PersistenceError::Incompatible`] when it was written in another format.
pub fn load(path: &Path) -> Result<Option<SaveGame>, PersistenceError> {
    read(path)
}

/// Reads only the summary of a save file.
///
/// # Errors
/// As [`load`].
pub fn summary(path: &Path) -> Result<Option<SaveSummary>, PersistenceError> {
    Ok(read_sized::<SaveSummary>(path)?.map(|(found, bytes)| SaveSummary { bytes, ..found }))
}
