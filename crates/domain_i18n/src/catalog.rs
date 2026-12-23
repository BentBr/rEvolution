//! Reads the embedded translation files into one catalog, once.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::messages::{SOURCES, Source};
use crate::{Locale, Msg};

/// The key of a text in its TOML file: the variant name in `snake_case`.
/// A run of capitals stays together (`HeadingNE` -> `heading_ne`).
pub(crate) fn key(name: &str) -> String {
    let mut key = String::with_capacity(name.len().saturating_add(4));
    let mut after_small = false;
    for character in name.chars() {
        if character.is_uppercase() && after_small {
            key.push('_');
        }
        after_small = character.is_lowercase() || character.is_ascii_digit();
        key.extend(character.to_lowercase());
    }
    key
}

/// Every text in every language, and what was wrong with the files it came from.
#[derive(Debug, Default)]
pub(crate) struct Catalog {
    /// Text by variant name and language code.
    texts: BTreeMap<(&'static str, &'static str), String>,
    problems: Vec<String>,
}

impl Catalog {
    /// Reads `sources`. A file that cannot be read, a text without an entry and an
    /// entry without a text are recorded as problems instead of stopping the game.
    pub(crate) fn read(sources: &[Source]) -> Self {
        let mut catalog = Self::default();
        for source in sources {
            let file = format!("{}/{}.toml", source.area, source.locale.code());
            let mut entries = match toml::from_str::<BTreeMap<String, String>>(source.toml) {
                Ok(entries) => entries,
                Err(error) => {
                    catalog.problems.push(format!("{file}: {}", error.message()));
                    continue;
                }
            };
            for msg in Msg::ALL.iter().filter(|msg| msg.area() == source.area) {
                let wanted = key(msg.name());
                match entries.remove(&wanted) {
                    Some(text) => {
                        catalog.texts.insert((msg.name(), source.locale.code()), text);
                    }
                    None => catalog.problems.push(format!("{file}: `{wanted}` is missing")),
                }
            }
            catalog
                .problems
                .extend(entries.keys().map(|extra| format!("{file}: `{extra}` is not a text")));
        }
        catalog
    }

    pub(crate) fn text(&self, msg: Msg, locale: Locale) -> Option<&str> {
        self.texts.get(&(msg.name(), locale.code())).map(String::as_str)
    }

    pub(crate) fn problems(&self) -> &[String] {
        &self.problems
    }
}

/// The catalog of the embedded files, read on first use.
pub(crate) fn embedded() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| Catalog::read(SOURCES))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(locale: Locale, toml: &'static str) -> Source {
        Source { area: "menu", locale, toml }
    }

    #[test]
    fn keys_are_the_variant_names_in_snake_case() {
        for (name, expected) in [
            ("Title", "title"),
            ("NewExperiment", "new_experiment"),
            ("HudAdaptationNone", "hud_adaptation_none"),
            ("HeadingNE", "heading_ne"),
            ("HeadingN", "heading_n"),
            ("Level2Done", "level2_done"),
        ] {
            assert_eq!(key(name), expected, "key of {name}");
        }
    }

    #[test]
    fn the_embedded_files_hold_exactly_the_texts_of_the_game() {
        let catalog = embedded();
        assert_eq!(
            catalog.problems(),
            Vec::<String>::new(),
            "every file parses, no text is missing, no entry is left over"
        );
        assert_eq!(
            SOURCES.len(),
            Msg::ALL.iter().map(|msg| msg.area()).collect::<std::collections::BTreeSet<_>>().len()
                * Locale::ALL.len(),
            "one file per area and language"
        );
    }

    #[test]
    fn every_key_is_unique_within_its_area() {
        let mut seen = std::collections::BTreeSet::new();
        for msg in Msg::ALL {
            assert!(seen.insert((msg.area(), key(msg.name()))), "{msg:?} shares its key");
        }
    }

    #[test]
    fn a_missing_text_and_a_stray_entry_are_reported() {
        let catalog = Catalog::read(&[menu(Locale::En, "title = \"rEvolution\"\ntitel = \"x\"")]);
        assert_eq!(
            catalog.text(Msg::Title, Locale::En),
            Some("rEvolution"),
            "what is there is read"
        );
        assert_eq!(catalog.text(Msg::Title, Locale::De), None, "another language has its own file");
        assert_eq!(catalog.text(Msg::Quit, Locale::En), None, "nothing is made up");
        let problems = catalog.problems();
        assert!(
            problems.iter().any(|problem| problem == "menu/en.toml: `quit` is missing"),
            "the missing text is named: {problems:?}"
        );
        assert!(
            problems.iter().any(|problem| problem == "menu/en.toml: `titel` is not a text"),
            "the misspelt key is named: {problems:?}"
        );
    }

    #[test]
    fn a_broken_file_is_reported_and_the_others_are_still_read() {
        let catalog = Catalog::read(&[
            menu(Locale::De, "title = \"unfinished"),
            menu(Locale::En, "title = \"rEvolution\""),
        ]);
        assert!(
            catalog.problems().iter().any(|problem| problem.starts_with("menu/de.toml: ")),
            "the broken file is named: {:?}",
            catalog.problems()
        );
        assert_eq!(catalog.text(Msg::Title, Locale::En), Some("rEvolution"), "English still works");
        let numbers = Catalog::read(&[menu(Locale::En, "title = 3")]);
        assert_eq!(numbers.text(Msg::Title, Locale::En), None, "a text has to be a string");
        assert_eq!(
            numbers.problems().len(),
            1,
            "and that is one problem: {:?}",
            numbers.problems()
        );
    }

    #[test]
    fn a_text_without_an_entry_shows_its_name() {
        // Cannot happen with the embedded files (see above); this is what a slip would look like.
        assert_eq!(
            Catalog::default().text(Msg::Quit, Locale::En).unwrap_or(Msg::Quit.name()),
            "Quit",
            "the name of the text instead of nothing"
        );
    }
}
