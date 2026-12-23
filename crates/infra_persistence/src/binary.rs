//! The binary file layout shared by saved experiments, settings and achievements.
//!
//! ```text
//! "rEvo"  4 bytes   what kind of file this is
//! format  4 bytes   SAVE_FORMAT, little endian
//! packed  1 byte    1 when the body is gzip-compressed
//! body    the rest  the value, encoded with postcard
//! ```
//!
//! The body has no field names and no room for "a field added later": any
//! change to a stored type changes its layout. That is what [`SAVE_FORMAT`]
//! is for - a file written in another format is never decoded, only refused
//! (and, by the library, removed).

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};

use crate::{PersistenceError, SAVE_FORMAT};

/// The file extension of every binary file of the game.
pub const BINARY: &str = "revo";

const MAGIC: [u8; 4] = *b"rEvo";
const HEADER: usize = 9;

/// What a file says about itself before anything of it is decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Written in the format this version reads.
    Current,
    /// One of ours, in another format.
    Other(u32),
    /// Not a file of this game, or cut off before its header ends.
    Foreign,
}

pub(crate) fn kind(bytes: &[u8]) -> Kind {
    let format = bytes
        .strip_prefix(&MAGIC)
        .and_then(|rest| rest.first_chunk::<4>())
        .map(|format| u32::from_le_bytes(*format));
    match format {
        Some(SAVE_FORMAT) if bytes.len() >= HEADER => Kind::Current,
        Some(SAVE_FORMAT) | None => Kind::Foreign,
        Some(other) => Kind::Other(other),
    }
}

/// The bytes of a file holding `value`; `pack` compresses the body.
pub(crate) fn encode<T: Serialize>(value: &T, pack: bool) -> Result<Vec<u8>, PersistenceError> {
    let body = postcard::to_allocvec(value)?;
    let mut file = MAGIC.to_vec();
    file.extend(SAVE_FORMAT.to_le_bytes());
    file.push(u8::from(pack));
    if pack {
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(&body)?;
        Ok(encoder.finish()?)
    } else {
        file.extend(body);
        Ok(file)
    }
}

/// The decoded body of a file, ready for postcard.
fn body(bytes: &[u8]) -> Result<Vec<u8>, PersistenceError> {
    match kind(bytes) {
        Kind::Current => {}
        Kind::Other(found) => {
            return Err(PersistenceError::Incompatible { found, supported: SAVE_FORMAT });
        }
        Kind::Foreign => {
            return Err(PersistenceError::Damaged("not a rEvolution file".to_owned()));
        }
    }
    let (header, rest) = bytes.split_at_checked(HEADER).unwrap_or((bytes, &[]));
    if header.last() == Some(&1) {
        let mut unpacked = Vec::new();
        GzDecoder::new(rest)
            .read_to_end(&mut unpacked)
            .map_err(|error| PersistenceError::Damaged(error.to_string()))?;
        Ok(unpacked)
    } else {
        Ok(rest.to_vec())
    }
}

/// Reads `path` as a `T`; also returns the size of the file on disk. `T` may be
/// the leading part of what the file holds (a summary of a save). A missing file
/// yields `None`.
pub(crate) fn read<T: for<'de> Deserialize<'de>>(
    path: &Path,
) -> Result<Option<(T, u64)>, PersistenceError> {
    match fs::read(path) {
        Ok(bytes) => {
            let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            let (value, _) = postcard::take_from_bytes(&body(&bytes)?)?;
            Ok(Some((value, size)))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PersistenceError::Io(error)),
    }
}

pub(crate) fn write<T: Serialize>(
    path: &Path,
    value: &T,
    pack: bool,
) -> Result<(), PersistenceError> {
    fs::write(path, encode(value, pack)?)?;
    Ok(())
}

/// Whether the file at `path` can never be read by this version: one of ours in
/// another format, or something else under our name. An unreadable or missing
/// file is not judged.
pub(crate) fn is_outdated(path: &Path) -> bool {
    let mut header = [0_u8; HEADER];
    let read = fs::File::open(path).and_then(|mut file| file.read(&mut header));
    read.is_ok_and(|length| kind(header.get(..length).unwrap_or(&header)) != Kind::Current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_names_its_kind_before_anything_is_decoded() {
        let current = encode(&7_u32, false).unwrap();
        assert_eq!(kind(&current), Kind::Current, "what this version writes");
        let mut other = current.clone();
        other[4] = other[4].wrapping_add(1);
        assert_eq!(kind(&other), Kind::Other(SAVE_FORMAT + 1), "another format");
        assert_eq!(kind(b"{\"format\":1}"), Kind::Foreign, "a JSON file of an earlier version");
        assert_eq!(kind(b""), Kind::Foreign, "an empty file");
        assert_eq!(kind(&current[..6]), Kind::Foreign, "cut off inside the header");
    }

    #[test]
    fn packed_and_plain_bodies_decode_to_the_same_value() {
        let value = (String::from("rEvolution"), vec![1.5_f32; 400]);
        let (plain, packed) = (encode(&value, false).unwrap(), encode(&value, true).unwrap());
        assert!(packed.len() * 4 < plain.len(), "repetition compresses: {}", packed.len());
        for file in [plain, packed] {
            let decoded: (String, Vec<f32>) = postcard::from_bytes(&body(&file).unwrap()).unwrap();
            assert_eq!(decoded, value, "the same value back");
        }
    }
}
