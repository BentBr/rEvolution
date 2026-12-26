//! The binary file layout shared by saved experiments and achievements.
//!
//! ```text
//! "rEvo"  4 bytes   what kind of file this is
//! format  4 bytes   the format of this kind of file, little endian
//! flags   1 byte    bit 0: the body is gzip-compressed; bit 1: the file is sealed
//! body    ...       the value, encoded with postcard
//! seal    8 bytes   the checksum of everything before it, little endian (if sealed)
//! ```
//!
//! Every file written is sealed. A file without a seal is one of an earlier build:
//! it is still read. A sealed file whose checksum does not fit is damaged - cut
//! short, changed by hand or by a failing disk - and is refused.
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
use crate::seal::{digest, replace};

/// The file extension of every binary file of the game.
pub const BINARY: &str = "revo";

const MAGIC: [u8; 4] = *b"rEvo";
const HEADER: usize = 9;
const PACKED: u8 = 1;
const SEALED: u8 = 2;
const SEAL: usize = 8;
/// The most a body unpacks to. A file that claims more is not a save but a trap: a
/// few bytes can be made to unpack into all the memory there is.
const MOST_UNPACKED: u64 = 512 * 1024 * 1024;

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
    file.push(if pack { PACKED | SEALED } else { SEALED });
    let mut file = if pack {
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(&body)?;
        encoder.finish()?
    } else {
        file.extend(body);
        file
    };
    file.extend(digest(&[&file]).to_le_bytes());
    Ok(file)
}

/// What lies between the header and the seal, once the seal was found to fit - or
/// everything after the header, in a file of a build that did not seal yet.
fn sealed<'file>(
    flags: u8,
    rest: &'file [u8],
    header: &[u8],
) -> Result<&'file [u8], PersistenceError> {
    if flags & !(PACKED | SEALED) != 0 {
        return Err(PersistenceError::Damaged("unknown flags".to_owned()));
    }
    if flags & SEALED == 0 {
        return Ok(rest);
    }
    let broken = || PersistenceError::Damaged("the checksum does not fit".to_owned());
    let (content, seal) =
        rest.len().checked_sub(SEAL).and_then(|at| rest.split_at_checked(at)).ok_or_else(broken)?;
    let found = seal.first_chunk::<SEAL>().map(|bytes| u64::from_le_bytes(*bytes));
    if found == Some(digest(&[header, content])) { Ok(content) } else { Err(broken()) }
}

/// The decoded body of a file, ready for postcard.
fn body(bytes: &[u8], supported: u32) -> Result<Vec<u8>, PersistenceError> {
    unpacked(bytes, supported, None)
}

/// The decoded body of a file, or no more than its first `head` bytes: who wants to
/// know what a file is called need not unpack the whole of it. The checksum is
/// checked over the whole file either way.
fn unpacked(bytes: &[u8], supported: u32, head: Option<u64>) -> Result<Vec<u8>, PersistenceError> {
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
    let flags = header.last().copied().unwrap_or(0);
    let content = sealed(flags, rest, header)?;
    if flags & PACKED == 0 {
        return Ok(content.to_vec());
    }
    let mut unpacked = Vec::new();
    GzDecoder::new(content)
        .take(head.unwrap_or_else(|| MOST_UNPACKED.saturating_add(1)))
        .read_to_end(&mut unpacked)
        .map_err(|error| PersistenceError::Damaged(error.to_string()))?;
    if head.is_none() && u64::try_from(unpacked.len()).unwrap_or(u64::MAX) > MOST_UNPACKED {
        return Err(PersistenceError::Damaged("the file unpacks to more than a save holds".into()));
    }
    Ok(unpacked)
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

/// How much of a file is unpacked to read what it begins with.
const HEAD: u64 = 64 * 1024;

/// Reads what the file at `path` begins with as a `T` (the summary of a save), and
/// the size of the file on disk. Only the beginning is unpacked; a `T` that does not
/// fit in it is read from the whole file. A missing file yields `None`.
pub(crate) fn read_head<T: for<'de> Deserialize<'de>>(
    path: &Path,
    format: u32,
) -> Result<Option<(T, u64)>, PersistenceError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(PersistenceError::Io(error)),
    };
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let head = unpacked(&bytes, format, Some(HEAD))?;
    if let Ok((value, _)) = postcard::take_from_bytes::<T>(&head) {
        return Ok(Some((value, size)));
    }
    let whole = body(&bytes, format)?;
    let (value, _) = postcard::take_from_bytes::<T>(&whole)?;
    Ok(Some((value, size)))
}

/// Writes `value` to `path`, sealed and compressed. The file is written beside
/// `path` first, read back, decoded and shown to `sound`: only a file that holds a
/// value `sound` accepts replaces the one that was there.
pub(crate) fn write<T: Serialize + for<'de> Deserialize<'de>>(
    path: &Path,
    value: &T,
    format: u32,
    sound: impl FnOnce(&T) -> Result<(), PersistenceError>,
) -> Result<(), PersistenceError> {
    replace(path, &encode(value, format, true)?, |read| {
        let (held, _): (T, _) = postcard::take_from_bytes(&body(read, format)?)?;
        sound(&held)
    })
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

    #[test]
    fn a_sealed_file_that_was_changed_or_cut_short_is_refused() {
        let value = (String::from("rEvolution"), vec![7_u32; 50]);
        for pack in [false, true] {
            let file = encode(&value, FORMAT, pack).unwrap();
            assert!(body(&file, FORMAT).is_ok(), "as written, it reads");
            for at in [HEADER, file.len() / 2, file.len() - 1] {
                let mut changed = file.clone();
                changed[at] ^= 0x10;
                assert!(
                    matches!(body(&changed, FORMAT), Err(PersistenceError::Damaged(_))),
                    "packed {pack}: a byte changed at {at}"
                );
            }
            let cut = &file[..file.len() - 3];
            assert!(matches!(body(cut, FORMAT), Err(PersistenceError::Damaged(_))), "cut short");
            let mut unknown = file.clone();
            unknown[HEADER - 1] |= 0x80;
            assert!(matches!(body(&unknown, FORMAT), Err(PersistenceError::Damaged(_))), "flags");
        }
    }

    #[test]
    fn a_file_of_a_build_that_did_not_seal_yet_is_still_read() {
        let value = (String::from("rEvolution"), 7_u32);
        let mut old = MAGIC.to_vec();
        old.extend(FORMAT.to_le_bytes());
        old.push(0);
        old.extend(postcard::to_allocvec(&value).unwrap());
        let read: (String, u32) = postcard::from_bytes(&body(&old, FORMAT).unwrap()).unwrap();
        assert_eq!(read, value, "plain, without a seal");
    }

    #[test]
    fn a_file_is_only_replaced_by_one_whose_value_is_accepted() {
        let folder = std::env::temp_dir().join("revolution-binary-write");
        drop(fs::remove_dir_all(&folder));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("value.revo");
        write(&path, &1_u32, FORMAT, |_| Ok(())).unwrap();
        let refused = write(&path, &2_u32, FORMAT, |held| {
            assert_eq!(*held, 2, "the value as it was read back from the disk");
            Err(PersistenceError::Damaged("not this one".to_owned()))
        });
        assert!(refused.is_err(), "refused");
        let kept: (u32, u64) = read(&path, FORMAT).unwrap().unwrap();
        assert_eq!(kept.0, 1, "the file that was there is still there");
        drop(fs::remove_dir_all(&folder));
    }

    #[test]
    fn the_beginning_of_a_file_is_read_without_unpacking_all_of_it() {
        let dir = std::env::temp_dir().join(format!("revo-head-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("big.revo");
        // A name, then far more than the head holds.
        let value = (String::from("Hardy"), 41_u32, vec![7_u8; 1_000_000]);
        write(&path, &value, FORMAT, |_| Ok(())).unwrap();
        let (begun, size): ((String, u32), u64) = read_head(&path, FORMAT).unwrap().unwrap();
        assert_eq!(begun, (String::from("Hardy"), 41), "what the file begins with");
        assert_eq!(size, fs::metadata(&path).unwrap().len(), "and how large it is on disk");
        let head = unpacked(&fs::read(&path).unwrap(), FORMAT, Some(HEAD)).unwrap();
        assert_eq!(head.len(), 64 * 1024, "only the head was unpacked for it");
        // What does not fit in the head is still read: from the whole file.
        let (whole, _): ((String, u32, Vec<u8>), u64) = read_head(&path, FORMAT).unwrap().unwrap();
        assert_eq!(whole, value, "a value longer than the head");
        // A damaged file is not listed by its beginning either: the checksum covers all.
        let mut damaged = fs::read(&path).unwrap();
        let last = damaged.len() - 20;
        damaged[last] ^= 0xff;
        fs::write(&path, damaged).unwrap();
        assert!(read_head::<(String, u32)>(&path, FORMAT).is_err(), "damaged at its end");
        assert!(read_head::<u32>(&dir.join("none.revo"), FORMAT).unwrap().is_none(), "no file");
        fs::remove_dir_all(&dir).unwrap();
    }
}
