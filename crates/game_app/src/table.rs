//! The achievements as a store wants them listed: the fixed name of each, its two
//! pictures, and its title and description in every language. Printed with
//! `--achievement-table`, to be entered where the store keeps them.

use std::io::{self, Write};

use domain_achievements::AchievementId;
use domain_i18n::Locale;

use crate::shell::achievement_texts;

/// What Steam calls the language (its "API language code").
pub(crate) const fn store_language(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "english",
        Locale::De => "german",
        Locale::Fr => "french",
        Locale::Es => "spanish",
        Locale::It => "italian",
        Locale::Pt => "portuguese",
        Locale::Nl => "dutch",
        Locale::Sv => "swedish",
        Locale::Pl => "polish",
        Locale::Uk => "ukrainian",
    }
}

/// Where the two pictures lie that Steam is given for `id`, from the root of the
/// repository: coloured for the unlocked achievement, grey for the locked one.
/// `scripts/steam-icons.sh` renders them from the badges.
fn icons(id: AchievementId) -> (String, String) {
    let folder = "packaging/steam/achievements";
    let name = id.api_name();
    (format!("{folder}/{name}_ACHIEVED.png"), format!("{folder}/{name}_UNACHIEVED.png"))
}

/// `text` between quotes, as JSON wants it.
fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for sign in text.chars() {
        match sign {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            sign if sign.is_control() => out.push(' '),
            sign => out.push(sign),
        }
    }
    out.push('"');
    out
}

/// Writes the table as JSON: one entry per achievement, in the order of the game.
/// Every achievement is hidden until it is unlocked, as it is in the game.
pub(crate) fn write(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    let last = AchievementId::ALL.len().saturating_sub(1);
    for (index, id) in AchievementId::ALL.into_iter().enumerate() {
        let (title, text) = achievement_texts(id);
        writeln!(out, "  {{")?;
        writeln!(out, "    {}: {},", quoted("api_name"), quoted(id.api_name()))?;
        writeln!(out, "    {}: true,", quoted("hidden"))?;
        let (icon, locked) = icons(id);
        writeln!(out, "    {}: {},", quoted("icon"), quoted(&icon))?;
        writeln!(out, "    {}: {},", quoted("icon_locked"), quoted(&locked))?;
        writeln!(out, "    {}: {{", quoted("texts"))?;
        let final_locale = Locale::ALL.len().saturating_sub(1);
        for (place, locale) in Locale::ALL.into_iter().enumerate() {
            let comma = if place == final_locale { "" } else { "," };
            writeln!(
                out,
                "      {}: {{ {}: {}, {}: {} }}{comma}",
                quoted(store_language(locale)),
                quoted("name"),
                quoted(title.text(locale)),
                quoted("description"),
                quoted(text.text(locale)),
            )?;
        }
        writeln!(out, "    }}")?;
        writeln!(out, "  }}{}", if index == last { "" } else { "," })?;
    }
    writeln!(out, "]")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn the_table_lists_every_achievement_in_every_language() {
        let mut out = Vec::new();
        write(&mut out).expect("written");
        let table = String::from_utf8(out).expect("text");
        assert!(table.starts_with("[\n") && table.ends_with("]\n"), "a list");
        let entries = table.matches("\"api_name\":").count();
        assert_eq!(entries, AchievementId::ALL.len(), "one entry for each achievement");
        assert_eq!(table.matches("\"hidden\": true").count(), entries, "all hidden until unlocked");
        for id in AchievementId::ALL {
            assert!(table.contains(&format!("\"{}\"", id.api_name())), "{id:?} by its fixed name");
        }
        for locale in Locale::ALL {
            let language = format!("\"{}\": {{", store_language(locale));
            assert_eq!(table.matches(&language).count(), entries, "{locale:?} for every entry");
        }
        assert!(table.contains("\"name\": \"Abiogenesis\""), "the English title");
        let icon = "\"icon\": \"packaging/steam/achievements/ABIOGENESIS_ACHIEVED.png\"";
        assert!(table.contains(icon), "its picture for Steam");
        // As many opening as closing signs, and no comma before one that closes.
        assert_eq!(table.matches('{').count(), table.matches('}').count(), "braces in pairs");
        assert!(!table.contains(",\n    }") && !table.contains(",\n]"), "no comma left over");
    }

    #[test]
    fn both_pictures_for_steam_are_there_for_every_achievement() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for id in AchievementId::ALL {
            let (icon, locked) = icons(id);
            for picture in <[String; 2]>::from((icon, locked)) {
                let bytes = std::fs::read(root.join(&picture)).unwrap_or_default();
                assert!(bytes.starts_with(b"\x89PNG"), "{picture} is missing or no picture");
            }
        }
    }

    #[test]
    fn every_language_has_a_name_at_the_store_and_texts_are_quoted_safely() {
        let languages: BTreeSet<&str> = Locale::ALL.into_iter().map(store_language).collect();
        assert_eq!(languages.len(), Locale::ALL.len(), "ten languages, ten names");
        assert_eq!(
            quoted("a \"b\" \\ c\nd\te"),
            "\"a \\\"b\\\" \\\\ c\\nd e\"",
            "as JSON wants it"
        );
    }
}
