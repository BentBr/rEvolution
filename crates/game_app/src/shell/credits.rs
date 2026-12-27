//! Who and what the game is made of. The same names are in `CREDITS.md`, with links and
//! licences; a test keeps the two and the workspace's dependencies together.

use domain_i18n::Msg;

use super::{Link, Row, Shell, UiAction};

/// A section of the credits and the names in it. Names are proper nouns: the same in
/// every language.
pub(crate) const CREDITS: [(Msg, &[&str]); 5] = [
    (Msg::CreditsMadeBy, &[MAKER]),
    (Msg::CreditsGraphics, &[MAKER]),
    (
        Msg::CreditsFonts,
        &[
            "Fredoka (SIL OFL 1.1)",
            "Atkinson Hyperlegible Next (SIL OFL 1.1)",
            "Nunito (SIL OFL 1.1)",
        ],
    ),
    (
        Msg::CreditsMusic,
        &[
            "Calm Ambient 1 (Synthwave 4k) and Mysterious Ambience (song21) - cynicmusic, \
             pixelsphere.org (CC0)",
            "Contemplation - Joth (CC0)",
            "Ambient Relaxing Loop - isaiah658 (CC0)",
            "Scientific - Alexandr Zhelanov (CC BY 4.0), opengameart.org/content/scientific",
            "Cathedral in the forest - congusbongus (CC0)",
            "Interface Sounds - Kenney, kenney.nl (CC0)",
        ],
    ),
    (
        Msg::CreditsBuiltWith,
        &[
            "Claude and Claude Code (Anthropic)",
            "Claude Design (Anthropic)",
            "Rust (MIT or Apache-2.0)",
            "Bevy (MIT or Apache-2.0)",
            "rayon, serde, serde_json, postcard, flate2, chrono, dirs, thiserror, toml, arboard, \
             bevy_embedded_assets, sys-locale, steamworks (MIT or Apache-2.0)",
            "winit (Apache-2.0), winresource, cargo_metadata (MIT)",
        ],
    ),
];

/// Who made the game, as the credits name them. The line leads to their website.
pub(crate) const MAKER: &str = "Slothlike - Bent Brüggemann - hello@slothlike.eu";

impl Shell {
    pub(super) fn credit_rows(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(Msg::Credits)),
            // Where the licence and every credit are to read.
            Row::Button(
                Link::Repository.address().to_owned(),
                UiAction::OpenLink(Link::Repository),
            ),
        ];
        for (section, names) in CREDITS {
            rows.push(Row::Group(self.label(section)));
            rows.extend(names.iter().map(|name| {
                let text = (*name).to_owned();
                // The maker's line leads to their website.
                if *name == MAKER {
                    Row::Button(text, UiAction::OpenLink(Link::Maker))
                } else {
                    Row::Text(text)
                }
            }));
        }
        rows.push(Row::Group(self.label(Msg::CreditsLicence)));
        rows.push(Row::Text(self.label(Msg::CreditsLicenceText)));
        rows.push(Row::Button("LICENSE".to_owned(), UiAction::OpenLink(Link::Licence)));
        rows.push(Row::Text(self.label(Msg::CreditsFile)));
        rows.push(Row::Button("CREDITS.md".to_owned(), UiAction::OpenLink(Link::Credits)));
        rows.push(self.back());
        rows
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::super::Screen;
    use super::*;

    fn root(file: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"))
    }

    /// The crates the workspace takes from outside, as named in the root manifest.
    fn dependencies() -> Vec<String> {
        let manifest = root("Cargo.toml");
        let table = manifest.split("[workspace.dependencies]").nth(1).unwrap();
        let table = table.split("\n[").next().unwrap();
        table
            .lines()
            .filter(|line| !line.starts_with([' ', '#', ']']) && line.contains(" = "))
            .filter(|line| !line.contains("path = "))
            .map(|line| line.split(" = ").next().unwrap().trim().to_owned())
            .collect()
    }

    #[test]
    fn the_credits_screen_names_every_section_and_goes_back_to_the_settings() {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Credits;
        let rows = shell.panel().rows;
        for (section, names) in CREDITS {
            assert!(rows.contains(&Row::Group(section.text(Locale::En).to_owned())), "{section:?}");
            for name in names {
                let shown = rows.iter().any(
                    |row| matches!(row, Row::Text(text) | Row::Button(text, _) if text == name),
                );
                assert!(shown, "{name} is shown");
            }
        }
        assert!(
            rows.iter().any(|row| matches!(row, Row::Text(text) if text.contains("LICENSE"))),
            "the licence is named: {rows:?}"
        );
        shell.locale = Locale::De;
        assert!(
            shell.panel().rows.contains(&Row::Group("Schriften".to_owned())),
            "the headings follow the language"
        );
        let _effects = shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Settings, "Escape leads back to the settings");
    }

    #[test]
    fn every_dependency_of_the_workspace_is_credited_in_the_game_and_in_the_file() {
        let shown: String = CREDITS.iter().flat_map(|(_, names)| names.iter().copied()).collect();
        let file = root("CREDITS.md");
        let crates = dependencies();
        assert!(crates.contains(&"bevy".to_owned()), "the manifest was read: {crates:?}");
        for name in crates {
            assert!(
                shown.to_lowercase().contains(&name),
                "{name} is used but missing in the game's credits (shell/credits.rs)"
            );
            assert!(file.contains(&format!("`{name}`")), "{name} is used but not in CREDITS.md");
        }
    }

    #[test]
    fn everything_credited_in_the_game_is_in_the_credits_file_and_the_assets_are_too() {
        let file = root("CREDITS.md");
        for name in [
            "Slothlike",
            "Bent Brüggemann",
            "Claude Code",
            "Claude Design",
            "Fredoka",
            "Rust",
            "Bevy",
        ] {
            assert!(file.contains(name), "{name} is credited in the game but not in CREDITS.md");
        }
        assert!(file.contains("Atkinson Hyperlegible Next"), "the text font");
        for track in [
            "Calm Ambient 1 (Synthwave 4k)",
            "Mysterious Ambience (song21)",
            "Contemplation",
            "Ambient Relaxing Loop",
            "Scientific",
            "Cathedral in the forest",
            "Interface Sounds",
        ] {
            assert!(file.contains(track), "{track} is played but not in CREDITS.md");
            let named =
                CREDITS.iter().any(|(_, names)| names.iter().any(|name| name.contains(track)));
            assert!(named, "{track} is played but not credited in the game");
        }
        // CC BY asks for the author by name, the licence and the source.
        let scientific = CREDITS
            .iter()
            .flat_map(|(_, names)| names.iter())
            .find(|name| name.starts_with("Scientific"))
            .expect("the CC BY track");
        for part in ["Alexandr Zhelanov", "CC BY 4.0", "opengameart.org/content/scientific"] {
            assert!(scientific.contains(part), "the credit of Scientific needs {part}");
        }
        // Every folder of pictures and every font file has to be accounted for.
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for entry in std::fs::read_dir(&assets).unwrap() {
            let folder = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(
                file.contains(&format!("`assets/{folder}`")),
                "assets/{folder} is shipped but CREDITS.md does not say where it comes from"
            );
        }
    }

    #[test]
    fn the_credits_link_to_the_repository_both_files_and_the_maker() {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Credits;
        let rows = shell.panel().rows;
        for (text, link, address) in [
            (Link::Repository.address(), Link::Repository, "https://github.com/BentBr/rEvolution"),
            ("LICENSE", Link::Licence, "https://github.com/BentBr/rEvolution/blob/main/LICENSE"),
            (
                "CREDITS.md",
                Link::Credits,
                "https://github.com/BentBr/rEvolution/blob/main/CREDITS.md",
            ),
            (MAKER, Link::Maker, "https://slothlike.eu"),
        ] {
            assert!(
                rows.contains(&Row::Button(text.to_owned(), UiAction::OpenLink(link))),
                "{text} is a button"
            );
            assert_eq!(
                shell.apply(UiAction::OpenLink(link)),
                vec![super::super::Effect::OpenLink(address)],
                "which opens {address} in the browser"
            );
        }
        let makers = rows
            .iter()
            .filter(|row| matches!(row, Row::Button(_, UiAction::OpenLink(Link::Maker))))
            .count();
        assert_eq!(makers, 2, "made by and designed by: the design is the maker's as well");
        assert!(
            MAKER.contains("Bent Brüggemann") && MAKER.contains("hello@slothlike.eu"),
            "by name"
        );
    }

    #[test]
    fn claude_is_named_among_what_the_game_is_built_with() {
        let section = |wanted: Msg| {
            CREDITS.iter().find(|(section, _)| *section == wanted).map(|(_, names)| *names).unwrap()
        };
        for name in ["Claude and Claude Code (Anthropic)", "Claude Design (Anthropic)"] {
            assert!(section(Msg::CreditsBuiltWith).contains(&name), "{name} is a tool");
            assert!(!section(Msg::CreditsMadeBy).contains(&name), "not a maker");
            assert!(!section(Msg::CreditsGraphics).contains(&name), "nor the designer");
        }
    }
}
