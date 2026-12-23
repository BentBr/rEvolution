//! Save and load of what outlives a session: the chronicle and the unlocked
//! achievements. Plain JSON, one file.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use domain_achievements::AchievementId;
use domain_chronicle::Chronicle;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Everything written to the save file.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SaveGame {
    pub chronicle: Chronicle,
    pub achievements: BTreeSet<AchievementId>,
}

/// Why a save file could not be written or read.
#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("save file could not be accessed: {0}")]
    Io(#[from] std::io::Error),
    #[error("save file is not valid: {0}")]
    Format(#[from] serde_json::Error),
}

/// Writes the save file, replacing any existing one.
///
/// # Errors
/// [`PersistenceError::Io`] when the file cannot be written.
pub fn save(path: &Path, game: &SaveGame) -> Result<(), PersistenceError> {
    let json = serde_json::to_string(game)?;
    fs::write(path, json)?;
    Ok(())
}

/// Reads the save file. A missing file is not an error: it yields `None`.
///
/// # Errors
/// [`PersistenceError::Io`] when the file exists but cannot be read,
/// [`PersistenceError::Format`] when its content is not a valid save.
pub fn load(path: &Path) -> Result<Option<SaveGame>, PersistenceError> {
    match fs::read_to_string(path) {
        Ok(json) => Ok(Some(serde_json::from_str(&json)?)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PersistenceError::Io(error)),
    }
}
