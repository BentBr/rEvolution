//! The library: the folder that holds saved experiments, saved habitats and the settings.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use domain_achievements::AchievementId;
use domain_habitat::Habitat;
use domain_i18n::{DateTime, Locale};
use serde::{Deserialize, Serialize};

use crate::{
    COMPRESSED, PersistenceError, SAVE_FORMAT, SaveGame, SaveSummary, read, save, summary, write,
};

const APP_FOLDER: &str = "rEvolution";
/// The folder Windows keeps for the saves of games, inside the user's folder.
const WINDOWS_GAMES_FOLDER: &str = "Saved Games";
const SAVES: &str = "saves";
const HABITATS: &str = "habitats";
const SETTINGS: &str = "settings.json";
const ACHIEVEMENTS: &str = "achievements.json";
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

/// The achievements unlocked on this machine, over all experiments, each with the
/// moment it was unlocked. `None` for one unlocked before moments were recorded.
pub type Unlocked = BTreeMap<AchievementId, Option<DateTime>>;

/// How the unlocked achievements are written: with their moments, or - by the
/// first version that stored them - as a plain list.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum StoredAchievements {
    Dated(Unlocked),
    Plain(BTreeSet<AchievementId>),
}

#[derive(Debug, Deserialize)]
struct AchievementsFile {
    achievements: StoredAchievements,
}

#[derive(Debug, Serialize)]
struct AchievementsOut<'a> {
    format: u32,
    achievements: &'a Unlocked,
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

/// Whether `path` is one of ours: `name.json`, or `name.json.gz` where `packed` files count.
fn is_json(path: &Path, packed: bool) -> bool {
    let plain = |file: &Path| file.extension().is_some_and(|extension| extension == EXTENSION);
    plain(path)
        || (packed
            && path.extension().is_some_and(|extension| extension == COMPRESSED)
            && plain(&path.with_extension("")))
}

/// The `.json` files directly in `folder` (with `packed`, the `.json.gz` ones as
/// well), sorted by name. A missing folder is empty.
fn json_files(folder: &Path, packed: bool) -> Result<Vec<PathBuf>, PersistenceError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(PersistenceError::Io(error)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if is_json(&path, packed) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Where the game keeps its files for a user whose home folder is `home`:
/// `~/.rEvolution` on macOS, `Saved Games\rEvolution` in the user's folder on Windows.
/// Other systems have their own data folder and get `None` here.
fn folder_in_home(home: &Path, system: &str) -> Option<PathBuf> {
    match system {
        "macos" => Some(home.join(format!(".{APP_FOLDER}"))),
        "windows" => Some(home.join(WINDOWS_GAMES_FOLDER).join(APP_FOLDER)),
        _ => None,
    }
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

    /// The library in the folder the platform expects: `~/.rEvolution` on macOS,
    /// `C:\Users\<name>\Saved Games\rEvolution` on Windows, the data folder elsewhere
    /// (`~/.local/share/rEvolution`); `None` where no such folder can be found.
    #[must_use]
    pub fn in_platform_folder() -> Option<Self> {
        dirs::home_dir()
            .and_then(|home| folder_in_home(&home, std::env::consts::OS))
            .or_else(|| dirs::data_dir().map(|folder| folder.join(APP_FOLDER)))
            .map(Self::new)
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

    /// Saves an experiment under its name, compressed, replacing an earlier save of
    /// the same name - also one that an earlier version wrote uncompressed.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_game(&self, game: &SaveGame) -> Result<PathBuf, PersistenceError> {
        let plain = self.file(SAVES, &game.name)?;
        let mut name = plain.clone().into_os_string();
        name.push(".");
        name.push(COMPRESSED);
        let path = PathBuf::from(name);
        save(&path, game)?;
        match fs::remove_file(&plain) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(PersistenceError::Io(error)),
            _ => Ok(path),
        }
    }

    /// Every readable save with its path, sorted by file name. Files that are
    /// broken or in another format are left out: a listing should not fail on one bad file.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder itself cannot be read.
    pub fn games(&self) -> Result<Vec<(PathBuf, SaveSummary)>, PersistenceError> {
        let files = json_files(&self.root.join(SAVES), true)?;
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
        let files = json_files(&self.root.join(HABITATS), false)?;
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

    /// The achievements unlocked so far, over all experiments; none when nothing
    /// was stored or the file is unreadable.
    #[must_use]
    pub fn achievements(&self) -> Unlocked {
        match read::<AchievementsFile>(&self.root.join(ACHIEVEMENTS)).ok().flatten() {
            Some(AchievementsFile { achievements: StoredAchievements::Dated(unlocked) }) => {
                unlocked
            }
            Some(AchievementsFile { achievements: StoredAchievements::Plain(list) }) => {
                list.into_iter().map(|id| (id, None)).collect()
            }
            None => Unlocked::new(),
        }
    }

    /// Stores the unlocked achievements; an empty set removes them all.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_achievements(&self, achievements: &Unlocked) -> Result<(), PersistenceError> {
        fs::create_dir_all(&self.root)?;
        let file = AchievementsOut { format: SAVE_FORMAT, achievements };
        write(&self.root.join(ACHIEVEMENTS), &file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_has_its_own_place_in_the_home_folder() {
        let home = Path::new("/home/ada");
        assert_eq!(
            folder_in_home(home, "macos"),
            Some(PathBuf::from("/home/ada/.rEvolution")),
            "a hidden folder in the home folder on macOS"
        );
        assert_eq!(
            folder_in_home(home, "windows"),
            Some(home.join("Saved Games").join("rEvolution")),
            "the folder for the saves of games on Windows"
        );
        assert_eq!(folder_in_home(home, "linux"), None, "elsewhere the data folder is used");
    }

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
