//! Names of files and what is in a folder.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::PersistenceError;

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
pub(crate) fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|found| found == extension)
}

/// The files directly in `folder` that `wanted` accepts, sorted by name. A missing
/// folder is empty.
pub(crate) fn files(
    folder: &Path,
    wanted: impl Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, PersistenceError> {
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
