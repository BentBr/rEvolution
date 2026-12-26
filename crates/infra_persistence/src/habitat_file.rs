//! The file of a custom habitat: what the game uses of it, who wrote it, and a seal.

use domain_habitat::Habitat;
use serde::{Deserialize, Serialize};

use crate::{GAME_VERSION, HABITAT_FORMAT, SavedHabitat, digest};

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
}

/// The longest name and description a habitat carries, in characters, and the most
/// pieces of one kind. The creator makes nothing larger.
const MOST_HABITAT_NAME: usize = 64;
const MOST_DESCRIPTION: usize = 240;
const MOST_PIECES: usize = 256;

impl HabitatFile {
    pub(crate) fn sealed(name: &str, description: &str, habitat: &Habitat, mastered: bool) -> Self {
        let mut file = Self {
            format: HABITAT_FORMAT,
            game_version: GAME_VERSION.to_owned(),
            seal: None,
            name: name.to_owned(),
            description: description.trim().to_owned(),
            habitat: habitat.clone(),
            mastered,
        };
        file.seal = Some(file.checksum());
        file
    }

    /// The checksum over everything but itself, in the stored order.
    fn checksum(&self) -> String {
        let habitat = postcard::to_allocvec(&self.habitat).unwrap_or_default();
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
        ]);
        format!("{sum:016x}")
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
        })
    }
}
