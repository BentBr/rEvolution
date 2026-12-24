//! Who and what the game is made of. The same names are in `CREDITS.md`, with links and
//! licences; a test keeps the two and the workspace's dependencies together.

use domain_i18n::Msg;

use super::{Row, Shell, UiAction};

/// A section of the credits and the names in it. Names are proper nouns: the same in
/// every language.
pub(crate) const CREDITS: [(Msg, &[&str]); 5] = [
    (Msg::CreditsMadeBy, &["Bent Brüggemann", "Claude and Claude Code (Anthropic)"]),
    (Msg::CreditsGraphics, &["Bent Brüggemann", "Claude Design (Anthropic)"]),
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
            "Rust (MIT or Apache-2.0)",
            "Bevy (MIT or Apache-2.0)",
            "rayon, serde, serde_json, postcard, flate2, chrono, dirs, thiserror, toml, arboard, \
             bevy_embedded_assets (MIT or Apache-2.0)",
            "winit (Apache-2.0), winresource, cargo_metadata (MIT)",
        ],
    ),
];

/// Where the game's source is, and with it the licence and every credit.
pub(crate) const REPOSITORY: &str = "https://github.com/BentBr/rEvolution";

impl Shell {
    pub(super) fn credit_rows(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(Msg::Credits)),
            // Where the licence and every credit are to read.
            Row::Button(REPOSITORY.to_owned(), UiAction::OpenRepository),
        ];
        for (section, names) in CREDITS {
            rows.push(Row::Group(self.label(section)));
            rows.extend(names.iter().map(|name| Row::Text((*name).to_owned())));
        }
        rows.push(Row::Group(self.label(Msg::CreditsLicence)));
        rows.push(Row::Text(self.label(Msg::CreditsLicenceText)));
        rows.push(Row::Text(self.label(Msg::CreditsFile)));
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
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Credits;
        let rows = shell.panel().rows;
        for (section, names) in CREDITS {
            assert!(rows.contains(&Row::Group(section.text(Locale::En).to_owned())), "{section:?}");
            for name in names {
                assert!(rows.contains(&Row::Text((*name).to_owned())), "{name} is shown");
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
        for name in ["Bent Brüggemann", "Claude Code", "Claude Design", "Fredoka", "Rust", "Bevy"]
        {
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
    fn the_credits_link_to_the_repository_and_name_the_designer() {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Credits;
        let rows = shell.panel().rows;
        assert!(
            rows.contains(&Row::Button(REPOSITORY.to_owned(), UiAction::OpenRepository)),
            "the address is a button"
        );
        assert_eq!(
            shell.apply(UiAction::OpenRepository),
            vec![super::super::Effect::OpenLink("https://github.com/BentBr/rEvolution")],
            "which opens it in the browser"
        );
        let graphics = CREDITS.iter().find(|(section, _)| *section == Msg::CreditsGraphics);
        assert!(
            graphics.is_some_and(|(_, names)| names.contains(&"Bent Brüggemann")),
            "the design is the author's as well"
        );
    }
}
