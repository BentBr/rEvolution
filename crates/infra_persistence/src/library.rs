//! The library: the folder that holds saved experiments, saved habitats and the settings.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use domain_habitat::Habitat;
use domain_i18n::Locale;
use serde::{Deserialize, Serialize};

use crate::{PersistenceError, SAVE_FORMAT, SaveGame, SaveSummary, read, save, summary, write};

const APP_FOLDER: &str = "rEvolution";
const SAVES: &str = "saves";
const HABITATS: &str = "habitats";
const SETTINGS: &str = "settings.json";
const EXTENSION: &str = "json";

/// What the player set once and expects to find again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Locale,
}

#[derive(Debug, Serialize, Deserialize)]
struct SettingsFile {
    format: u32,
    #[serde(flatten)]
    settings: Settings,
}

/// A habitat made in the habitat creator, as stored on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedHabitat {
    pub format: u32,
    pub name: String,
    pub habitat: Habitat,
}

/// A file name for `name`: lower-case letters and digits, everything else a dash.
///
/// Different names may share a file name ("My Bog" and "my bog!"); the later
/// save then replaces the earlier one, like saving under the same name does.
#[must_use]
pub fn file_stem(name: &str) -> String {
    let mut stem = String::new();
    for character in name.trim().chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            stem.push(character);
        } else if !stem.is_empty() && !stem.ends_with('-') {
            stem.push('-');
        }
    }
    let stem = stem.trim_end_matches('-');
    if stem.is_empty() { "unnamed".to_owned() } else { stem.to_owned() }
}

/// The `.json` files directly in `folder`, sorted by name. A missing folder is empty.
fn json_files(folder: &Path) -> Result<Vec<PathBuf>, PersistenceError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(PersistenceError::Io(error)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == EXTENSION) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// The folder all files of the game live in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The library in the platform's data folder (`~/Library/Application Support/rEvolution`,
    /// `%APPDATA%\rEvolution`, `~/.local/share/rEvolution`); `None` where there is no such folder.
    #[must_use]
    pub fn in_platform_folder() -> Option<Self> {
        dirs::data_dir().map(|folder| Self::new(folder.join(APP_FOLDER)))
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn file(&self, folder: &str, name: &str) -> Result<PathBuf, PersistenceError> {
        let folder = self.root.join(folder);
        fs::create_dir_all(&folder)?;
        Ok(folder.join(file_stem(name)).with_extension(EXTENSION))
    }

    /// Saves an experiment under its name, replacing an earlier save of the same name.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_game(&self, game: &SaveGame) -> Result<PathBuf, PersistenceError> {
        let path = self.file(SAVES, &game.name)?;
        save(&path, game)?;
        Ok(path)
    }

    /// Every readable save with its path, sorted by file name. Files that are
    /// broken or in another format are left out: a listing should not fail on one bad file.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder itself cannot be read.
    pub fn games(&self) -> Result<Vec<(PathBuf, SaveSummary)>, PersistenceError> {
        let files = json_files(&self.root.join(SAVES))?;
        Ok(files
            .into_iter()
            .filter_map(|path| summary(&path).ok().flatten().map(|found| (path, found)))
            .collect())
    }

    /// Saves a custom habitat under `name`.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_habitat(&self, name: &str, habitat: &Habitat) -> Result<PathBuf, PersistenceError> {
        let path = self.file(HABITATS, name)?;
        let saved =
            SavedHabitat { format: SAVE_FORMAT, name: name.to_owned(), habitat: habitat.clone() };
        write(&path, &saved)?;
        Ok(path)
    }

    /// Every readable custom habitat that still passes validation, sorted by file name.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder itself cannot be read.
    pub fn habitats(&self) -> Result<Vec<SavedHabitat>, PersistenceError> {
        let files = json_files(&self.root.join(HABITATS))?;
        Ok(files
            .into_iter()
            .filter_map(|path| read::<SavedHabitat>(&path).ok().flatten())
            .filter(|saved| saved.habitat.validate().is_ok())
            .collect())
    }

    /// The stored settings; the defaults when none were stored or the file is unreadable.
    #[must_use]
    pub fn settings(&self) -> Settings {
        read::<SettingsFile>(&self.root.join(SETTINGS))
            .ok()
            .flatten()
            .map_or_else(Settings::default, |file| file.settings)
    }

    /// Stores the settings.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_settings(&self, settings: Settings) -> Result<(), PersistenceError> {
        fs::create_dir_all(&self.root)?;
        write(&self.root.join(SETTINGS), &SettingsFile { format: SAVE_FORMAT, settings })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_stems_are_safe_file_names() {
        assert_eq!(file_stem("My Bog"), "my-bog", "spaces become dashes");
        assert_eq!(
            file_stem("  Wall / Run #2!  "),
            "wall-run-2",
            "symbols collapse, edges are trimmed"
        );
        assert_eq!(file_stem("Über Größe"), "über-größe", "letters of any alphabet stay");
        assert_eq!(file_stem("../../etc/passwd"), "etc-passwd", "no path can be smuggled in");
        assert_eq!(file_stem("???"), "unnamed", "nothing usable left");
        assert_eq!(file_stem(""), "unnamed", "empty name");
    }
}
