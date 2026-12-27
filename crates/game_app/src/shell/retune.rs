//! Reaching into a running experiment: the Evolies of a saved experiment - and the
//! list of everything that was done to it. Its settings are changed in `tuning.rs`.

use domain_experiment::{Change, Deed, Place};
use domain_i18n::Msg;

use super::field::{Field, preset_name};
use super::overview::value;
use super::panel::{Card, Picture, Row, Sign};
use super::{Effect, Screen, Shell, UiAction};

/// Whether `field` can still change once an experiment runs. What it is - its seed, its
/// habitat (that is a move), its founders and what it remembers of descent - cannot.
pub(crate) const fn changeable(field: Field) -> bool {
    !matches!(field, Field::Habitat | Field::Seed | Field::Founders | Field::Loci | Field::Ancestry)
}

impl Shell {
    /// Every saved experiment: its Evolies can take over the running one.
    pub(super) fn refound_rows(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(Msg::FoundersPickTitle)),
            Row::Text(self.label(Msg::NextGenerationHeading)),
        ];
        // Random founders first, as in the setup: the way back from chosen ones.
        rows.push(Row::Card(Card {
            picture: Picture::None,
            title: self.label(Msg::FoundersRandom),
            lines: Vec::new(),
            action: Some(UiAction::RefoundRandom),
            chosen: self.founded.is_none(),
            standing: None,
            remove: None,
            fresh: false,
            dates: Vec::new(),
        }));
        if self.saves.is_empty() {
            rows.push(Row::Text(self.label(Msg::FoundersNone)));
        }
        rows.extend(self.saves.iter().enumerate().map(|(index, (_, save))| {
            let generations =
                Msg::SaveGenerations.with(self.locale, &[&save.generations.to_string()]);
            Row::Card(Card {
                picture: Picture::None,
                title: save.name.clone(),
                lines: vec![generations],
                action: Some(UiAction::RefoundFrom(index)),
                chosen: self.founded.as_deref() == Some(save.name.as_str()),
                standing: None,
                remove: None,
                fresh: false,
                dates: Vec::new(),
            })
        }));
        rows.push(self.back());
        rows
    }

    /// The Evolies of the saved experiment at `index` take over, from the next
    /// generation on.
    pub(super) fn refound_from(&mut self, index: usize) -> Vec<Effect> {
        let (Screen::Refound, Some((path, _))) = (self.screen, self.saves.get(index)) else {
            return Vec::new();
        };
        let effects = vec![Effect::Resettle(path.clone())];
        self.screen = Screen::Lab;
        effects
    }

    /// Random founders after an extinction again: nobody chosen comes back.
    pub(super) fn refound_random(&mut self) -> Vec<Effect> {
        if self.screen != Screen::Refound {
            return Vec::new();
        }
        self.screen = Screen::Lab;
        vec![Effect::Unfound]
    }

    fn place(&self, place: &Place) -> String {
        match place {
            Place::Preset(id) => self.label(preset_name(*id)),
            Place::Custom(name) => name.clone(),
        }
    }

    /// What `change` did, one line per thing.
    fn deed_lines(&self, change: &Change) -> Vec<String> {
        match &change.deed {
            Deed::Moved { from, to } => {
                vec![Msg::HistoryMoved.with(self.locale, &[&self.place(from), &self.place(to)])]
            }
            Deed::Refounded { from } => vec![Msg::HistoryFounders.with(self.locale, &[from])],
            Deed::Unfounded => vec![self.label(Msg::ExtinctRandom)],
            Deed::Preserved(true) => vec![self.label(Msg::HistoryPreserved)],
            Deed::Preserved(false) => vec![self.label(Msg::BackToNature)],
            Deed::Retuned { before, after } => Field::ALL
                .into_iter()
                .filter_map(|field| {
                    let was = value(before, field, self.locale);
                    let now = value(after, field, self.locale);
                    (was != now).then(|| {
                        let name = self.label(field.label());
                        Msg::HistoryChanged.with(self.locale, &[&name, &now, &was])
                    })
                })
                .collect(),
        }
    }

    /// What the player did to the running experiment, in the order it happened: one
    /// line per thing, under its generation.
    pub(super) fn changes(&self) -> Vec<Row> {
        self.history
            .iter()
            .flat_map(|change| {
                let generation =
                    Msg::TopGeneration.with(self.locale, &[&change.generation.to_string()]);
                let sign = match change.deed {
                    Deed::Moved { .. } => Sign::Habitat,
                    Deed::Retuned { .. } => Sign::Settings,
                    Deed::Refounded { .. } => Sign::FoundersSaved,
                    Deed::Unfounded => Sign::FoundersRandom,
                    Deed::Preserved(true) => Sign::Preserved,
                    Deed::Preserved(false) => Sign::Nature,
                };
                self.deed_lines(change).into_iter().map(move |text| Row::Change {
                    generation: generation.clone(),
                    sign,
                    text,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;
    use infra_persistence::SaveSummary;

    use super::*;

    fn running() -> Shell {
        let config = ExperimentConfig { seed: 36, ..ExperimentConfig::default() };
        let mut shell = Shell::unlocked(Locale::En, &config);
        shell.running = Some(config);
        shell.screen = Screen::Pause;
        shell
    }

    #[test]
    fn the_evolies_of_a_saved_experiment_can_take_over() {
        let mut shell = running();
        shell.screen = Screen::Refound;
        assert!(
            shell.panel().rows.contains(&Row::Text("There is no saved experiment yet.".to_owned())),
            "nothing to choose from"
        );
        let summary = SaveSummary {
            format: 8,
            game_version: String::new(),
            name: "Chicane".to_owned(),
            generations: 65,
            bytes: 0,
        };
        shell.saves = vec![(PathBuf::from("/saves/chicane.revo"), summary)];
        let titles: Vec<String> = shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| if let Row::Card(card) = row { Some(card.title) } else { None })
            .collect();
        assert_eq!(titles, ["Random", "Chicane"], "random founders, then the saved experiments");
        let marked = |shown: &Shell| -> Vec<bool> {
            let rows = shown.panel().rows.into_iter();
            rows.filter_map(|row| if let Row::Card(card) = row { Some(card.chosen) } else { None })
                .collect()
        };
        assert_eq!(marked(&shell), [true, false], "an experiment with random founders");
        shell.founded = Some("Chicane".to_owned());
        assert_eq!(marked(&shell), [false, true], "one founded by the Evolies of that save");
        // Bug: there was no way back to random founders once others were chosen.
        assert_eq!(shell.apply(UiAction::RefoundRandom), vec![Effect::Unfound], "the way back");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment");
        assert!(shell.apply(UiAction::RefoundRandom).is_empty(), "only from that page");
        shell.screen = Screen::Refound;
        assert!(shell.apply(UiAction::RefoundFrom(3)).is_empty(), "there is no such save");
        let effects = shell.apply(UiAction::RefoundFrom(0));
        assert_eq!(effects, vec![Effect::Resettle(PathBuf::from("/saves/chicane.revo"))], "it");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment");
    }

    #[test]
    fn what_was_done_to_the_experiment_is_listed_under_its_generation() {
        let mut shell = running();
        assert!(shell.changes().is_empty(), "nothing was done: nothing listed");
        let before = ExperimentConfig::default();
        let after = ExperimentConfig { lifespan_seconds: 30, founders: 100, ..before.clone() };
        let deeds = [
            (
                12,
                Deed::Moved {
                    from: Place::Preset(HabitatId::Chicane),
                    to: Place::Custom("My Bog".to_owned()),
                },
            ),
            (40, Deed::Retuned { before: Box::new(before), after: Box::new(after) }),
            (41, Deed::Refounded { from: "Learnt".to_owned() }),
            (50, Deed::Preserved(true)),
            (50, Deed::Preserved(false)),
            (60, Deed::Unfounded),
        ];
        shell.history =
            deeds.into_iter().map(|(generation, deed)| Change { generation, deed }).collect();
        let lifespan = shell.label(Field::Lifespan.label());
        let expected = [
            ("Generation 12", Sign::Habitat, "Moved from Chicane to My Bog".to_owned()),
            ("Generation 40", Sign::Settings, format!("{lifespan}: 30 (was 20)")),
            ("Generation 41", Sign::FoundersSaved, "Founders from Learnt".to_owned()),
            ("Generation 50", Sign::Preserved, "Generation preserved".to_owned()),
            ("Generation 50", Sign::Nature, "Back to nature".to_owned()),
            ("Generation 60", Sign::FoundersRandom, "Random founders".to_owned()),
        ]
        .map(|(generation, sign, text)| Row::Change {
            generation: generation.to_owned(),
            sign,
            text,
        })
        .to_vec();
        assert_eq!(shell.changes(), expected, "every deed with its generation and its picture");
    }
}
