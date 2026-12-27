//! Habitats and the store: one of the player's laid out for the store to fetch, the
//! store's name for it kept, and what the store brought taken in.
//!
//! The store only moves files. What it brings is a file from anywhere and comes in
//! through [`Library::import_habitat`], like a file from a friend.

use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use crate::habitat_file::HabitatFile;
use crate::library::{HABITATS, JSON, files, has_extension};
use crate::preview::{Palette, png};
use crate::{Imported, Library, PersistenceError, file_stem, seal, write_json};

/// The folder in the data folder where habitats are laid out for the store.
pub const MARKET: &str = "market";
const PICTURE: &str = "png";

/// A habitat laid out for the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staged {
    pub name: String,
    pub description: String,
    /// A folder that holds the habitat file and nothing else.
    pub folder: PathBuf,
    /// Its picture, beside the folder.
    pub picture: PathBuf,
    /// What the store calls it, if it was shared before.
    pub item: Option<u64>,
}

fn missing() -> PersistenceError {
    PersistenceError::Io(Error::from(ErrorKind::NotFound))
}

impl Library {
    /// Lays the custom habitat saved as `name` out for the store: a folder with its
    /// file alone - as nobody has mastered it - and its picture beside the folder.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when there is no such habitat or the folder or a file
    /// cannot be written.
    pub fn stage_habitat(&self, name: &str, palette: &Palette) -> Result<Staged, PersistenceError> {
        let saved = Self::stored(&self.file(HABITATS, name, JSON)?).ok_or_else(missing)?;
        let stem = file_stem(&saved.name);
        let folder = self.root().join(MARKET).join(&stem);
        // Whatever an earlier try left there does not go to the store with it.
        match fs::remove_dir_all(&folder) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
            _ => fs::create_dir_all(&folder)?,
        }
        let fresh = (false, false);
        write_json(
            &folder.join(&stem).with_extension(JSON),
            &HabitatFile::sealed(&saved.name, &saved.description, &saved.habitat, fresh),
        )?;
        let picture = self.file(MARKET, &saved.name, PICTURE)?;
        seal::replace(&picture, &png(&saved.habitat, palette)?, |_| Ok(()))?;
        Ok(Staged {
            name: saved.name,
            description: saved.description,
            folder,
            picture,
            item: saved.item,
        })
    }

    /// Notes what the store calls the custom habitat saved as `name`.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when there is no such habitat or its file cannot be
    /// written.
    pub fn note_shared(&self, name: &str, item: u64) -> Result<(), PersistenceError> {
        let path = self.file(HABITATS, name, JSON)?;
        let saved = Self::stored(&path).ok_or_else(missing)?;
        let kept = (saved.mastered, saved.imported);
        let file = HabitatFile::sealed(&saved.name, &saved.description, &saved.habitat, kept);
        write_json(&path, &file.at_the_store(Some(item)).dated((saved.created, saved.updated)))
    }

    /// Takes in the habitat the store has put into `folder` as its `item`: the first
    /// habitat file directly in it, checked like every file from elsewhere. A habitat
    /// that came as the same item before is renewed, not added a second time.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the folder holds no such file or cannot be read;
    /// otherwise what [`Library::import_habitat`] says of the file.
    pub fn import_delivery(&self, folder: &Path, item: u64) -> Result<Imported, PersistenceError> {
        let found = files(folder, |path| has_extension(path, JSON))?;
        self.take_in(&crate::exchange::foreign(found.first().ok_or_else(missing)?)?, Some(item))
    }
}
