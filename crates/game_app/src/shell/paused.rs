//! The pause menu: the game on one side, what can change of the experiment on the
//! other - each thing with how it is now.

use domain_i18n::Msg;

use super::field::preset_name;
use super::overview::value;
use super::panel::{Row, Sign};
use super::{Field, Screen, Shell, UiAction};

impl Shell {
    /// The habitat the experiment lives in, and the way to another one.
    pub(super) fn habitat_link(&self) -> Option<Row> {
        let running = self.running.as_ref().filter(|_| self.reaches(Screen::HabitatChange))?;
        let name = value(running, Field::Habitat, self.locale);
        Some(Row::Link {
            picture: Some(Box::new(running.habitat.build())),
            sign: Sign::Habitat,
            title: self.label(Msg::ChangeHabitat),
            text: Msg::PauseNow.with(self.locale, &[&name]),
            action: UiAction::Open(Screen::HabitatChange),
        })
    }

    /// The next habitat to master, once this one is.
    fn next_link(&self) -> Option<Row> {
        let next = self.next_habitat()?;
        Some(Row::Link {
            picture: Some(Box::new(next.build())),
            sign: Sign::Habitat,
            title: self.label(Msg::NextHabitat),
            text: self.label(preset_name(next)),
            action: UiAction::NextHabitat,
        })
    }

    /// The settings of the experiment, and how much was done to it so far.
    fn settings_link(&self) -> Option<Row> {
        if !self.tunes() {
            return None;
        }
        let done = self.changes().len();
        let text = if done == 0 {
            self.label(Msg::PauseNotChanged)
        } else {
            Msg::PauseChanges.with(self.locale, &[&done.to_string()])
        };
        Some(Row::Link {
            picture: None,
            sign: Sign::Settings,
            title: self.label(Msg::SettingsShort),
            text,
            action: UiAction::Open(Screen::ExperimentSettings),
        })
    }

    /// Who founds the experiment again after an extinction, and the way to others.
    pub(super) fn founders_link(&self) -> Option<Row> {
        if self.running.is_none() || !self.reaches(Screen::Refound) {
            return None;
        }
        let (sign, text) = match self.founded.as_deref() {
            None => (Sign::FoundersRandom, self.label(Msg::PauseFoundersRandom)),
            // A save without a name: said by what it is.
            Some("") => (Sign::FoundersSaved, self.label(Msg::FoundersPickTitle)),
            Some(name) => (Sign::FoundersSaved, Msg::PauseNow.with(self.locale, &[name])),
        };
        Some(Row::Link {
            picture: None,
            sign,
            title: self.label(Msg::FoundersChange),
            text,
            action: UiAction::Open(Screen::Refound),
        })
    }

    /// The game first - go on, save, start anew, leave - then, under their heading,
    /// what can change of the experiment. What is not open yet is left out.
    pub(super) fn pause(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(Msg::PausedTitle)),
            self.button(Msg::Resume, UiAction::Open(Screen::Lab)),
        ];
        if self.reaches(Screen::SaveDialog) {
            rows.push(self.button(Msg::SaveExperiment, UiAction::Open(Screen::SaveDialog)));
        }
        rows.push(self.button(Msg::Restart, UiAction::Restart));
        rows.push(self.button(Msg::MainMenu, UiAction::Open(Screen::MainMenu)));
        let links: Vec<Row> =
            [self.habitat_link(), self.next_link(), self.settings_link(), self.founders_link()]
                .into_iter()
                .flatten()
                .collect();
        if !links.is_empty() {
            rows.push(Row::Group(self.label(Msg::NextGenerationHeading)));
            rows.extend(links);
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;

    use super::super::Layout;
    use super::*;

    fn paused(mut shell: Shell) -> Shell {
        shell.running = Some(ExperimentConfig { seed: 36, ..ExperimentConfig::default() });
        shell.screen = Screen::Pause;
        shell
    }

    fn links(shell: &Shell) -> Vec<(String, String, UiAction)> {
        let rows = shell.panel().rows.into_iter();
        rows.filter_map(|row| match row {
            Row::Link { title, text, action, .. } => Some((title, text, action)),
            _ => None,
        })
        .collect()
    }

    fn buttons(shell: &Shell) -> Vec<String> {
        let rows = shell.panel().rows.into_iter();
        rows.filter_map(|row| if let Row::Button(label, _) = row { Some(label) } else { None })
            .collect()
    }

    #[test]
    fn the_pause_menu_has_the_game_on_one_side_and_the_experiment_on_the_other() {
        let shell = paused(Shell::unlocked(Locale::En, &ExperimentConfig::default()));
        let panel = shell.panel();
        assert_eq!(panel.layout, Layout::Pause, "a layout of its own");
        assert_eq!(
            buttons(&shell),
            ["Resume", "Save experiment", "Restart", "Main menu"],
            "the game, in this order"
        );
        assert!(
            panel.rows.contains(&Row::Group("From the next generation on".to_owned())),
            "the heading of what can change: {:?}",
            panel.rows
        );
        let expected = [
            ("Change habitat", "Now: The Wall", UiAction::Open(Screen::HabitatChange)),
            ("Settings", "Nothing changed so far", UiAction::Open(Screen::ExperimentSettings)),
            ("Change founders", "Now: random", UiAction::Open(Screen::Refound)),
        ]
        .map(|(title, text, action)| (title.to_owned(), text.to_owned(), action));
        assert_eq!(links(&shell), expected, "each with how it is now");
        let pictured = panel.rows.iter().find_map(|row| match row {
            Row::Link { picture, sign: Sign::Habitat, .. } => picture.clone(),
            _ => None,
        });
        assert_eq!(pictured, Some(Box::new(HabitatId::TheWall.build())), "the habitat it is in");
    }

    #[test]
    fn a_line_says_what_was_changed_and_who_the_founders_are() {
        use domain_experiment::{Change, Deed};
        let mut shell = paused(Shell::unlocked(Locale::En, &ExperimentConfig::default()));
        shell.history = vec![
            Change { generation: 3, deed: Deed::Preserved(true) },
            Change { generation: 4, deed: Deed::Preserved(false) },
        ];
        shell.founded = Some("Chicane run".to_owned());
        let shown = links(&shell);
        let text = |title: &str| {
            shown.iter().find(|(name, ..)| name == title).map(|(_, text, _)| text.clone())
        };
        assert_eq!(text("Settings").as_deref(), Some("Changes so far: 2"), "counted");
        assert_eq!(text("Change founders").as_deref(), Some("Now: Chicane run"), "by name");
        let sign = shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Link { sign: sign @ (Sign::FoundersSaved | Sign::FoundersRandom), .. } => {
                Some(sign)
            }
            _ => None,
        });
        assert_eq!(sign, Some(Sign::FoundersSaved), "and the picture of chosen founders");
        shell.founded = Some(String::new());
        let unnamed = links(&shell).into_iter().find(|(name, ..)| name == "Change founders");
        assert_eq!(
            unnamed.map(|(_, said, _)| said).as_deref(),
            Some("Founders from a saved experiment"),
            "a save without a name is said by what it is"
        );
    }

    #[test]
    fn the_next_habitat_is_offered_once_this_one_is_mastered() {
        let mut shell = paused(Shell::unlocked(Locale::En, &ExperimentConfig::default()));
        assert!(!links(&shell).iter().any(|(title, ..)| title == "Next habitat"), "not before");
        shell.career.mastered = [HabitatId::TheWall].into();
        let next = shell.next_habitat().expect("one to go to");
        let shown = links(&shell);
        let at = shown.iter().position(|(title, ..)| title == "Next habitat");
        assert_eq!(at, Some(1), "between the habitat and the settings: {shown:?}");
        let name = shell.label(preset_name(next));
        assert!(
            shown.contains(&("Next habitat".to_owned(), name, UiAction::NextHabitat)),
            "by its name: {shown:?}"
        );
    }

    #[test]
    fn early_in_the_game_only_the_game_is_there() {
        let shell = paused(Shell::new(Locale::En, &ExperimentConfig::default()));
        assert!(links(&shell).is_empty(), "nothing can change yet");
        assert!(
            !shell.panel().rows.iter().any(|row| matches!(row, Row::Group(_))),
            "so the heading is gone too"
        );
        assert_eq!(buttons(&shell), ["Resume", "Restart", "Main menu"], "saving opens later");
    }
}
