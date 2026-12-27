//! The settings of the running experiment on one page: what can change has its
//! buttons, what cannot is in a box of its own, and what was done so far is a list.
//! A change counts once it is applied; leaving with changes that are not asks first.

use domain_experiment::ExperimentConfig;
use domain_i18n::Msg;
use domain_opening::Feature;

use super::overview::value;
use super::panel::Row;
use super::retune::changeable;
use super::rows::GROUPS;
use super::steps::feature_of;
use super::{Copied, Field, Screen, Shell, UiAction};

/// The group of settings the second column of the page begins with.
const SECOND_COLUMN: usize = 4;

impl Shell {
    /// Whether this player can change the settings of the running experiment.
    pub(super) fn tunes(&self) -> bool {
        self.running.is_some() && self.shows(Feature::ChangeHabitat)
    }

    /// Whether the setup form is on screen: for a new experiment or for the running one.
    pub(super) fn forms(&self) -> bool {
        match self.screen {
            Screen::Setup => true,
            Screen::ExperimentSettings => self.tunes() && !self.tuning.history,
            _ => false,
        }
    }

    /// What the form asks of the running experiment: what an experiment is stays.
    pub(super) fn wanted(&self, running: &ExperimentConfig) -> ExperimentConfig {
        ExperimentConfig {
            seed: running.seed,
            habitat: running.habitat.clone(),
            founders: running.founders,
            loci: running.loci,
            ancestry: running.ancestry,
            ..self.form.config(&self.customs)
        }
    }

    /// Whether `field` is a line of the page this player can change.
    fn tuned(&self, field: Field) -> bool {
        changeable(field) && self.shows(feature_of(field))
    }

    /// How many settings the form has that the experiment does not have yet. Compared
    /// as they are written: a value changed back by hand is not changed.
    pub(super) fn unapplied(&self) -> usize {
        let Some(running) = self.running.as_ref().filter(|_| self.tunes()) else { return 0 };
        let wanted = self.wanted(running);
        Field::ALL
            .into_iter()
            .filter(|field| self.tuned(*field))
            .filter(|field| {
                value(&wanted, *field, self.locale) != value(running, *field, self.locale)
            })
            .count()
    }

    /// What an experiment is and cannot stop being; the seed can be copied.
    fn fixed(&self, running: &ExperimentConfig) -> Row {
        let facts = [Field::Seed, Field::Founders, Field::Loci, Field::Ancestry]
            .into_iter()
            .map(|field| {
                let copy = (field == Field::Seed)
                    .then(|| (self.label(Msg::CopySeed), UiAction::Copy(Copied::Seed)));
                (self.label(field.label()), value(running, field, self.locale), copy)
            })
            .collect();
        Row::Fixed(self.label(Msg::FixedSettings), facts)
    }

    /// One setting with its buttons; a changed one says what it was.
    fn tuned_rows(
        &self,
        field: Field,
        running: &ExperimentConfig,
        wanted: &ExperimentConfig,
    ) -> Vec<Row> {
        let before = value(running, field, self.locale);
        let was = (value(wanted, field, self.locale) != before)
            .then(|| Msg::WasValue.with(self.locale, &[&before]));
        let mut stepper = self.stepper(field);
        let Some(switch) = field.switch() else {
            if let Row::Stepper { was: slot, .. } = &mut stepper {
                *slot = was;
            }
            return vec![stepper];
        };
        // A switch takes the place of the name; its value is there while it is on.
        let on = self.form.is_on(switch);
        if let Row::Stepper { was: slot, .. } = &mut stepper {
            slot.clone_from(&was);
        }
        let check = Row::Check {
            label: self.label(switch.label()),
            on,
            action: UiAction::Toggle(switch),
            hint: self.label(field.hint()),
            was: was.filter(|_| !on),
        };
        if on { vec![check, stepper] } else { vec![check] }
    }

    /// Every setting that can change, under its heading, in two columns. A player who
    /// cannot change them yet reads them.
    fn value_rows(&self, running: &ExperimentConfig) -> Vec<Row> {
        let wanted = self.wanted(running);
        let mut rows = Vec::new();
        for (index, (heading, fields)) in GROUPS.iter().enumerate() {
            if index == SECOND_COLUMN {
                rows.push(Row::Turn);
            }
            let open: Vec<Field> =
                fields.iter().copied().filter(|field| self.tuned(*field)).collect();
            if open.is_empty() {
                continue;
            }
            rows.push(Row::Group(self.label(*heading)));
            if self.tunes() {
                rows.extend(
                    open.into_iter().flat_map(|field| self.tuned_rows(field, running, &wanted)),
                );
            } else {
                let read =
                    |field: Field| (self.label(field.label()), value(running, field, self.locale));
                rows.push(Row::Facts(open.into_iter().map(read).collect()));
            }
        }
        rows
    }

    /// The foot of the page: what a change would do or what just happened, and the
    /// buttons for what was changed. Nothing for a player who can only read.
    fn foot(&self) -> Vec<Row> {
        let said = self.notice.as_ref().map(|notice| notice.text(self.locale));
        if !self.tunes() {
            return said.map(Row::Status).into_iter().collect();
        }
        // A value that was not taken is said as a warning, in place of everything else.
        if let Some(notice) = self.notice.as_ref().filter(|notice| notice.warns()) {
            let apply = Row::Idle(self.label(Msg::ApplyChanges), UiAction::Retune);
            return vec![Row::Warning(notice.text(self.locale)), apply];
        }
        let changed = self.unapplied();
        let from = self.progress.generation().to_string();
        let status = said.unwrap_or_else(|| {
            if changed == 0 {
                Msg::SettingsFrom.with(self.locale, &[&from])
            } else {
                Msg::SettingsStaged.with(self.locale, &[&changed.to_string(), &from])
            }
        });
        let apply = self.label(Msg::ApplyChanges);
        if changed == 0 {
            return vec![Row::Status(status), Row::Idle(apply, UiAction::Retune)];
        }
        vec![
            Row::Status(status),
            self.button(Msg::SettingsDiscard, UiAction::Unstage),
            Row::Button(apply, UiAction::Retune),
        ]
    }

    /// The page: its title, the two things it shows, the code to copy; the habitat and
    /// what else is changed elsewhere; what is fixed; then the settings or the history.
    pub(super) fn tuning_rows(&self) -> Vec<Row> {
        let Some(running) = &self.running else {
            return vec![Row::Title(self.label(Msg::ExperimentSettings)), self.back()];
        };
        let done = self.changes();
        let tabs = vec![
            (self.label(Msg::SettingsShort), UiAction::History(false)),
            (
                Msg::HistoryShort.with(self.locale, &[&done.len().to_string()]),
                UiAction::History(true),
            ),
        ];
        let mut rows = vec![
            self.back(),
            Row::Title(self.label(Msg::ExperimentSettings)),
            Row::Choice {
                label: String::new(),
                options: tabs,
                chosen: Some(usize::from(self.tuning.history)),
            },
            self.button(Msg::CopySettings, UiAction::Copy(Copied::Settings)),
            Row::View(Box::new(running.habitat.build())),
        ];
        rows.extend(self.habitat_link());
        rows.extend(self.founders_link());
        rows.push(self.fixed(running));
        if !self.tuning.history {
            rows.extend(self.value_rows(running));
        } else if done.is_empty() {
            rows.push(Row::Text(self.label(Msg::HistoryNone)));
        } else {
            rows.extend(done);
        }
        rows.extend(self.foot());
        rows
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::{Change, Deed};
    use domain_i18n::Locale;

    use super::super::{Layout, Notice, Sign, Step};
    use super::*;
    use crate::shell::Effect;
    use crate::shell::action::Onward;

    fn paused(mut shell: Shell) -> Shell {
        shell.running = Some(ExperimentConfig { seed: 36, ..ExperimentConfig::default() });
        shell.screen = Screen::Pause;
        shell
    }

    /// The page, opened from the pause menu by a player who can change everything.
    fn page() -> Shell {
        let mut shell = paused(Shell::unlocked(Locale::En, &ExperimentConfig::default()));
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        shell
    }

    /// Whether `field` has its line with buttons, and what that says it was.
    fn was(shell: &Shell, field: Field) -> (bool, Option<String>) {
        let name = shell.label(field.label());
        let found = shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Stepper { label, was, .. } if label == name => Some(was),
            _ => None,
        });
        (found.is_some(), found.flatten())
    }

    fn status(shell: &Shell) -> Option<String> {
        shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Status(said) => Some(said),
            _ => None,
        })
    }

    fn offers(shell: &Shell, wanted: UiAction) -> bool {
        shell
            .panel()
            .rows
            .iter()
            .any(|row| matches!(row, Row::Button(_, action) if *action == wanted))
    }

    #[test]
    fn the_page_shows_every_setting_once() {
        let shell = page();
        assert_eq!(shell.screen, Screen::ExperimentSettings, "the page opens");
        let panel = shell.panel();
        assert_eq!(panel.layout, Layout::Tuning, "a layout of its own");
        let rows = panel.rows;
        assert!(rows.contains(&Row::Title("Settings of this experiment".to_owned())), "its title");
        let tabs = rows.iter().find_map(|row| match row {
            Row::Choice { options, chosen, .. } => Some((options.clone(), *chosen)),
            _ => None,
        });
        let expected = vec![
            ("Settings".to_owned(), UiAction::History(false)),
            ("History (0)".to_owned(), UiAction::History(true)),
        ];
        assert_eq!(tabs, Some((expected, Some(0))), "the two things it shows; the settings first");
        assert!(rows.iter().any(|row| matches!(row, Row::View(_))), "the habitat as a picture");
        let links: Vec<&str> = rows
            .iter()
            .filter_map(|row| if let Row::Link { title, .. } = row { Some(&**title) } else { None })
            .collect();
        assert_eq!(links, ["Change habitat", "Change founders"], "what is changed elsewhere");
        let name = |field: Field| shell.label(field.label());
        let Some(Row::Fixed(heading, facts)) =
            rows.iter().find(|row| matches!(row, Row::Fixed(..)))
        else {
            panic!("what cannot change has its box: {rows:?}")
        };
        assert_eq!(heading, "Fixed for this experiment", "under its heading");
        let fixed = [Field::Seed, Field::Founders, Field::Loci, Field::Ancestry];
        let shown: Vec<&str> = facts.iter().map(|(label, ..)| &**label).collect();
        assert_eq!(shown, fixed.map(name), "the four things an experiment is");
        let seed = facts.first().map(|(_, value, copy)| (value.as_str(), copy.clone()));
        let copy = ("Copy seed".to_owned(), UiAction::Copy(Copied::Seed));
        assert_eq!(seed, Some(("0000000010", Some(copy))), "the seed can be copied");
        assert!(
            facts.iter().skip(1).all(|(.., button)| button.is_none()),
            "nothing else has a button"
        );
        let steppers: Vec<&str> = rows
            .iter()
            .filter_map(
                |row| if let Row::Stepper { label, .. } = row { Some(&**label) } else { None },
            )
            .collect();
        for field in fixed.into_iter().chain([Field::Habitat]) {
            assert!(!steppers.contains(&&*name(field)), "{field:?} cannot change any more");
        }
        for field in [Field::Lifespan, Field::MutationRate, Field::Capacity, Field::ImpactVitality]
        {
            let times = steppers.iter().filter(|line| **line == name(field)).count();
            assert_eq!(times, 1, "{field:?} stands there once: {steppers:?}");
        }
        let groups = rows.iter().filter(|row| matches!(row, Row::Group(_))).count();
        assert_eq!(groups, GROUPS.len(), "every group has something that can change");
        let turn = rows.iter().position(|row| *row == Row::Turn);
        let genome = rows.iter().position(|row| *row == Row::Group(shell.label(Msg::GroupGenome)));
        assert!(turn.is_some() && turn < genome, "the genome begins the second column");
        assert!(
            rows.iter().all(|row| !matches!(row, Row::Stepper { was: Some(_), .. })),
            "the form starts from the experiment: nothing is changed"
        );
        assert_eq!(
            status(&shell).as_deref(),
            Some("What you change here counts from generation 2 on."),
            "the bar says from when a change would count"
        );
        assert!(
            rows.contains(&Row::Idle("Apply changes".to_owned(), UiAction::Retune)),
            "nothing to apply yet"
        );
        assert!(!offers(&shell, UiAction::Unstage), "and nothing to discard");
    }

    #[test]
    fn a_changed_value_says_what_it_was_and_is_applied_or_discarded() {
        let mut shell = page();
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        assert_eq!(was(&shell, Field::Lifespan), (true, Some("was 20".to_owned())), "what it was");
        assert_eq!(was(&shell, Field::Capacity), (true, None), "and only the one that changed");
        shell.progress.see(11, 12);
        assert_eq!(
            status(&shell).as_deref(),
            Some("Changed: 1. Counts from generation 12 on."),
            "how many, and from when"
        );
        assert!(offers(&shell, UiAction::Unstage), "it can be discarded");
        assert!(offers(&shell, UiAction::Retune), "or applied");
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Down));
        assert_eq!(was(&shell, Field::Lifespan), (true, None), "changed back is not changed");
        assert_eq!(shell.unapplied(), 0, "and not counted");
        assert!(shell.apply(UiAction::Retune).is_empty(), "nothing changed: nothing to apply");
        assert_eq!(shell.screen, Screen::ExperimentSettings, "the page stays");

        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        shell.apply(UiAction::Adjust(Field::Capacity, Step::Up));
        assert_eq!(shell.unapplied(), 2, "two changed");
        assert!(
            shell.apply(UiAction::Unstage).is_empty(),
            "discarding does nothing to the experiment"
        );
        assert_eq!(
            (shell.unapplied(), shell.screen),
            (0, Screen::ExperimentSettings),
            "all as it was"
        );

        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        let effects = shell.apply(UiAction::Retune);
        let [Effect::Retune(wanted)] = effects.as_slice() else {
            panic!("one change of settings: {effects:?}")
        };
        assert!(wanted.lifespan_seconds > 20, "a longer life: {}", wanted.lifespan_seconds);
        assert_eq!(wanted.seed, 36, "the seed is the experiment's");
        assert_eq!(shell.running.as_ref(), Some(wanted), "the page shows the new ones from now on");
        assert_eq!(shell.screen, Screen::Pause, "back to where the page was opened from");
        assert!(shell.apply(UiAction::Retune).is_empty(), "only from its page");
        assert!(shell.apply(UiAction::Unstage).is_empty(), "discarding too");
    }

    #[test]
    fn the_page_goes_back_to_where_it_was_opened_from() {
        let mut shell = paused(Shell::unlocked(Locale::En, &ExperimentConfig::default()));
        shell.screen = Screen::Lab;
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        shell.apply(UiAction::Adjust(Field::Brood, Step::Up));
        assert_eq!(shell.apply(UiAction::Retune).len(), 1, "applied");
        assert_eq!(shell.screen, Screen::Lab, "opened below the habitat: back to the experiment");
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Lab, "and so does the step back");
        let mut other = page();
        other.apply(UiAction::Cancel);
        assert_eq!(other.screen, Screen::Pause, "opened in the pause menu: back there");
    }

    #[test]
    fn a_switch_stands_in_place_of_the_name_and_has_its_value_while_it_is_on() {
        let mut shell = page();
        let pairs = |shown: &Shell| -> Vec<(bool, bool)> {
            let rows = shown.panel().rows;
            rows.iter()
                .enumerate()
                .filter_map(|(at, row)| match row {
                    Row::Check { on, .. } => {
                        let valued = matches!(rows.get(at + 1), Some(Row::Stepper { .. }));
                        Some((*on, valued))
                    }
                    _ => None,
                })
                .collect()
        };
        let before = pairs(&shell);
        assert_eq!(before.len(), 2, "both switches of the setup are here: {before:?}");
        assert!(
            before.iter().all(|(on, valued)| on == valued),
            "a value only while on: {before:?}"
        );
        for field in [Field::DeletionChance, Field::RefugeSlow] {
            let switch = field.switch().expect("a field with a switch");
            shell.apply(UiAction::Toggle(switch));
        }
        let after = pairs(&shell);
        assert!(after.iter().all(|(on, valued)| on == valued), "switched over: {after:?}");
        assert!(
            before.iter().zip(&after).all(|(old, new)| old.0 != new.0),
            "each one is the other way round now"
        );
        let label = shell.label(Field::DeletionChance.label());
        let named = shell
            .panel()
            .rows
            .iter()
            .filter(|row| matches!(row, Row::Stepper { label: name, .. } if *name == label))
            .count();
        assert!(named <= 1, "its value stands there once at most");
    }

    #[test]
    fn leaving_with_changes_that_are_not_applied_asks_first() {
        let mut untouched = page();
        untouched.apply(UiAction::Cancel);
        assert_eq!(untouched.screen, Screen::Pause, "nothing changed: nothing asked");
        untouched.apply(UiAction::Open(Screen::ExperimentSettings));
        untouched.apply(UiAction::Open(Screen::HabitatChange));
        assert_eq!(untouched.screen, Screen::HabitatChange, "nor on the way to the habitats");

        let mut shell = page();
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        assert!(shell.apply(UiAction::Cancel).is_empty(), "the step back waits");
        assert_eq!(shell.screen, Screen::Staged(Onward::Back), "for an answer");
        let expected = [
            Row::Title("Apply your changes first?".to_owned()),
            Row::Text(
                "You changed settings of this experiment, but have not applied them.".to_owned(),
            ),
            Row::Button("Keep editing".to_owned(), UiAction::Cancel),
            Row::Button("Leave without applying".to_owned(), UiAction::Unstage),
            Row::Button("Apply and leave".to_owned(), UiAction::Retune),
        ];
        let panel = shell.panel();
        assert_eq!((panel.layout, panel.rows), (Layout::Dialog, expected.to_vec()), "the question");
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::ExperimentSettings, "keep editing: the page again");
        assert_eq!(shell.unapplied(), 1, "with the change still there");
        shell.apply(UiAction::Cancel);
        let before = shell.running.clone();
        assert!(shell.apply(UiAction::Unstage).is_empty(), "leaving without applying");
        assert_eq!(shell.screen, Screen::Pause, "goes where the step back leads");
        assert_eq!((shell.running.clone(), shell.unapplied()), (before, 0), "and changes nothing");

        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        assert!(shell.apply(UiAction::Open(Screen::HabitatChange)).is_empty(), "the habitats wait");
        assert_eq!(shell.screen, Screen::Staged(Onward::Habitat), "for an answer too");
        let effects = shell.apply(UiAction::Retune);
        assert!(
            matches!(effects.as_slice(), [Effect::Retune(_), Effect::RefreshLibrary]),
            "apply and leave: applied, then on to the habitats: {effects:?}"
        );
        assert_eq!(shell.screen, Screen::HabitatChange, "where the player was going");

        shell.screen = Screen::Pause;
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        shell.apply(UiAction::Adjust(Field::Brood, Step::Up));
        shell.apply(UiAction::Open(Screen::Refound));
        assert_eq!(shell.screen, Screen::Staged(Onward::Founders), "the founders wait as well");
        let onward = shell.apply(UiAction::Unstage);
        assert_eq!(onward, vec![Effect::RefreshLibrary], "not applied, and on to the founders");
        assert_eq!(shell.screen, Screen::Refound, "where the player was going");
    }

    #[test]
    fn the_history_is_the_other_side_of_the_page() {
        let mut shell = page();
        shell.apply(UiAction::History(true));
        let rows = shell.panel().rows;
        let empty = "Nothing has been changed yet. The experiment runs as it was started.";
        assert!(rows.contains(&Row::Text(empty.to_owned())), "empty, it says so: {rows:?}");
        assert!(!rows.iter().any(|row| matches!(row, Row::Stepper { .. })), "no values here");
        assert!(rows.iter().any(|row| matches!(row, Row::Fixed(..))), "what is fixed stays");
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        assert_eq!(shell.unapplied(), 0, "and nothing is changed from here");
        shell.history = vec![
            Change { generation: 3, deed: Deed::Preserved(true) },
            Change { generation: 9, deed: Deed::Unfounded },
        ];
        let filled = shell.panel().rows;
        let listed: Vec<(&str, Sign)> = filled
            .iter()
            .filter_map(|row| match row {
                Row::Change { generation, sign, .. } => Some((&**generation, *sign)),
                _ => None,
            })
            .collect();
        let expected = [("Generation 3", Sign::Preserved), ("Generation 9", Sign::FoundersRandom)];
        assert_eq!(listed, expected, "in the order it happened");
        let tabs = filled.iter().find_map(|row| match row {
            Row::Choice { options, chosen, .. } => {
                Some((options.get(1).map(|(label, _)| label.clone()), *chosen))
            }
            _ => None,
        });
        assert_eq!(tabs, Some((Some("History (2)".to_owned()), Some(1))), "counted and chosen");
        shell.apply(UiAction::History(false));
        assert!(
            shell.panel().rows.iter().any(|row| matches!(row, Row::Stepper { .. })),
            "the settings again"
        );
        shell.apply(UiAction::History(true));
        shell.apply(UiAction::Cancel);
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        assert!(
            shell.panel().rows.iter().any(|row| matches!(row, Row::Stepper { .. })),
            "opened anew, the page shows the settings"
        );
        shell.screen = Screen::Pause;
        shell.apply(UiAction::History(true));
        assert!(!shell.tuning.history, "only on its page");
    }

    #[test]
    fn a_player_who_cannot_change_them_yet_reads_the_settings() {
        let mut shell = paused(Shell::new(Locale::En, &ExperimentConfig::default()));
        shell.screen = Screen::Lab;
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        assert_eq!(shell.screen, Screen::ExperimentSettings, "the page is there to read");
        let rows = shell.panel().rows;
        let changes = |row: &Row| {
            matches!(
                row,
                Row::Stepper { .. }
                    | Row::Check { .. }
                    | Row::Idle(..)
                    | Row::Status(_)
                    | Row::Link { .. }
                    | Row::Button(_, UiAction::Retune | UiAction::Unstage)
            )
        };
        assert!(!rows.iter().any(changes), "nothing to change, and no bar at the foot: {rows:?}");
        assert!(rows.iter().any(|row| matches!(row, Row::Fixed(..))), "what the experiment is");
        for (at, row) in rows.iter().enumerate() {
            if matches!(row, Row::Group(_)) {
                assert!(
                    matches!(rows.get(at + 1), Some(Row::Facts(_))),
                    "a group is read: {rows:?}"
                );
            }
        }
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        assert_eq!(shell.unapplied(), 0, "the buttons that are not there do nothing either");
        assert!(shell.apply(UiAction::Retune).is_empty(), "and nothing is applied");
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Lab, "back without a question");

        let mut everything = page();
        everything.asked.everything = false;
        assert!(!everything.tunes(), "what is open decides, whoever opened the page");
    }

    #[test]
    fn a_value_that_is_not_taken_is_marked_and_said_as_a_warning() {
        let step = Field::MutationStep;
        let mut shell = page();
        let warned = |shown: &Shell| {
            shown.panel().rows.into_iter().find_map(|row| match row {
                Row::Warning(said) => Some(said),
                _ => None,
            })
        };
        let marked = |shown: &Shell| {
            shown.panel().rows.iter().any(|row| matches!(row, Row::Stepper { refused: true, .. }))
        };
        assert_eq!((warned(&shell), marked(&shell)), (None, false), "nothing is wrong at first");
        shell.apply(UiAction::Edit(step));
        shell.apply(UiAction::Type('9'));
        shell.apply(UiAction::Type('9'));
        assert!(shell.apply(UiAction::Retune).is_empty(), "99 % is not applied");
        assert_eq!(shell.screen, Screen::ExperimentSettings, "the page stays");
        assert_eq!(
            warned(&shell).as_deref(),
            Some("Mutation step (%): a number from 0 to 50"),
            "the bar at the foot says what is wrong"
        );
        assert_eq!(status(&shell), None, "in place of what it says otherwise");
        assert!(marked(&shell), "and the value is marked");
        shell.apply(UiAction::Erase);
        assert_eq!((warned(&shell), marked(&shell)), (None, false), "until it is typed on");
        assert!(status(&shell).is_some(), "then the bar says again from when changes count");
    }

    #[test]
    fn copying_answers_in_the_bar_at_the_foot() {
        let mut shell = page();
        let effects = shell.apply(UiAction::Copy(Copied::Settings));
        assert!(matches!(effects.as_slice(), [Effect::Copy(_)]), "the code goes to the clipboard");
        assert_eq!(shell.notice, Some(Notice::Copied), "the player is told");
        assert_eq!(status(&shell).as_deref(), Some("Copied to the clipboard"), "in the bar");
        let rows = shell.panel().rows;
        assert!(
            !rows.contains(&Row::Text("Copied to the clipboard".to_owned())),
            "and nowhere else: {rows:?}"
        );
        shell.notice = None;
        assert_eq!(
            status(&shell).as_deref(),
            Some("What you change here counts from generation 2 on."),
            "then the bar says what it is for again"
        );
        let mut reader = paused(Shell::new(Locale::En, &ExperimentConfig::default()));
        reader.apply(UiAction::Open(Screen::ExperimentSettings));
        assert_eq!(status(&reader), None, "a reader has no bar");
        reader.apply(UiAction::Copy(Copied::Seed));
        assert_eq!(status(&reader).as_deref(), Some("Copied to the clipboard"), "until it speaks");
    }
}
