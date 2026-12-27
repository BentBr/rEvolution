//! The file of a custom habitat: what the game uses of it, who wrote it, and a seal.

use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use domain_habitat::Habitat;
use domain_i18n::DateTime;
use serde::{Deserialize, Serialize};

use crate::library::{HABITATS, JSON, files, has_extension};
use crate::{
    GAME_VERSION, HABITAT_FORMAT, Library, PersistenceError, SavedHabitat, digest, read_json,
    write_json,
};

/// A custom habitat as its file holds it: what [`SavedHabitat`] holds, the version of
/// the game that wrote it and a checksum over all of it. A file without a checksum is
/// one of an earlier build, or one made by hand: it is read, and checked like every
/// other. A file whose checksum does not fit was changed after it was written, and is
/// not read.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct HabitatFile {
    format: u32,
    #[serde(default)]
    game_version: String,
    #[serde(default)]
    seal: Option<String>,
    name: String,
    #[serde(default)]
    description: String,
    habitat: Habitat,
    #[serde(default)]
    mastered: bool,
    /// Made by somebody else and taken in from a file.
    #[serde(default)]
    imported: bool,
    /// What the store calls it, once the player has shared it there. Not under the
    /// seal: it says nothing about the habitat.
    #[serde(default)]
    item: Option<u64>,
    /// When it came to be among the player's habitats, and when it was last saved or
    /// renewed. Not under the seal either.
    #[serde(default)]
    created: Option<DateTime>,
    #[serde(default)]
    updated: Option<DateTime>,
}

/// When a habitat came to be among the player's habitats, and when it last changed.
pub(crate) type Dates = (Option<DateTime>, Option<DateTime>);

/// The longest name and description a habitat carries, in characters, and the most
/// pieces of one kind. The creator makes nothing larger.
const MOST_HABITAT_NAME: usize = 64;
const MOST_DESCRIPTION: usize = 240;
const MOST_PIECES: usize = 256;

impl HabitatFile {
    pub(crate) fn sealed(
        name: &str,
        description: &str,
        habitat: &Habitat,
        (mastered, imported): (bool, bool),
    ) -> Self {
        let mut file = Self {
            format: HABITAT_FORMAT,
            game_version: GAME_VERSION.to_owned(),
            seal: None,
            name: name.to_owned(),
            description: description.trim().to_owned(),
            habitat: habitat.clone(),
            mastered,
            imported,
            item: None,
            created: None,
            updated: None,
        };
        file.seal = Some(file.checksum());
        file
    }

    /// The same file, known to the store as `item`.
    pub(crate) const fn at_the_store(mut self, item: Option<u64>) -> Self {
        self.item = item;
        self
    }

    /// The same file with these dates: (created, updated).
    pub(crate) const fn dated(mut self, (created, updated): Dates) -> Self {
        self.created = created;
        self.updated = updated;
        self
    }

    /// The checksum over everything but itself, in the stored order.
    fn checksum(&self) -> String {
        let habitat = postcard::to_allocvec(&self.habitat).unwrap_or_default();
        // Only a habitat from elsewhere says so: the seal of every other file stays
        // what it was before files could be taken in.
        let origin: &[u8] = if self.imported { &[1] } else { &[] };
        let sum = digest(&[
            &self.format.to_le_bytes(),
            self.game_version.as_bytes(),
            &[0],
            self.name.as_bytes(),
            &[0],
            self.description.as_bytes(),
            &[0],
            &habitat,
            &[u8::from(self.mastered)],
            origin,
        ]);
        format!("{sum:016x}")
    }

    /// Whether the file carries a checksum: every file this game writes does.
    pub(crate) const fn is_sealed(&self) -> bool {
        self.seal.is_some()
    }

    /// What the game uses of the file - if its checksum fits (where it has one), the
    /// habitat is valid and nothing in it is larger than the creator makes it.
    pub(crate) fn opened(self) -> Option<SavedHabitat> {
        let plain = |text: &str, most: usize| {
            text.chars().count() <= most && !text.chars().any(char::is_control)
        };
        let pieces = [
            self.habitat.barriers().len(),
            self.habitat.impediments().len(),
            self.habitat.tar_pits().len(),
        ];
        let fits = self.seal.as_ref().is_none_or(|seal| *seal == self.checksum());
        let tame = plain(&self.name, MOST_HABITAT_NAME)
            && !self.name.trim().is_empty()
            && plain(&self.description, MOST_DESCRIPTION)
            && pieces.iter().all(|count| *count <= MOST_PIECES)
            && self.habitat.validate().is_ok();
        (fits && tame).then_some(SavedHabitat {
            format: self.format,
            name: self.name,
            description: self.description,
            habitat: self.habitat,
            mastered: self.mastered,
            imported: self.imported,
            item: self.item,
            created: self.created,
            updated: self.updated,
        })
    }
}

/// The custom habitats of a library.
impl Library {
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
        // The same holds for where it came from: changed, it is the player's own.
        let before = Self::stored(&path);
        let was = before.as_ref().filter(|was| was.habitat == *habitat);
        // The player's own stays the same item at the store, changed or not: sharing it
        // again renews it. Somebody else's, changed, is no longer that item.
        let item = before
            .as_ref()
            .filter(|before| !before.imported || was.is_some())
            .and_then(|before| before.item);
        let kept = was.map_or((false, false), |was| (was.mastered, was.imported));
        // Created once, where it is new; updated with every save that knows the time.
        let created = before.as_ref().and_then(|before| before.created).or_else(|| self.now());
        let updated = self.now().or_else(|| before.as_ref().and_then(|before| before.updated));
        let file = HabitatFile::sealed(name, description, habitat, kept)
            .at_the_store(item)
            .dated((created, updated));
        write_json(&path, &file)?;
        Ok(path)
    }

    pub(crate) fn stored(path: &Path) -> Option<SavedHabitat> {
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
        let noted = (true, saved.imported);
        let file = HabitatFile::sealed(&saved.name, &saved.description, habitat, noted);
        write_json(&path, &file.at_the_store(saved.item).dated((saved.created, saved.updated)))?;
        Ok(true)
    }

    /// Removes the habitat of this name for good. Saved experiments that ran in it
    /// hold their own copy and keep working.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] if there is no habitat of this name or its file cannot
    /// be removed.
    pub fn delete_habitat(&self, name: &str) -> Result<(), PersistenceError> {
        // The file the habitat was read from, whatever it is called: a file put
        // there by hand need not have the name the game would give it.
        let stored = files(&self.root().join(HABITATS), |path| has_extension(path, JSON))?;
        let holds = |path: &PathBuf| {
            read_json::<HabitatFile>(path, HABITAT_FORMAT)
                .ok()
                .flatten()
                .and_then(HabitatFile::opened)
                .is_some_and(|saved| saved.name == name)
        };
        let Some(file) = stored.into_iter().find(holds) else {
            return Err(PersistenceError::Io(Error::from(ErrorKind::NotFound)));
        };
        fs::remove_file(file)?;
        Ok(())
    }

    /// Every readable custom habitat that still passes validation, sorted by file name.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder itself cannot be read.
    pub fn habitats(&self) -> Result<Vec<SavedHabitat>, PersistenceError> {
        let stored = files(&self.root().join(HABITATS), |path| has_extension(path, JSON))?;
        Ok(stored
            .into_iter()
            .filter_map(|path| read_json::<HabitatFile>(&path, HABITAT_FORMAT).ok().flatten())
            .filter_map(HabitatFile::opened)
            .collect())
    }
}
