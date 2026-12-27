//! Reaching into a running experiment: other settings, the Evolies of a saved
//! experiment - and the list of everything that was done to it.

use domain_experiment::{Change, Deed, ExperimentConfig, Place};
use domain_i18n::Msg;

use super::field::{Field, preset_name};
use super::overview::value;
use super::panel::{Card, Picture, Row};
use super::rows::GROUPS;
use super::steps::feature_of;
use super::{Effect, Screen, Shell, UiAction};

/// Whether `field` can still change once an experiment runs. What it is - its seed, its
/// habitat (that is a move), its founders and what it remembers of descent - cannot.
pub(crate) const fn changeable(field: Field) -> bool {
    !matches!(field, Field::Habitat | Field::Seed | Field::Founders | Field::Loci | Field::Ancestry)
}

impl Shell {
    /// Whether the setup form is on screen: for a new experiment or for the running one.
    pub(super) const fn forms(&self) -> bool {
        matches!(self.screen, Screen::Setup | Screen::Retune)
    }

    /// The settings of the running experiment that can still change, as the setup
    /// has them. A changed one says what it was.
    pub(super) fn retune_rows(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(Msg::ChangeSettings)),
            Row::Text(self.label(Msg::NextGenerationHeading)),
        ];
        let staged = self.form.config(&self.customs);
        for (heading, fields) in GROUPS {
            let open: Vec<Field> = fields
                .iter()
                .copied()
                .filter(|field| changeable(*field) && self.shows(feature_of(*field)))
                .collect();
            if open.is_empty() {
                continue;
            }
            rows.push(Row::Group(self.label(heading)));
            for field in open {
                let on = field.switch().is_none_or(|switch| {
                    let on = self.form.is_on(switch);
                    rows.push(Row::Check {
                        label: self.label(switch.label()),
                        on,
                        action: UiAction::Toggle(switch),
                        hint: self.label(field.hint()),
                    });
                    on
                });
                if on {
                    rows.push(self.stepper(field));
                }
                // Compared as settings: the form keeps values that count for nothing.
                let now = value(&staged, field, self.locale);
                let was = self.running.as_ref().map(|running| value(running, field, self.locale));
                if let Some(was) = was.filter(|was| on && *was != now) {
                    rows.push(Row::Text(Msg::WasValue.with(self.locale, &[&was])));
                }
            }
        }
        // What an experiment is cannot change: shown all the same, so that every setting
        // is on this page.
        if let Some(running) = &self.running {
            let fixed = Field::ALL
                .into_iter()
                .filter(|field| !changeable(*field) && self.shows(feature_of(*field)))
                .map(|field| (self.label(field.label()), value(running, field, self.locale)))
                .collect();
            rows.push(Row::Group(self.label(Msg::FixedSettings)));
            rows.push(Row::Facts(fixed));
        }
        rows.push(self.button(Msg::ApplyChanges, UiAction::Retune));
        rows.push(self.back());
        rows
    }

    /// Applies what the form says to the running experiment and goes back to it.
    pub(super) fn retune(&mut self) -> Vec<Effect> {
        let (Screen::Retune, Some(running)) = (self.screen, self.running.clone()) else {
            return Vec::new();
        };
        self.editing = None;
        self.screen = Screen::Lab;
        let wanted = ExperimentConfig {
            seed: running.seed,
            habitat: running.habitat.clone(),
            founders: running.founders,
            loci: running.loci,
            ancestry: running.ancestry,
            ..self.form.config(&self.customs)
        };
        if wanted == running {
            return Vec::new();
        }
        self.running = Some(wanted.clone());
        vec![Effect::Retune(wanted)]
    }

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

    /// What the player did to the running experiment, under its generation.
    pub(super) fn history_rows(&self) -> Vec<Row> {
        if self.history.is_empty() {
            return Vec::new();
        }
        let facts = self
            .history
            .iter()
            .flat_map(|change| {
                let generation =
                    Msg::TopGeneration.with(self.locale, &[&change.generation.to_string()]);
                self.deed_lines(change).into_iter().map(move |line| (generation.clone(), line))
            })
            .collect();
        vec![Row::Group(self.label(Msg::HistoryTitle)), Row::Facts(facts)]
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use domain_habitat::HabitatId;
    use domain_i18n::Locale;
    use infra_persistence::SaveSummary;

    use super::super::Step;
    use super::*;

    fn running() -> Shell {
        let config = ExperimentConfig { seed: 36, ..ExperimentConfig::default() };
        let mut shell = Shell::unlocked(Locale::En, &config);
        shell.running = Some(config);
        shell.screen = Screen::Pause;
        shell
    }

    fn buttons(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .filter_map(
                |row| if let Row::Button(label, _) = row { Some(label.clone()) } else { None },
            )
            .collect()
    }

    #[test]
    fn the_pause_menu_and_the_settings_page_lead_to_every_change() {
        let mut shell = running();
        let wanted = ["Change habitat", "Change settings", "Founders from a saved experiment"];
        let paused = buttons(&shell.panel().rows);
        assert!(wanted.iter().all(|label| paused.contains(&(*label).to_owned())), "{paused:?}");
        shell.screen = Screen::ExperimentSettings;
        let page = buttons(&shell.panel().rows);
        assert!(wanted.iter().all(|label| page.contains(&(*label).to_owned())), "{page:?}");

        let config = ExperimentConfig::default();
        let mut new = Shell::new(Locale::En, &config);
        new.running = Some(config);
        new.screen = Screen::ExperimentSettings;
        let closed = buttons(&new.experiment_settings());
        assert!(wanted.iter().all(|label| !closed.contains(&(*label).to_owned())), "{closed:?}");
        new.screen = Screen::Pause;
        new.apply(UiAction::Open(Screen::Retune));
        assert_eq!(new.screen, Screen::Pause, "and no other way there for a new player");
    }

    #[test]
    fn settings_are_changed_on_the_setup_form_and_applied_to_the_experiment() {
        let mut shell = running();
        shell.form.adjust(Field::Lifespan, Step::Up, 0);
        shell.apply(UiAction::Open(Screen::Retune));
        assert_eq!(shell.screen, Screen::Retune, "the page opens");
        let rows = shell.panel().rows;
        assert!(rows.contains(&Row::Text("From the next generation on".to_owned())), "when");
        let lines: Vec<&str> = rows
            .iter()
            .filter_map(
                |row| if let Row::Stepper { label, .. } = row { Some(&**label) } else { None },
            )
            .collect();
        let name = |field: Field| shell.label(field.label());
        for fixed in [Field::Seed, Field::Founders, Field::Loci, Field::Ancestry, Field::Habitat] {
            assert!(!lines.contains(&&*name(fixed)), "{fixed:?} cannot change any more");
        }
        assert!(lines.contains(&&*name(Field::Lifespan)), "the lifespan can: {lines:?}");
        let fixed =
            rows.iter().position(|row| *row == Row::Group("Fixed for this experiment".to_owned()));
        let Some(Row::Facts(facts)) = fixed.and_then(|at| rows.get(at + 1)) else {
            panic!("what cannot change is listed: {rows:?}")
        };
        let shown: Vec<&str> = facts.iter().map(|(label, _)| &**label).collect();
        for field in [Field::Habitat, Field::Seed, Field::Founders, Field::Loci, Field::Ancestry] {
            assert!(shown.contains(&&*name(field)), "{field:?} is shown: {shown:?}");
        }
        assert!(facts.contains(&(name(Field::Seed), "0000000010".to_owned())), "{facts:?}");
        let boxes: Vec<&str> = rows
            .iter()
            .filter_map(
                |row| if let Row::Check { label, .. } = row { Some(&**label) } else { None },
            )
            .collect();
        assert_eq!(boxes.len(), 2, "both switches of the setup are here: {boxes:?}");
        assert!(lines.contains(&&*name(Field::MutationRate)), "and the mutation rate");
        assert!(
            !rows.iter().any(|row| matches!(row, Row::Text(text) if text.starts_with("was "))),
            "the form starts from the experiment, not from what the setup was left at: {rows:?}"
        );
        assert!(shell.apply(UiAction::Retune).is_empty(), "nothing changed: nothing to apply");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment all the same");

        shell.screen = Screen::Pause;
        shell.apply(UiAction::Open(Screen::Retune));
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        shell.apply(UiAction::Adjust(Field::Seed, Step::Up));
        assert!(
            shell.panel().rows.contains(&Row::Text("was 20".to_owned())),
            "a changed line says what it was"
        );
        let effects = shell.apply(UiAction::Retune);
        let [Effect::Retune(wanted)] = effects.as_slice() else {
            panic!("one change of settings: {effects:?}")
        };
        assert!(wanted.lifespan_seconds > 20, "a longer life: {}", wanted.lifespan_seconds);
        assert_eq!(wanted.seed, 36, "the seed is the experiment's");
        assert_eq!(shell.running.as_ref(), Some(wanted), "the settings page shows the new ones");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment");
        assert!(shell.apply(UiAction::Retune).is_empty(), "only from its page");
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
    fn the_settings_page_lists_what_was_done_to_the_experiment() {
        let mut shell = running();
        shell.screen = Screen::ExperimentSettings;
        assert!(shell.history_rows().is_empty(), "nothing was done: no heading either");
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
            ("Generation 12", "Moved from Chicane to My Bog".to_owned()),
            ("Generation 40", format!("{lifespan}: 30 (was 20)")),
            ("Generation 41", "Founders from Learnt".to_owned()),
            ("Generation 50", "Generation preserved".to_owned()),
            ("Generation 50", "Back to nature".to_owned()),
            ("Generation 60", "Random founders".to_owned()),
        ]
        .map(|(generation, line)| (generation.to_owned(), line))
        .to_vec();
        let rows = shell.panel().rows;
        let heading =
            rows.iter().position(|row| *row == Row::Group("Changes to this experiment".to_owned()));
        let listed = heading.and_then(|at| rows.get(at + 1));
        assert_eq!(listed, Some(&Row::Facts(expected)), "every deed under its generation");
    }
}
