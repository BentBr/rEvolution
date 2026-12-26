//! The library: the folder that holds saved experiments, saved habitats and the settings.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use domain_achievements::AchievementId;
use domain_habitat::Habitat;
use domain_i18n::DateTime;
use serde::{Deserialize, Serialize};

use crate::binary::{self, BINARY};
use crate::habitat_file::HabitatFile;
use crate::settings::Settings;
use crate::{
    ACHIEVEMENTS_FORMAT, CAREER_FORMAT, Career, HABITAT_FORMAT, PersistenceError, SAVE_FORMAT,
    SETTINGS_FORMAT, SaveGame, SaveSummary, read_json, save, summary, write_json,
};

const APP_FOLDER: &str = "rEvolution";
/// The folder Windows keeps for the saves of games, inside the user's folder.
const WINDOWS_GAMES_FOLDER: &str = "Saved Games";
const SAVES: &str = "saves";
const HABITATS: &str = "habitats";
const SETTINGS: &str = "settings";
const ACHIEVEMENTS: &str = "achievements";
const CAREER: &str = "career";
const JSON: &str = "json";

/// The settings as stored: JSON, with the format they are in.
#[derive(Debug, Serialize, Deserialize)]
struct SettingsFile {
    format: u32,
    #[serde(flatten)]
    settings: Settings,
}

/// The achievements unlocked on this machine, over all experiments, each with the
/// moment it was unlocked.
pub type Unlocked = BTreeMap<AchievementId, Option<DateTime>>;

/// A habitat made in the habitat creator, as stored on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedHabitat {
    pub format: u32,
    pub name: String,
    /// What the player wrote about it; empty when nothing. Files from before the
    /// description existed read as "nothing".
    #[serde(default)]
    pub description: String,
    pub habitat: Habitat,
    /// Whether a full population of the player got home completely in it. Kept for as
    /// long as the habitat itself stays as it is.
    #[serde(default)]
    pub mastered: bool,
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

/// Whether the name of `path` ends in `.extension`.
fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|found| found == extension)
}

/// A save as versions before the binary format wrote it: `name.json` or `name.json.gz`.
fn is_legacy_save(path: &Path) -> bool {
    has_extension(path, JSON)
        || (has_extension(path, "gz") && has_extension(&path.with_extension(""), JSON))
}

/// The files directly in `folder` that `wanted` accepts, sorted by name. A missing
/// folder is empty.
fn files(folder: &Path, wanted: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>, PersistenceError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(PersistenceError::Io(error)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if wanted(&path) {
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

    fn file(&self, folder: &str, name: &str, extension: &str) -> Result<PathBuf, PersistenceError> {
        let folder = self.root.join(folder);
        fs::create_dir_all(&folder)?;
        Ok(folder.join(file_stem(name)).with_extension(extension))
    }

    /// The file of this name and kind directly in the data folder.
    fn own(&self, name: &str, extension: &str) -> PathBuf {
        self.root.join(name).with_extension(extension)
    }

    /// Removes what this version can never read: saves, achievements and the career
    /// written in another format (each kind has its own), the JSON files of the versions
    /// before the binary format among them. Custom habitats and the settings are never
    /// touched. Returns what was removed.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when a folder cannot be read or a file not removed.
    pub fn discard_outdated(&self) -> Result<Vec<PathBuf>, PersistenceError> {
        let own = [
            (self.own(ACHIEVEMENTS, JSON), None),
            (self.own(ACHIEVEMENTS, BINARY), Some(ACHIEVEMENTS_FORMAT)),
            (self.own(CAREER, BINARY), Some(CAREER_FORMAT)),
        ];
        let mut outdated: Vec<PathBuf> = own
            .into_iter()
            .filter(|(path, format)| format.is_none_or(|format| binary::is_outdated(path, format)))
            .map(|(path, _)| path)
            .filter(|path| path.is_file())
            .collect();
        outdated.extend(files(&self.root.join(SAVES), |path| {
            is_legacy_save(path)
                || (has_extension(path, BINARY) && binary::is_outdated(path, SAVE_FORMAT))
        })?);
        for path in &outdated {
            fs::remove_file(path)?;
        }
        Ok(outdated)
    }

    /// Saves an experiment under its name, replacing an earlier save of the same name.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_game(&self, game: &SaveGame) -> Result<PathBuf, PersistenceError> {
        let path = self.file(SAVES, &game.name, BINARY)?;
        save(&path, game)?;
        Ok(path)
    }

    /// Every readable save with its path, sorted by file name. Files that are
    /// broken or in another format are left out: a listing should not fail on one bad file.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder itself cannot be read.
    pub fn games(&self) -> Result<Vec<(PathBuf, SaveSummary)>, PersistenceError> {
        let saves = files(&self.root.join(SAVES), |path| has_extension(path, BINARY))?;
        Ok(saves
            .into_iter()
            .filter_map(|path| summary(&path).ok().flatten().map(|found| (path, found)))
            .collect())
    }

    /// The save whose file was written last, if there is one. It is not opened: whether
    /// it can be read shows when it is loaded.
    #[must_use]
    pub fn latest_game(&self) -> Option<PathBuf> {
        let saves = files(&self.root.join(SAVES), |path| has_extension(path, BINARY)).ok()?;
        saves
            .into_iter()
            .filter_map(|path| Some((fs::metadata(&path).ok()?.modified().ok()?, path)))
            .max()
            .map(|(_, path)| path)
    }

    /// Saves a custom habitat under `name`, with what the player wrote about it.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_habitat(
        &self,
        name: &str,
        description: &str,
        habitat: &Habitat,
    ) -> Result<PathBuf, PersistenceError> {
        let path = self.file(HABITATS, name, JSON)?;
        // Saved again as it was, a mastered habitat stays mastered; a changed one is
        // another habitat and has to be mastered again.
        let mastered =
            Self::stored(&path).is_some_and(|was| was.mastered && was.habitat == *habitat);
        write_json(&path, &HabitatFile::sealed(name, description, habitat, mastered))?;
        Ok(path)
    }

    fn stored(path: &Path) -> Option<SavedHabitat> {
        read_json::<HabitatFile>(path, HABITAT_FORMAT).ok().flatten().and_then(HabitatFile::opened)
    }

    /// Notes that the custom habitat saved as `name` was mastered - if it is still the
    /// very `habitat` the Evolies lived in. Says whether that was news.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the file cannot be written.
    pub fn note_mastered(&self, name: &str, habitat: &Habitat) -> Result<bool, PersistenceError> {
        let path = self.file(HABITATS, name, JSON)?;
        let Some(saved) = Self::stored(&path).filter(|saved| saved.habitat == *habitat) else {
            return Ok(false);
        };
        if saved.mastered {
            return Ok(false);
        }
        write_json(&path, &HabitatFile::sealed(&saved.name, &saved.description, habitat, true))?;
        Ok(true)
    }

    /// Every readable custom habitat that still passes validation, sorted by file name.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder itself cannot be read.
    pub fn habitats(&self) -> Result<Vec<SavedHabitat>, PersistenceError> {
        let stored = files(&self.root.join(HABITATS), |path| has_extension(path, JSON))?;
        Ok(stored
            .into_iter()
            .filter_map(|path| read_json::<HabitatFile>(&path, HABITAT_FORMAT).ok().flatten())
            .filter_map(HabitatFile::opened)
            .collect())
    }

    /// The stored settings; the defaults when none were stored or the file is unreadable.
    /// A setting the file does not have, or has out of range, gets a valid value.
    #[must_use]
    pub fn settings(&self) -> Settings {
        read_json::<SettingsFile>(&self.own(SETTINGS, JSON), SETTINGS_FORMAT)
            .ok()
            .flatten()
            .map_or_else(Settings::default, |file| file.settings.checked())
    }

    /// Stores the settings.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_settings(&self, settings: Settings) -> Result<(), PersistenceError> {
        fs::create_dir_all(&self.root)?;
        write_json(&self.own(SETTINGS, JSON), &SettingsFile { format: SETTINGS_FORMAT, settings })
    }

    /// The achievements unlocked so far, over all experiments; none when nothing
    /// was stored or the file is unreadable.
    #[must_use]
    pub fn achievements(&self) -> Unlocked {
        binary::read::<Unlocked>(&self.own(ACHIEVEMENTS, BINARY), ACHIEVEMENTS_FORMAT)
            .ok()
            .flatten()
            .map_or_else(Unlocked::new, |(unlocked, _)| unlocked)
    }

    /// Stores the unlocked achievements; an empty set removes them all.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_achievements(&self, achievements: &Unlocked) -> Result<(), PersistenceError> {
        fs::create_dir_all(&self.root)?;
        binary::write(
            &self.own(ACHIEVEMENTS, BINARY),
            achievements,
            ACHIEVEMENTS_FORMAT,
            |_| Ok(()),
        )
    }

    /// What the player did over all experiments; nothing when nothing was stored or
    /// the file is unreadable.
    #[must_use]
    pub fn career(&self) -> Career {
        binary::read::<Career>(&self.own(CAREER, BINARY), CAREER_FORMAT)
            .ok()
            .flatten()
            .map_or_else(Career::default, |(career, _)| career)
    }

    /// Stores the career.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder or file cannot be written.
    pub fn save_career(&self, career: &Career) -> Result<(), PersistenceError> {
        fs::create_dir_all(&self.root)?;
        binary::write(&self.own(CAREER, BINARY), career, CAREER_FORMAT, |_| Ok(()))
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
