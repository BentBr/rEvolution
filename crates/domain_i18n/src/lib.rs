//! Translations: every text the game shows, in every supported language.
//!
//! A text is a [`Msg`]; [`Msg::text`] gives it in a [`Locale`]. The names are
//! in `messages.rs`, so using a text is checked by the compiler. The wording is
//! in TOML files, one folder per area and one file per language
//! (`i18n/menu/en.toml`, `i18n/menu/de.toml`, ...), embedded when the game is
//! built and read once. Texts with variable parts carry numbered placeholders
//! (`{0}`, `{1}`, ...) that [`fill`] replaces. The tests insist that no text is
//! missing, no entry is left over and placeholders agree across languages.

mod catalog;
mod date;
mod messages;
mod size;

pub use date::{DateTime, InvalidDateTime};
pub use messages::Msg;
use serde::{Deserialize, Serialize};
pub use size::size;

/// A language the game can be shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Locale {
    /// British English.
    #[default]
    En,
    De,
    Fr,
    Es,
    It,
    Pt,
    Nl,
    Sv,
    Pl,
    Uk,
}

impl Locale {
    /// Every language, in the order the game lists them.
    pub const ALL: [Self; 10] = [
        Self::En,
        Self::De,
        Self::Fr,
        Self::Es,
        Self::It,
        Self::Pt,
        Self::Nl,
        Self::Sv,
        Self::Pl,
        Self::Uk,
    ];

    /// The two-letter language code: the name of its translation files and of its flag.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::It => "it",
            Self::Pt => "pt",
            Self::Nl => "nl",
            Self::Sv => "sv",
            Self::Pl => "pl",
            Self::Uk => "uk",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|locale| locale.code() == code)
    }

    /// The language a tag of the operating system names, such as `de-DE`, `pt_BR.UTF-8`
    /// or `uk`: its part before the region decides, in any case. None for a language
    /// the game is not written in.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        let language = tag.split(['-', '_', '.', '@']).next()?.to_ascii_lowercase();
        Self::from_code(&language)
    }

    /// The language's own name for itself.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::It => "Italiano",
            Self::Pt => "Português",
            Self::Nl => "Nederlands",
            Self::Sv => "Svenska",
            Self::Pl => "Polski",
            Self::Uk => "Українська",
        }
    }
}

/// What is wrong with the translation files built into the game: a file that
/// cannot be read, a text without an entry, an entry that is no text.
/// Empty for every build that passed the tests.
#[must_use]
pub fn problems() -> &'static [String] {
    catalog::embedded().problems()
}

/// Replaces the placeholders `{0}`, `{1}`, ... in `template` with `args`.
///
/// A placeholder without a matching argument is left as it is, so a mistake
/// shows up on screen instead of vanishing. Arguments are inserted verbatim:
/// braces inside an argument are never read as placeholders.
#[must_use]
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let (before, tail) = rest.split_at(open);
        out.push_str(before);
        let inner_and_after = tail.strip_prefix('{').unwrap_or(tail);
        let replaced = inner_and_after.split_once('}').and_then(|(inner, after)| {
            let argument = inner.parse::<usize>().ok().and_then(|index| args.get(index))?;
            Some((*argument, after))
        });
        if let Some((argument, after)) = replaced {
            out.push_str(argument);
            rest = after;
        } else {
            out.push('{');
            rest = inner_and_after;
        }
    }
    out.push_str(rest);
    out
}

impl Msg {
    /// This text in `locale`, placeholders still in place.
    ///
    /// A text without an entry in its file shows its own name; the tests keep
    /// that from happening.
    #[must_use]
    pub fn text(self, locale: Locale) -> &'static str {
        catalog::embedded().text(self, locale).unwrap_or_else(|| self.name())
    }

    /// This text in `locale`, with its placeholders filled from `args`.
    #[must_use]
    pub fn with(self, locale: Locale, args: &[&str]) -> String {
        fill(self.text(locale), args)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The placeholder numbers a text uses.
    fn placeholders(text: &str) -> BTreeSet<usize> {
        (0..10).filter(|index| text.contains(&format!("{{{index}}}"))).collect()
    }

    #[test]
    fn a_tag_of_the_operating_system_names_its_language() {
        let named = [
            ("de-DE", Some(Locale::De)),
            ("pt_BR.UTF-8", Some(Locale::Pt)),
            ("uk", Some(Locale::Uk)),
            ("EN-gb", Some(Locale::En)),
            ("sv_SE@euro", Some(Locale::Sv)),
            ("ja-JP", None),
            ("C", None),
            ("", None),
        ];
        for (tag, language) in named {
            assert_eq!(Locale::from_tag(tag), language, "the language of {tag:?}");
        }
    }

    #[test]
    fn locale_codes_round_trip() {
        for locale in Locale::ALL {
            assert_eq!(Locale::from_code(locale.code()), Some(locale), "code of {}", locale.name());
        }
        assert_eq!(Locale::from_code("xx"), None, "unsupported language");
        let codes: BTreeSet<_> = Locale::ALL.into_iter().map(Locale::code).collect();
        assert_eq!(codes.len(), Locale::ALL.len(), "every language has a code of its own");
        assert_eq!(Locale::default(), Locale::En, "English is the default");
    }

    #[test]
    fn the_translation_files_have_no_problems() {
        assert_eq!(problems(), Vec::<String>::new(), "the files built into the game are sound");
    }

    #[test]
    fn every_message_has_a_text_in_every_locale() {
        for msg in Msg::ALL {
            for locale in Locale::ALL {
                assert!(
                    !msg.text(locale).trim().is_empty(),
                    "{msg:?} has no {} text",
                    locale.code()
                );
            }
        }
    }

    #[test]
    fn placeholders_agree_across_locales() {
        for msg in Msg::ALL {
            let english = placeholders(msg.text(Locale::En));
            for locale in Locale::ALL {
                assert_eq!(
                    placeholders(msg.text(locale)),
                    english,
                    "{msg:?}: {} uses different placeholders than en",
                    locale.code()
                );
            }
        }
    }

    #[test]
    fn every_language_is_actually_translated() {
        for locale in Locale::ALL.into_iter().filter(|locale| *locale != Locale::En) {
            let same =
                Msg::ALL.iter().filter(|msg| msg.text(Locale::En) == msg.text(locale)).count();
            // A few words are the same in two languages (rEvolution, Aggression, N, S, ...).
            assert!(
                same * 5 < Msg::ALL.len(),
                "{same} of {} texts are identical in en and {}",
                Msg::ALL.len(),
                locale.code()
            );
        }
    }

    #[test]
    fn every_language_has_the_same_number_of_keys_in_every_area() {
        use crate::messages::SOURCES;
        let keys = |toml: &str| {
            toml::from_str::<std::collections::BTreeMap<String, String>>(toml)
                .map_or_else(|_| BTreeSet::new(), |entries| entries.into_keys().collect())
        };
        let areas: BTreeSet<&str> = Msg::ALL.iter().map(|msg| msg.area()).collect();
        for area in areas {
            let wanted = Msg::ALL.iter().filter(|msg| msg.area() == area).count();
            let of = |locale: Locale| {
                SOURCES
                    .iter()
                    .find(|source| source.area == area && source.locale == locale)
                    .map(|source| keys(source.toml))
            };
            let english = of(Locale::En);
            assert_eq!(english.as_ref().map(BTreeSet::len), Some(wanted), "{area}/en.toml");
            for locale in Locale::ALL {
                let found = of(locale);
                assert_eq!(
                    found.as_ref().map(BTreeSet::len),
                    Some(wanted),
                    "{area}/{}.toml has another number of keys than the game has texts",
                    locale.code()
                );
                assert_eq!(found, english, "{area}/{}.toml has other keys than en", locale.code());
            }
        }
        let total = Msg::ALL.len();
        for locale in Locale::ALL {
            let count: usize = SOURCES
                .iter()
                .filter(|source| source.locale == locale)
                .map(|source| keys(source.toml).len())
                .sum();
            assert_eq!(
                count,
                total,
                "{} has {count} keys, the game has {total} texts",
                locale.code()
            );
        }
    }

    #[test]
    fn fill_replaces_numbered_placeholders() {
        assert_eq!(fill("{0} of {1} survived", &["7", "100"]), "7 of 100 survived", "in order");
        assert_eq!(
            fill("{1} before {0}, again {1}", &["a", "b"]),
            "b before a, again b",
            "any order, repeated"
        );
        assert_eq!(fill("nothing to fill", &["x"]), "nothing to fill", "no placeholder");
    }

    #[test]
    fn fill_leaves_what_it_cannot_fill() {
        assert_eq!(fill("{0} and {3}", &["a"]), "a and {3}", "missing argument stays visible");
        assert_eq!(
            fill("a {brace} and { open", &["x"]),
            "a {brace} and { open",
            "not a placeholder"
        );
        assert_eq!(fill("{0}", &["{1}"]), "{1}", "an argument is never expanded again");
    }

    #[test]
    fn with_fills_the_translated_text() {
        assert_eq!(Msg::Version.with(Locale::De, &["1.2"]), "Version 1.2", "German");
        assert_eq!(
            Msg::TopSeed.with(Locale::En, &["K3"]),
            Msg::TopSeed.text(Locale::En).replace("{0}", "K3"),
            "English"
        );
    }
}
