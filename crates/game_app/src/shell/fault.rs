//! Why a file could not be written or read, in words of the game: what the operating
//! system or a library says about it is in their language, not in the player's.

use std::io;

use domain_i18n::{Locale, Msg};
use infra_persistence::PersistenceError;

/// Why saving or loading failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The file is not there.
    Missing,
    /// The game may not use the file or its folder.
    Denied,
    /// The disk is full.
    Full,
    /// Written in another format than this version reads.
    Outdated { found: u32, supported: u32 },
    /// It is not what the game wrote, or no longer whole.
    Damaged,
    /// Anything else the operating system refused.
    Other,
}

impl From<&io::Error> for Fault {
    fn from(error: &io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::Missing,
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => Self::Denied,
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::Full,
            // Not text at all, where text was expected: a picture, a program.
            io::ErrorKind::InvalidData => Self::Damaged,
            _ => Self::Other,
        }
    }
}

impl From<&PersistenceError> for Fault {
    fn from(error: &PersistenceError) -> Self {
        match error {
            PersistenceError::Io(error) => error.into(),
            PersistenceError::Incompatible { found, supported } => {
                Self::Outdated { found: *found, supported: *supported }
            }
            PersistenceError::Format(_)
            | PersistenceError::Encoding(_)
            | PersistenceError::Damaged(_) => Self::Damaged,
        }
    }
}

impl Fault {
    /// The reason, as the end of a sentence that says what failed.
    pub(crate) fn text(self, locale: Locale) -> String {
        let plain = |said: Msg| said.text(locale).to_owned();
        match self {
            Self::Missing => plain(Msg::FaultMissing),
            Self::Denied => plain(Msg::FaultDenied),
            Self::Full => plain(Msg::FaultFull),
            Self::Outdated { found, supported } => {
                Msg::FaultOutdated.with(locale, &[&found.to_string(), &supported.to_string()])
            }
            Self::Damaged => plain(Msg::FaultDamaged),
            Self::Other => plain(Msg::FaultOther),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_failure_is_told_in_the_language_of_the_player() {
        let io = |kind: io::ErrorKind| Fault::from(&PersistenceError::Io(io::Error::from(kind)));
        assert_eq!(io(io::ErrorKind::NotFound), Fault::Missing, "no such file");
        assert_eq!(io(io::ErrorKind::PermissionDenied), Fault::Denied, "not allowed");
        assert_eq!(io(io::ErrorKind::StorageFull), Fault::Full, "no room");
        assert_eq!(io(io::ErrorKind::TimedOut), Fault::Other, "whatever else");
        assert_eq!(io(io::ErrorKind::InvalidData), Fault::Damaged, "not what was expected");
        let old = PersistenceError::Incompatible { found: 9, supported: 10 };
        assert_eq!(Fault::from(&old), Fault::Outdated { found: 9, supported: 10 }, "a format");
        let broken = PersistenceError::Damaged("checksum".to_owned());
        assert_eq!(Fault::from(&broken), Fault::Damaged, "not whole");
        assert_eq!(
            Fault::from(&old).text(Locale::De),
            "die Datei hat Format 9, diese Version liest Format 10",
            "with its numbers, in German"
        );
        // Bug: the notice carried the words of the library and of the operating system -
        // English, or whatever the system speaks - into every language.
        let faults = [Fault::Missing, Fault::Denied, Fault::Full, Fault::Damaged, Fault::Other];
        for fault in faults {
            let said = fault.text(Locale::Uk);
            assert!(!said.is_ascii(), "{fault:?} is told in Ukrainian: {said}");
            assert_ne!(said, fault.text(Locale::En), "{fault:?} differs from the English");
        }
    }
}
