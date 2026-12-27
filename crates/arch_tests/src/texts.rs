//! No word in the window that is not translated.
//!
//! Every text the player reads comes from `domain_i18n`, in every language. `game_app`
//! therefore holds no words of its own: a string there names a picture, a file or a
//! key, never something to read. And what a library or the operating system says about
//! a failure is in their language, not in the player's - it is named by the game, not
//! passed on.

use std::fs;
use std::path::{Path, PathBuf};

/// Files of `game_app` that speak to someone else than the player in the window: the
/// command line (English, like every command line) and the credits (names of works,
/// their makers and licences).
const ELSEWHERE: &[&str] = &["cli.rs", "headless.rs", "shell/credits.rs"];

/// Names that are the same in every language.
const NAMES: &[&str] = &["rEvolution"];

/// Ways the words of a library or of the operating system get into a text.
const FOREIGN: &[&str] = &["error.to_string()", "{error}", "{error:", ":?}"];

/// Whether a string holds words to read.
///
/// That is a word with a capital letter in it, or two words with a space between them.
/// Placeholders (`{name}`) and escapes are not words; neither are files, addresses and
/// the fixed names. One word in small letters passes: so are pictures and keys named.
#[must_use]
pub fn reads_as_words(literal: &str) -> bool {
    // A file: no space, and an ending such as `.ttf`.
    let file = !literal.contains(char::is_whitespace)
        && literal.rsplit_once('.').is_some_and(|(_, ending)| {
            (2..=4).contains(&ending.len())
                && ending.chars().all(|sign| sign.is_ascii_lowercase() || sign.is_ascii_digit())
        });
    if file || literal.starts_with("https://") || NAMES.contains(&literal) {
        return false;
    }
    let mut plain = String::new();
    let (mut braces, mut escaped) = (0_u32, false);
    for sign in literal.chars() {
        if escaped {
            escaped = false;
            plain.push('|');
        } else if sign == '\\' {
            escaped = true;
        } else if sign == '{' {
            braces = braces.saturating_add(1);
            plain.push('|');
        } else if sign == '}' {
            braces = braces.saturating_sub(1);
        } else if braces == 0 {
            plain.push(sign);
        }
    }
    let word = |part: &str| part.chars().count() > 1 && part.chars().all(char::is_alphabetic);
    let capital = plain
        .split(|sign: char| !sign.is_alphabetic())
        .any(|part| word(part) && part.chars().any(char::is_uppercase));
    let pair = plain.split(' ').collect::<Vec<_>>().windows(2).any(|two| {
        let ends =
            two.first().and_then(|left| left.split(|sign: char| !sign.is_alphabetic()).next_back());
        let starts =
            two.get(1).and_then(|right| right.split(|sign: char| !sign.is_alphabetic()).next());
        ends.is_some_and(word) && starts.is_some_and(word)
    });
    capital || pair
}

/// The strings of `source` outside comments and the test module, each with the line
/// it starts in. The reason of a lint expectation and byte strings are left out.
#[must_use]
pub fn literals(source: &str) -> Vec<(usize, String)> {
    let code = source.split("#[cfg(test)]\nmod tests").next().unwrap_or(source);
    let signs: Vec<char> = code.chars().collect();
    let mut found = Vec::new();
    let mut before = String::new();
    let (mut at, mut line) = (0_usize, 1_usize);
    while let Some(&sign) = signs.get(at) {
        let next = signs.get(at.saturating_add(1)).copied();
        if sign == '/' && next == Some('/') {
            while signs.get(at).is_some_and(|within| *within != '\n') {
                at = at.saturating_add(1);
            }
        } else if sign == '\'' {
            // A character ('a', '\n') is skipped; a lifetime ('a) is just code.
            let closes = if next == Some('\\') { 3 } else { 2 };
            if signs.get(at.saturating_add(closes)) == Some(&'\'') {
                at = at.saturating_add(closes);
            }
            at = at.saturating_add(1);
        } else if sign == '"' {
            let (started, mut text) = (line, String::new());
            at = at.saturating_add(1);
            while let Some(&within) = signs.get(at) {
                at = at.saturating_add(1);
                if within == '"' {
                    break;
                }
                if within == '\n' {
                    line = line.saturating_add(1);
                }
                text.push(within);
                if within == '\\' {
                    text.extend(signs.get(at));
                    at = at.saturating_add(1);
                }
            }
            if !before.ends_with("reason=") && !before.ends_with('b') {
                found.push((started, text));
            }
            before.push('"');
        } else {
            if sign == '\n' {
                line = line.saturating_add(1);
            }
            if !sign.is_whitespace() {
                before.push(sign);
            }
            at = at.saturating_add(1);
        }
    }
    found
}

/// What in `source` would show the player words the game did not translate, as
/// `(line number, what is wrong)`.
#[must_use]
pub fn offences(source: &str) -> Vec<(usize, String)> {
    if source.contains("#![cfg(test)]") {
        return Vec::new();
    }
    let mut found: Vec<(usize, String)> = literals(source)
        .into_iter()
        .filter(|(_, literal)| reads_as_words(literal))
        .map(|(line, literal)| (line, format!("\"{literal}\" (a text belongs in domain_i18n)")))
        .collect();
    let code = source.split("#[cfg(test)]\nmod tests").next().unwrap_or(source);
    for (number, line) in code.lines().enumerate() {
        let said = line.split("//").next().unwrap_or(line);
        for foreign in FOREIGN {
            if said.contains(foreign) {
                found.push((
                    number.saturating_add(1),
                    format!("{foreign} (words of a library or the system: name the failure)"),
                ));
            }
        }
    }
    found.sort();
    found
}

fn sources_in(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources_in(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The sources of `game_app` that draw or word what the window shows.
#[must_use]
pub fn window_sources(workspace_root: &Path) -> Vec<PathBuf> {
    let root = workspace_root.join("crates").join("game_app").join("src");
    let mut found = Vec::new();
    sources_in(&root, &mut found);
    found.retain(|path| {
        let within = path.strip_prefix(&root).unwrap_or(path).to_string_lossy().replace('\\', "/");
        !ELSEWHERE.contains(&within.as_str())
    });
    found.sort();
    found
}

/// Every untranslated text in the window, one human-readable line each.
#[must_use]
pub fn untranslated(workspace_root: &Path) -> Vec<String> {
    window_sources(workspace_root)
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).unwrap_or_default();
            let shown = path.strip_prefix(workspace_root).unwrap_or(path).display().to_string();
            offences(&source)
                .into_iter()
                .map(move |(line, what)| format!("{shown}:{line}: {what}"))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(clippy::literal_string_with_formatting_args, reason = "patterns are the subject")]
    fn words_are_told_from_names_of_files_and_keys() {
        for words in [
            "Saving failed",
            "disk full",
            "Restart",
            "{0} of them",
            "über alles",
            "OK",
            "Read me.now",
        ] {
            assert!(reads_as_words(words), "{words:?} is something to read");
        }
        let names = [
            "habitat/{name}_tile.png",
            "fonts/Fredoka-SemiBold.ttf",
            "portrait_sheltered",
            "fast-forward",
            "{time} | {pace}",
            "{} {system}",
            "{}x",
            "/C",
            "{message}\\n\\n{}",
            "https://github.com/BentBr/rEvolution",
            "rEvolution",
            "",
        ];
        for name in names {
            assert!(!reads_as_words(name), "{name:?} is a name, a sign or a pattern");
        }
    }

    #[test]
    fn strings_are_found_with_their_line_outside_comments_and_tests() {
        let source = concat!(
            "// \"a comment\"\n",
            "#[expect(clippy::lint, reason = \"Said Why\")]\n",
            "fn f<'a>(x: &'a str) -> String {\n",
            "    let quote = '\"';\n",
            "    let bytes = b\"ABC\";\n",
            "    format!(\"Loading \\\"{x}\\\" failed\")\n",
            "}\n\n#[cfg(test)]\nmod tests {\n    const T: &str = \"Only A Test\";\n}\n",
        );
        let found = literals(source);
        assert_eq!(found, [(6, "Loading \\\"{x}\\\" failed".to_owned())], "the one text");
        let wrong = offences(source);
        assert_eq!(wrong.len(), 1, "and it is an offence: {wrong:?}");
        assert!(wrong[0].1.contains("domain_i18n"), "that says where it belongs: {wrong:?}");
        assert_eq!(
            offences("#![cfg(test)]\nconst T: &str = \"Only A Test\";\n"),
            [],
            "a test file"
        );
    }

    #[test]
    #[expect(clippy::literal_string_with_formatting_args, reason = "patterns are the subject")]
    fn the_words_of_a_library_or_the_system_are_found() {
        let passed = "let notice = Notice::SaveFailed(error.to_string());\n";
        assert_eq!(offences(passed).len(), 1, "an error passed on as it is");
        assert_eq!(offences("let said = format!(\"{error}\");\n").len(), 1, "or filled in");
        assert_eq!(offences("let said = format!(\"{shape:?}\");\n").len(), 1, "debug output");
        assert_eq!(offences("let fault = Fault::from(&error);\n"), [], "a named failure is fine");
        assert_eq!(offences("let count = kills.to_string();\n"), [], "and so is a number");
    }
}
