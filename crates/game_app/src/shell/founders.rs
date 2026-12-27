//! Who founds a new experiment: random genomes, or the Evolies of a saved experiment -
//! what they have learnt comes with them.

use std::path::PathBuf;

use domain_i18n::Msg;
use domain_opening::Feature;

use super::panel::{Card, Picture, Row};
use super::{Effect, Screen, Shell, UiAction};

impl Shell {
    /// The saved experiment whose Evolies found the next one, if the player chose one,
    /// it is still there and founding from a save is open.
    pub(super) fn founders_save(&self) -> Option<(&PathBuf, &str)> {
        let chosen = self.founders.as_ref().filter(|_| self.shows(Feature::FoundersFromSave))?;
        self.saves.iter().find(|(path, _)| path == chosen).map(|(path, save)| (path, &*save.name))
    }

    /// The line of the setup that says who founds the experiment; a click opens the list.
    pub(super) fn founders_rows(&self) -> Vec<Row> {
        if !self.shows(Feature::FoundersFromSave) {
            return Vec::new();
        }
        let who = self
            .founders_save()
            .map_or_else(|| self.label(Msg::FoundersRandom), |(_, name)| name.to_owned());
        let open = UiAction::Open(Screen::FoundersPicker);
        vec![Row::Stepper {
            label: self.label(Msg::FoundersLabel),
            value: who,
            down: None,
            up: open,
            hint: self.label(Msg::FoundersHint),
            edit: Some(open),
            typing: false,
            refused: false,
            was: None,
        }]
    }

    /// Random founders, then every saved experiment; the one in use is marked.
    pub(super) fn founders_picker(&self) -> Vec<Row> {
        let chosen = self.founders_save().map(|(path, _)| path.clone());
        let card = |title: String, lines: Vec<String>, index: Option<usize>, marked: bool| {
            Row::Card(Card {
                picture: Picture::None,
                title,
                lines,
                action: Some(UiAction::Founders(index)),
                chosen: marked,
                standing: None,
                remove: None,
                fresh: false,
                dates: Vec::new(),
            })
        };
        let mut rows = vec![
            Row::Title(self.label(Msg::FoundersPickTitle)),
            Row::Text(self.label(Msg::FoundersHint)),
            card(self.label(Msg::FoundersRandom), Vec::new(), None, chosen.is_none()),
        ];
        if self.saves.is_empty() {
            rows.push(Row::Text(self.label(Msg::FoundersNone)));
        }
        rows.extend(self.saves.iter().enumerate().map(|(index, (path, save))| {
            let generations =
                Msg::SaveGenerations.with(self.locale, &[&save.generations.to_string()]);
            card(save.name.clone(), vec![generations], Some(index), chosen.as_ref() == Some(path))
        }));
        rows.push(self.back());
        rows
    }

    /// Chooses the founders - a saved experiment by its place in the list, or random
    /// ones - and goes back to the setup.
    pub(super) fn choose_founders(&mut self, index: Option<usize>) -> Vec<Effect> {
        self.founders = index.and_then(|index| self.saves.get(index)).map(|(path, _)| path.clone());
        self.screen = Screen::Setup;
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;
    use infra_persistence::SaveSummary;

    use super::*;

    fn save(name: &str) -> (PathBuf, SaveSummary) {
        let summary = SaveSummary {
            format: 6,
            game_version: String::new(),
            name: name.to_owned(),
            generations: 65,
            bytes: 0,
        };
        (PathBuf::from(format!("{name}.revo")), summary)
    }

    fn shell() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Setup;
        shell.saves = vec![save("chicane"), save("plain")];
        shell
    }

    /// What the line of the setup says: its label and who founds.
    fn line(rows: &[Row]) -> Vec<(&str, &str)> {
        rows.iter()
            .filter_map(|row| match row {
                Row::Stepper { label, value, .. } => Some((label.as_str(), value.as_str())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_setup_says_who_founds_and_a_new_player_does_not_see_the_line() {
        let shell = shell();
        assert_eq!(line(&shell.founders_rows()), [("Founders are", "Random")], "random at first");
        let new = Shell::new(Locale::En, &ExperimentConfig::default());
        assert!(new.founders_rows().is_empty(), "the line opens with its step");
    }

    #[test]
    fn a_saved_experiment_is_chosen_from_the_list_and_founds_the_next_one() {
        let mut shell = shell();
        shell.apply(UiAction::Open(Screen::FoundersPicker));
        assert_eq!(shell.screen, Screen::FoundersPicker, "the list opens");
        let cards = |seen: &Shell| -> Vec<(String, bool)> {
            seen.founders_picker()
                .into_iter()
                .filter_map(|row| match row {
                    Row::Card(card) => Some((card.title, card.chosen)),
                    _ => None,
                })
                .collect()
        };
        let named = |name: &str, chosen: bool| (name.to_owned(), chosen);
        assert_eq!(
            cards(&shell),
            [named("Random", true), named("chicane", false), named("plain", false)],
            "random founders first and marked, then every save"
        );
        shell.apply(UiAction::Founders(Some(0)));
        assert_eq!(shell.screen, Screen::Setup, "back in the setup");
        assert_eq!(
            line(&shell.founders_rows()),
            [("Founders are", "chicane")],
            "named in the setup"
        );
        assert!(cards(&shell).contains(&named("chicane", true)), "and marked in the list");

        let effects = shell.apply(UiAction::Start);
        let [Effect::Found(config, from)] = effects.as_slice() else {
            panic!("founded from the save: {effects:?}");
        };
        assert_eq!(from, &PathBuf::from("chicane.revo"), "the chosen save");
        assert_eq!(shell.running.as_ref(), Some(config), "with the settings of the form");
    }

    #[test]
    fn random_founders_can_be_chosen_again_and_a_vanished_save_counts_as_none() {
        let mut shell = shell();
        shell.apply(UiAction::Founders(Some(1)));
        shell.apply(UiAction::Founders(None));
        assert!(matches!(shell.apply(UiAction::Start).as_slice(), [Effect::Start(_)]), "random");
        shell.screen = Screen::Setup;
        shell.apply(UiAction::Founders(Some(1)));
        shell.apply(UiAction::Founders(Some(7)));
        assert_eq!(shell.founders, None, "there is no eighth save");
        shell.apply(UiAction::Founders(Some(1)));
        shell.saves.pop();
        assert_eq!(shell.founders_save(), None, "the save was deleted meanwhile");
        assert!(matches!(shell.apply(UiAction::Start).as_slice(), [Effect::Start(_)]), "random");
    }

    #[test]
    fn without_a_save_the_list_says_so() {
        let mut shell = shell();
        shell.saves.clear();
        let rows = shell.founders_picker();
        assert!(
            rows.contains(&Row::Text("There is no saved experiment yet.".to_owned())),
            "an empty list explains itself: {rows:?}"
        );
    }

    #[test]
    fn every_saved_experiment_is_listed_wherever_one_is_chosen() {
        // Bug: the lists stopped at twelve. A thirteenth save could neither be loaded
        // nor found a habitat.
        let mut shell = shell();
        shell.saves = (1..=15).map(|number| save(&format!("run {number:02}"))).collect();
        for screen in [Screen::Load, Screen::FoundersPicker, Screen::Refound] {
            shell.screen = screen;
            let titles: Vec<String> = shell
                .panel()
                .rows
                .into_iter()
                .filter_map(|row| if let Row::Card(card) = row { Some(card.title) } else { None })
                .collect();
            let saves = titles.iter().filter(|title| title.starts_with("run ")).count();
            assert_eq!(saves, 15, "{screen:?} lists all fifteen: {titles:?}");
        }
    }
}
