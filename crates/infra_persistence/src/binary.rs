//! The binary file layout shared by saved experiments and achievements.
//!
//! ```text
//! "rEvo"  4 bytes   what kind of file this is
//! format  4 bytes   the format of this kind of file, little endian
//! packed  1 byte    1 when the body is gzip-compressed
//! body    the rest  the value, encoded with postcard
//! ```
//!
//! The body has no field names and no room for "a field added later": any
//! change to a stored type changes its layout. That is what the format number
//! is for - a file written in another format is never decoded, only refused
//! (and, by the library, removed). Each kind of file has its own number: a new
//! layout of the saves must not cost the player their achievements.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};

use crate::PersistenceError;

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

pub(crate) fn kind(bytes: &[u8], supported: u32) -> Kind {
    let format = bytes
        .strip_prefix(&MAGIC)
        .and_then(|rest| rest.first_chunk::<4>())
        .map(|format| u32::from_le_bytes(*format));
    match format {
        Some(found) if found != supported => Kind::Other(found),
        Some(_) if bytes.len() >= HEADER => Kind::Current,
        Some(_) | None => Kind::Foreign,
    }
}

/// The bytes of a file holding `value` in `format`; `pack` compresses the body.
pub(crate) fn encode<T: Serialize>(
    value: &T,
    format: u32,
    pack: bool,
) -> Result<Vec<u8>, PersistenceError> {
    let body = postcard::to_allocvec(value)?;
    let mut file = MAGIC.to_vec();
    file.extend(format.to_le_bytes());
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
fn body(bytes: &[u8], supported: u32) -> Result<Vec<u8>, PersistenceError> {
    match kind(bytes, supported) {
        Kind::Current => {}
        Kind::Other(found) => {
            return Err(PersistenceError::Incompatible { found, supported });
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
    format: u32,
) -> Result<Option<(T, u64)>, PersistenceError> {
    match fs::read(path) {
        Ok(bytes) => {
            let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            let (value, _) = postcard::take_from_bytes(&body(&bytes, format)?)?;
            Ok(Some((value, size)))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PersistenceError::Io(error)),
    }
}

pub(crate) fn write<T: Serialize>(
    path: &Path,
    value: &T,
    format: u32,
) -> Result<(), PersistenceError> {
    fs::write(path, encode(value, format, true)?)?;
    Ok(())
}

/// Whether the file at `path` can never be read as `format`: one of ours in
/// another format, or something else under our name. An unreadable or missing
/// file is not judged.
pub(crate) fn is_outdated(path: &Path, format: u32) -> bool {
    let mut header = [0_u8; HEADER];
    let read = fs::File::open(path).and_then(|mut file| file.read(&mut header));
    read.is_ok_and(|length| kind(header.get(..length).unwrap_or(&header), format) != Kind::Current)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMAT: u32 = 7;

    #[test]
    fn a_file_names_its_kind_before_anything_is_decoded() {
        let current = encode(&7_u32, FORMAT, false).unwrap();
        assert_eq!(kind(&current, FORMAT), Kind::Current, "what this version writes");
        assert_eq!(kind(&current, FORMAT + 1), Kind::Other(FORMAT), "read as another format");
        let mut other = current.clone();
        other[4] = other[4].wrapping_add(1);
        assert_eq!(kind(&other, FORMAT), Kind::Other(FORMAT + 1), "another format");
        assert_eq!(kind(b"{\"format\":1}", FORMAT), Kind::Foreign, "a JSON file");
        assert_eq!(kind(b"", FORMAT), Kind::Foreign, "an empty file");
        assert_eq!(kind(&current[..6], FORMAT), Kind::Foreign, "cut off inside the header");
    }

    #[test]
    fn packed_and_plain_bodies_decode_to_the_same_value() {
        let value = (String::from("rEvolution"), vec![1.5_f32; 400]);
        let plain = encode(&value, FORMAT, false).unwrap();
        let packed = encode(&value, FORMAT, true).unwrap();
        assert!(packed.len() * 4 < plain.len(), "repetition compresses: {}", packed.len());
        for file in [plain, packed] {
            let decoded: (String, Vec<f32>) =
                postcard::from_bytes(&body(&file, FORMAT).unwrap()).unwrap();
            assert_eq!(decoded, value, "the same value back");
        }
    }
}
