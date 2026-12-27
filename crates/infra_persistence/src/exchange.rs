//! Habitats that leave the game and come into it: a file with its picture for
//! somebody else, and a file of somebody else among the player's own.
//!
//! A file from elsewhere is a file from anywhere. It comes in only if it is a plain
//! file of at most 1 MiB, parses as a habitat file of this format, carries a seal that
//! fits, holds a valid habitat with nothing larger than the creator makes it - and if
//! that habitat is one the creator could have made: of the standard size, every zone
//! and piece a real rectangle of finite numbers inside it, its texts without invisible
//! signs. Then the game writes a file of its own; of the foreign one nothing is kept.

use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use domain_habitat::{Habitat, STANDARD_HEIGHT, STANDARD_WIDTH};

use crate::habitat_file::HabitatFile;
use crate::library::{HABITATS, JSON};
use crate::preview::{Palette, png};
use crate::{
    HABITAT_FORMAT, Library, PersistenceError, SavedHabitat, file_stem, read_json, seal, write_json,
};

/// The folder of the habitats put out for others, in the data folder.
pub const SHARED: &str = "shared";
const PICTURE: &str = "png";
/// How much of a name is kept when a number has to follow it.
const MOST_BASE: usize = 58;

/// Signs nobody sees but that change how a text reads: they turn its direction, hide
/// in it, or join what stands apart.
const fn is_invisible(sign: char) -> bool {
    matches!(
        sign,
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'
    )
}

/// Whether `habitat` is one the creator could have made.
///
/// That is the standard size, and every zone and piece a rectangle of finite numbers,
/// with a size, inside it. A file can hold what no program of this game ever wrote -
/// numbers beyond all bounds, a rectangle turned inside out.
fn creator_made(habitat: &Habitat) -> bool {
    let bounds = habitat.bounds();
    let near = |value: f32, wanted: f32| (value - wanted).abs() < 0.5;
    let standard = near(bounds.min().x, 0.0)
        && near(bounds.min().y, 0.0)
        && near(bounds.max().x, STANDARD_WIDTH)
        && near(bounds.max().y, STANDARD_HEIGHT);
    let zones = [habitat.nursery(), habitat.refuge()];
    let mut areas = zones
        .iter()
        .chain(habitat.barriers())
        .chain(habitat.impediments())
        .chain(habitat.tar_pits());
    standard
        && areas.all(|area| {
            let (low, high) = (area.min(), area.max());
            [low.x, low.y, high.x, high.y].iter().all(|value| value.is_finite())
                && low.x < high.x
                && low.y < high.y
                && bounds.contains(low)
                && bounds.contains(high)
        })
}

/// What became of a habitat file from elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Imported {
    /// It is among the player's habitats now, under this name.
    Added(String),
    /// It is among the player's habitats now, as `name`: the player had a habitat
    /// called `wanted` already.
    Renamed { name: String, wanted: String },
    /// The player has this very habitat already, under this name.
    Known(String),
    /// A habitat that came from a store before was changed by its maker: the one of
    /// this name is what the maker made of it now.
    Renewed(String),
}

/// `wanted`, or `wanted` with the first number behind it that no habitat of `own`
/// has: two names with the same file name would be one file.
fn free_name(wanted: &str, own: &[SavedHabitat]) -> String {
    let taken = |name: &str| own.iter().any(|saved| file_stem(&saved.name) == file_stem(name));
    if !taken(wanted) {
        return wanted.to_owned();
    }
    let base: String = wanted.chars().take(MOST_BASE).collect();
    (2_u32..=u32::MAX)
        .map(|number| format!("{} {number}", base.trim_end()))
        .find(|name| !taken(name))
        .unwrap_or(base)
}

impl Library {
    /// Puts the custom habitat saved as `name` out for others: its file - as nobody
    /// has mastered it - and its picture beside it. Returns the folder they are in.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when there is no such habitat or the folder or a file
    /// cannot be written.
    pub fn share_habitat(
        &self,
        name: &str,
        palette: &Palette,
    ) -> Result<PathBuf, PersistenceError> {
        let saved = Self::stored(&self.file(HABITATS, name, JSON)?)
            .ok_or_else(|| PersistenceError::Io(Error::from(ErrorKind::NotFound)))?;
        let file = self.file(SHARED, &saved.name, JSON)?;
        let fresh = (false, false);
        write_json(
            &file,
            &HabitatFile::sealed(&saved.name, &saved.description, &saved.habitat, fresh),
        )?;
        seal::replace(&file.with_extension(PICTURE), &png(&saved.habitat, palette)?, |_| Ok(()))?;
        Ok(self.root().join(SHARED))
    }

    /// Takes the habitat file at `from` in among the player's habitats: not mastered,
    /// and under a name none of them has. A habitat the player has already is not
    /// taken in twice.
    ///
    /// # Errors
    /// [`PersistenceError::Io`] when the file is not there or cannot be read or
    /// written, [`PersistenceError::Format`] or [`PersistenceError::Incompatible`]
    /// when it is no habitat file of this format, [`PersistenceError::Damaged`] when
    /// it is no plain file, too large, not sealed, changed after it was sealed, or
    /// holds what the creator does not make.
    pub fn import_habitat(&self, from: &Path) -> Result<Imported, PersistenceError> {
        self.take_in(&foreign(from)?, None)
    }

    /// Places a checked habitat of somebody else. With `item` - what a store calls
    /// it - a habitat that came as the same item before is renewed in place: the
    /// store says which habitat it is, never the file.
    pub(crate) fn take_in(
        &self,
        foreign: &SavedHabitat,
        item: Option<u64>,
    ) -> Result<Imported, PersistenceError> {
        let own = self.habitats()?;
        let taken_in = (false, true);
        let earlier =
            own.iter().find(|saved| saved.imported && item.is_some() && saved.item == item);
        if let Some(earlier) = earlier {
            if earlier.habitat == foreign.habitat {
                return Ok(Imported::Known(earlier.name.clone()));
            }
            // Its maker changed it: it keeps its place and its name here, and has to
            // be mastered again.
            let file = HabitatFile::sealed(
                &earlier.name,
                &foreign.description,
                &foreign.habitat,
                taken_in,
            );
            let dates = (earlier.created, self.now().or(earlier.updated));
            write_json(
                &self.file(HABITATS, &earlier.name, JSON)?,
                &file.at_the_store(item).dated(dates),
            )?;
            return Ok(Imported::Renewed(earlier.name.clone()));
        }
        if let Some(same) = own.iter().find(|saved| saved.habitat == foreign.habitat) {
            return Ok(Imported::Known(same.name.clone()));
        }
        let name = free_name(&foreign.name, &own);
        let file = HabitatFile::sealed(&name, &foreign.description, &foreign.habitat, taken_in);
        let arrived = (self.now(), self.now());
        write_json(&self.file(HABITATS, &name, JSON)?, &file.at_the_store(item).dated(arrived))?;
        if name == foreign.name {
            return Ok(Imported::Added(name));
        }
        Ok(Imported::Renamed { name, wanted: foreign.name.clone() })
    }
}

/// Reads the habitat file at `from` as a file from anywhere: what it holds, if it
/// passes every check.
pub(crate) fn foreign(from: &Path) -> Result<SavedHabitat, PersistenceError> {
    let refused = |why: &str| PersistenceError::Damaged(why.to_owned());
    // A folder, a pipe or a device is not read at all: only a plain file.
    if fs::metadata(from).is_ok_and(|found| !found.is_file()) {
        return Err(refused("not a file"));
    }
    let file = read_json::<HabitatFile>(from, HABITAT_FORMAT)?
        .ok_or_else(|| PersistenceError::Io(Error::from(ErrorKind::NotFound)))?;
    if !file.is_sealed() {
        return Err(refused("no seal: not written by the game"));
    }
    let foreign = file.opened().ok_or_else(|| refused("not a habitat the game can use"))?;
    let mut texts = foreign.name.chars().chain(foreign.description.chars());
    if texts.any(is_invisible) || !creator_made(&foreign.habitat) {
        return Err(refused("not a habitat the creator makes"));
    }
    Ok(foreign)
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatId;
    use domain_math::{Rect, Vec2};

    use super::*;

    fn area(west: f32, south: f32, east: f32, north: f32) -> Rect {
        Rect::new(Vec2::new(west, south), Vec2::new(east, north))
    }

    fn standard() -> Rect {
        area(0.0, 0.0, STANDARD_WIDTH, STANDARD_HEIGHT)
    }

    /// A habitat in `bounds` with these impediments.
    fn with(bounds: Rect, impediments: Vec<Rect>) -> Habitat {
        Habitat::new(
            bounds,
            area(0.0, 100.0, 200.0, 800.0),
            area(1400.0, 100.0, 1600.0, 800.0),
            Vec::new(),
            impediments,
        )
    }

    /// What importing a sealed file of this content says.
    fn import(name: &str, about: &str, habitat: &Habitat) -> Result<Imported, PersistenceError> {
        let stored = serde_json::to_vec(habitat)?;
        let mark = crate::digest(&[name.as_bytes(), about.as_bytes(), &stored]);
        let dir =
            std::env::temp_dir().join(format!("revolution-strict-{}-{mark:x}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        fs::create_dir_all(&dir)?;
        let from = dir.join("from.json");
        let sealed = HabitatFile::sealed(name, about, habitat, (false, false));
        fs::write(&from, serde_json::to_vec(&sealed)?)?;
        let outcome = Library::new(dir.join("library")).import_habitat(&from);
        drop(fs::remove_dir_all(&dir));
        outcome
    }

    #[test]
    fn every_built_in_habitat_is_one_the_creator_could_have_made() {
        for id in HabitatId::ALL {
            assert!(creator_made(&id.build()), "{id:?} would not come in");
        }
        let fine = with(standard(), vec![area(600.0, 0.0, 800.0, 900.0)]);
        let taken = import("Fine", "As made", &fine).expect("comes in");
        assert_eq!(taken, Imported::Added("Fine".to_owned()), "what the creator makes comes in");
    }

    #[test]
    fn a_sealed_file_with_what_the_creator_never_makes_is_refused() {
        let wild = [
            ("another size", with(area(0.0, 0.0, 3200.0, 1800.0), Vec::new())),
            ("moved away", with(area(-100.0, 0.0, 1500.0, 900.0), Vec::new())),
            ("a piece outside", with(standard(), vec![area(1500.0, 0.0, 9000.0, 900.0)])),
            ("a piece without a size", with(standard(), vec![area(600.0, 300.0, 600.0, 500.0)])),
        ];
        for (what, habitat) in wild {
            let refused = import("Wild", "", &habitat);
            assert!(matches!(refused, Err(PersistenceError::Damaged(_))), "{what}: {refused:?}");
        }
        // Numbers a rectangle of the game never has: written into the file by hand,
        // sealed by somebody who knows how.
        let fine = with(standard(), vec![area(600.0, 0.0, 800.0, 900.0)]);
        let stored = serde_json::to_string(&fine).expect("json");
        let mut seen = 0;
        for (what, number) in [("beyond all bounds", "1e39"), ("inside out", "-50.0")] {
            let changed = stored.replacen("800.0", number, 1);
            assert_ne!(stored, changed, "the number was found");
            // A number no f32 holds may not even parse: refused one step earlier.
            if let Ok(habitat) = serde_json::from_str::<Habitat>(&changed) {
                seen += 1;
                assert!(!creator_made(&habitat), "{what} is not what the creator makes");
                // Written out again such a number is no number at all: either way it
                // does not come in.
                let refused = import("Wild", "", &habitat);
                assert!(refused.is_err(), "{what}: {refused:?}");
            }
        }
        assert!(seen >= 1, "at least the rectangle turned inside out was read and refused");
    }

    #[test]
    fn texts_with_signs_nobody_sees_are_refused() {
        let fine = with(standard(), Vec::new());
        for sign in ['\u{202e}', '\u{200b}', '\u{2066}', '\u{feff}'] {
            let name = import(&format!("Wa{sign}ll"), "", &fine);
            assert!(matches!(name, Err(PersistenceError::Damaged(_))), "{sign:?} in a name");
            let about = import("Wall", &format!("Find{sign} it"), &fine);
            assert!(matches!(about, Err(PersistenceError::Damaged(_))), "{sign:?} in a text");
        }
        let umlauts = import("Sümpfe über Öl", "Größer, schöner", &fine);
        assert!(umlauts.is_ok(), "letters of other languages are fine: {umlauts:?}");
    }

    #[test]
    fn a_taken_name_gets_the_next_free_number() {
        let saved = |name: &str| SavedHabitat {
            format: HABITAT_FORMAT,
            name: name.to_owned(),
            description: String::new(),
            habitat: HabitatId::TheWall.build(),
            mastered: false,
            imported: false,
            item: None,
            created: None,
            updated: None,
        };
        assert_eq!(free_name("Bog", &[]), "Bog", "free as it is");
        assert_eq!(free_name("Bog", &[saved("bog!")]), "Bog 2", "the file name counts");
        assert_eq!(free_name("Bog", &[saved("Bog"), saved("Bog 2")]), "Bog 3", "the next one");
        let long = "x".repeat(64);
        let numbered = free_name(&long, &[saved(&long)]);
        assert!(numbered.chars().count() <= 64, "still a name the game takes: {numbered}");
        assert!(numbered.ends_with(" 2"), "with its number: {numbered}");
    }
}
