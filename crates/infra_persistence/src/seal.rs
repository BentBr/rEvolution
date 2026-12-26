//! What guards a file of the game: a checksum over its content, and a way of writing
//! that never leaves a half-written or unreadable file where a good one was.
//!
//! The checksum is a seal against accidents - a file cut short, a byte flipped, a
//! save edited by hand, a code mistyped. It is not a signature: the game is one
//! program that runs on the player's machine, so whatever it can compute, anybody
//! can. What keeps a file from another machine harmless is not the seal but that
//! everything read is checked before it is used (`Experiment::check`,
//! `Habitat::validate`, the bounds of the setup form).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::PersistenceError;

/// What every checksum of the game starts from, so that the checksum of a file is
/// not just the well-known hash of its bytes.
const TAG: &[u8] = b"rEvolution seal 1";

/// FNV-1a over `parts`, one after the other. The same on every machine.
#[must_use]
pub fn digest(parts: &[&[u8]]) -> u64 {
    let bytes = TAG.iter().chain(parts.iter().flat_map(|part| part.iter()));
    bytes.fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The file the bytes go to first: beside `path`, under a name no listing shows.
fn draft(path: &Path) -> PathBuf {
    let mut name = path.file_name().map_or_default(ToOwned::to_owned);
    name.push(".tmp");
    path.with_file_name(name)
}

fn written(draft: &Path, bytes: &[u8]) -> Result<Vec<u8>, PersistenceError> {
    let mut file = fs::File::create(draft)?;
    file.write_all(bytes)?;
    // On the disk, not in a buffer, before anything is judged by it.
    file.sync_all()?;
    drop(file);
    Ok(fs::read(draft)?)
}

/// Puts `bytes` at `path` - but only after they were written beside it, read back,
/// found to be the same and passed `check`. Until then the file that was at `path`
/// stays untouched; if anything fails it stays for good and the draft is removed.
///
/// # Errors
/// [`PersistenceError::Io`] when writing, reading back or replacing fails,
/// [`PersistenceError::Damaged`] when what was read back is not what was written,
/// or whatever `check` says about it.
pub(crate) fn replace(
    path: &Path,
    bytes: &[u8],
    check: impl FnOnce(&[u8]) -> Result<(), PersistenceError>,
) -> Result<(), PersistenceError> {
    let draft = draft(path);
    let outcome = written(&draft, bytes).and_then(|read| {
        if read != bytes {
            return Err(PersistenceError::Damaged("the written file does not read back".into()));
        }
        check(&read)?;
        Ok(fs::rename(&draft, path)?)
    });
    if outcome.is_err() {
        // Best effort: a draft that stays is never listed and is overwritten next time.
        drop(fs::remove_file(&draft));
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("revolution-seal-{name}"));
        drop(fs::remove_dir_all(&folder));
        fs::create_dir_all(&folder).expect("a folder");
        folder
    }

    #[test]
    fn the_checksum_is_fixed_and_tells_contents_apart() {
        assert_eq!(digest(&[b"abc"]), digest(&[b"a", b"bc"]), "parts are read as one text");
        assert_ne!(digest(&[b"abc"]), digest(&[b"abd"]), "another byte, another checksum");
        assert_ne!(digest(&[b""]), 0xcbf2_9ce4_8422_2325, "not the plain hash of the bytes");
        assert_eq!(digest(&[b"rEvolution"]), 0xfed2_0f2f_ad86_a697, "the same on every machine");
    }

    #[test]
    fn a_file_is_replaced_only_by_one_that_was_read_back_and_found_good() {
        let folder = folder("replace");
        let path = folder.join("save.revo");
        replace(&path, b"first", |_| Ok(())).expect("written");
        assert_eq!(fs::read(&path).expect("there"), b"first", "a new file");
        let refused = replace(&path, b"second", |read| {
            assert_eq!(read, b"second", "the check sees what is on the disk");
            Err(PersistenceError::Damaged("no good".to_owned()))
        });
        assert!(matches!(refused, Err(PersistenceError::Damaged(_))), "the check said no");
        assert_eq!(fs::read(&path).expect("there"), b"first", "the old file is untouched");
        assert!(!folder.join("save.revo.tmp").exists(), "and the draft is gone");
        replace(&path, b"third", |_| Ok(())).expect("written");
        assert_eq!(fs::read(&path).expect("there"), b"third", "a good one replaces it");
        assert!(!folder.join("save.revo.tmp").exists(), "no draft is left behind");
        drop(fs::remove_dir_all(&folder));
    }

    #[test]
    fn a_file_that_cannot_be_written_leaves_everything_as_it_was() {
        let folder = folder("missing");
        let path = folder.join("no-such-folder").join("save.revo");
        assert!(
            matches!(replace(&path, b"x", |_| Ok(())), Err(PersistenceError::Io(_))),
            "refused"
        );
        assert!(!path.exists(), "nothing appeared");
        drop(fs::remove_dir_all(&folder));
    }
}
