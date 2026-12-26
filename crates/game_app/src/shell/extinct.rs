//! What happens when a lineage has died out: random founders as always - or, once the
//! player has seen enough extinctions and has a saved experiment, the question whether
//! its Evolies take over.

use std::path::PathBuf;

use domain_i18n::Msg;
use domain_opening::Feature;
use infra_persistence::AfterExtinction;

use super::panel::Row;
use super::{Effect, Screen, Shell, UiAction};

/// The extinction of an experiment from which on the game asks: until then extinctions
/// are what a beginner sees most.
pub(crate) const ASK_FROM: u32 = 10;

/// What the player can always have after an extinction, with its name.
const ANSWERS: [(AfterExtinction, Msg); 3] = [
    (AfterExtinction::Ask, Msg::ExtinctAsk),
    (AfterExtinction::Random, Msg::FoundersRandom),
    (AfterExtinction::LastSave, Msg::FoundersSaved),
];

impl Shell {
    /// Whether a saved experiment could take over after the `extinctions`-th
    /// extinction of the experiment on screen: only then is it worth looking for one.
    pub(crate) fn wonders(&self, extinctions: u32) -> bool {
        extinctions >= ASK_FROM
            && self.screen == Screen::Lab
            && self.shows(Feature::FoundersFromSave)
            && self.settings.after_extinction != AfterExtinction::Random
    }

    /// A lineage of the experiment on screen has died out for the `extinctions`-th
    /// time; `save` is the saved experiment written last. Asks the player - or answers
    /// as they always do: with the save that founds the habitat anew, if it is that.
    pub(crate) fn died_out(&mut self, extinctions: u32, save: Option<PathBuf>) -> Option<PathBuf> {
        let save = save.filter(|_| self.wonders(extinctions))?;
        match self.settings.after_extinction {
            AfterExtinction::Random => None,
            AfterExtinction::LastSave => Some(save),
            AfterExtinction::Ask => {
                self.offered = Some(save);
                self.unasked = false;
                self.screen = Screen::Extinct;
                None
            }
        }
    }

    /// The question in front of the experiment.
    pub(super) fn extinct_rows(&self) -> Vec<Row> {
        vec![
            Row::Title(self.label(Msg::ExtinctTitle)),
            Row::Text(self.label(Msg::ExtinctText)),
            self.button(Msg::ExtinctSaved, UiAction::Recolonise(true)),
            self.button(Msg::ExtinctRandom, UiAction::Recolonise(false)),
            Row::Check {
                label: self.label(Msg::ExtinctAlways),
                on: self.unasked,
                action: UiAction::Unasked,
                hint: self.label(Msg::ExtinctAlwaysHint),
            },
        ]
    }

    /// Ticks or clears "Always, without asking".
    pub(super) fn toggle_unasked(&mut self) -> Vec<Effect> {
        if self.screen == Screen::Extinct {
            self.unasked = !self.unasked;
        }
        Vec::new()
    }

    /// The answer to the question: the Evolies of the saved experiment, or the random
    /// founders that are there already. With the box ticked it is the answer from now on.
    pub(super) fn recolonise(&mut self, saved: bool) -> Vec<Effect> {
        if self.screen != Screen::Extinct {
            return Vec::new();
        }
        self.screen = Screen::Lab;
        let mut effects = Vec::new();
        if std::mem::take(&mut self.unasked) {
            self.settings.after_extinction =
                if saved { AfterExtinction::LastSave } else { AfterExtinction::Random };
            effects.push(Effect::SaveSettings);
        }
        effects.extend(self.offered.take().filter(|_| saved).map(Effect::Refound));
        effects
    }

    /// The line of the settings that says what happens after an extinction - there
    /// once founding from a saved experiment is open.
    pub(super) fn after_extinction_row(&self) -> Option<Row> {
        self.shows(Feature::FoundersFromSave).then(|| Row::Choice {
            label: self.label(Msg::ExtinctSetting),
            options: ANSWERS
                .map(|(answer, name)| (self.label(name), UiAction::AfterExtinction(answer)))
                .into(),
            chosen: ANSWERS
                .iter()
                .position(|(answer, _)| *answer == self.settings.after_extinction),
        })
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;

    fn watching() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Lab;
        shell
    }

    fn save() -> PathBuf {
        PathBuf::from("/saves/chicane.revo")
    }

    #[test]
    fn the_game_asks_from_the_tenth_extinction_on_and_only_with_a_save() {
        let mut shell = watching();
        assert!(!shell.wonders(9), "nine extinctions: a beginner sees those");
        assert_eq!(shell.died_out(9, Some(save())), None, "random founders, as always");
        assert_eq!(shell.screen, Screen::Lab, "and no question");
        assert!(shell.wonders(10), "the tenth");
        assert_eq!(shell.died_out(10, None), None, "no saved experiment: nothing to offer");
        assert_eq!(shell.screen, Screen::Lab, "so no question either");
        assert_eq!(shell.died_out(10, Some(save())), None, "nothing happens before the answer");
        assert_eq!(shell.screen, Screen::Extinct, "the question is on screen");
        let rows = shell.panel().rows;
        let expected = [
            Row::Title("Extinct".to_owned()),
            Row::Text("Nobody reached the refuge. How does this experiment go on?".to_owned()),
            Row::Button(
                "Founders from the last saved experiment".to_owned(),
                UiAction::Recolonise(true),
            ),
            Row::Button("Random founders".to_owned(), UiAction::Recolonise(false)),
            Row::Check {
                label: "Always, without asking".to_owned(),
                on: false,
                action: UiAction::Unasked,
                hint: "You can change this in the settings.".to_owned(),
            },
        ];
        assert_eq!(rows, expected, "what it says and offers");
    }

    #[test]
    fn a_new_player_is_not_asked_and_neither_is_anybody_on_another_screen() {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Lab;
        assert_eq!(shell.died_out(50, Some(save())), None, "founding from a save is not open yet");
        assert_eq!(shell.screen, Screen::Lab, "no question");
        let mut paused = watching();
        paused.screen = Screen::Pause;
        assert_eq!(paused.died_out(50, Some(save())), None, "not over another dialog");
        assert_eq!(paused.screen, Screen::Pause, "which stays");
    }

    #[test]
    fn the_answer_is_the_saved_experiment_or_the_founders_that_are_there() {
        let mut shell = watching();
        shell.died_out(10, Some(save()));
        let effects = shell.apply(UiAction::Recolonise(true));
        assert_eq!(effects, vec![Effect::Refound(PathBuf::from("/saves/chicane.revo"))], "saved");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment");
        assert!(shell.apply(UiAction::Recolonise(true)).is_empty(), "no question: no answer");

        shell.died_out(11, Some(save()));
        assert!(shell.apply(UiAction::Recolonise(false)).is_empty(), "random: they are there");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment");

        shell.died_out(12, Some(save()));
        assert!(shell.apply(UiAction::Cancel).is_empty(), "closing it");
        assert_eq!(shell.screen, Screen::Lab, "is random founders as well");
        assert_eq!(shell.settings.after_extinction, AfterExtinction::Ask, "and it asks again");
    }

    #[test]
    fn always_without_asking_remembers_the_answer() {
        let mut shell = watching();
        shell.died_out(10, Some(save()));
        shell.apply(UiAction::Unasked);
        let ticked = shell
            .panel()
            .rows
            .iter()
            .any(|row| matches!(row, Row::Check { on: true, action: UiAction::Unasked, .. }));
        assert!(ticked, "the box is ticked");
        let effects = shell.apply(UiAction::Recolonise(true));
        assert_eq!(
            effects,
            vec![Effect::SaveSettings, Effect::Refound(PathBuf::from("/saves/chicane.revo"))],
            "remembered, then done"
        );
        assert_eq!(shell.settings.after_extinction, AfterExtinction::LastSave, "the answer");
        let other = Some(PathBuf::from("/saves/later.revo"));
        assert_eq!(shell.died_out(11, other.clone()), other, "from now on without asking");
        assert_eq!(shell.screen, Screen::Lab, "no question");
        assert_eq!(shell.died_out(3, other), None, "but not before the tenth extinction");

        let mut random = watching();
        random.died_out(10, Some(save()));
        random.apply(UiAction::Unasked);
        assert_eq!(random.apply(UiAction::Recolonise(false)), vec![Effect::SaveSettings]);
        assert_eq!(random.settings.after_extinction, AfterExtinction::Random, "random, always");
        assert!(!random.wonders(10), "no look for a save any more");
        assert_eq!(random.died_out(11, Some(save())), None, "and no question");
        assert_eq!(random.screen, Screen::Lab, "the experiment goes on");

        // The box belongs to one question: the next one starts unticked.
        let mut again = watching();
        again.died_out(10, Some(save()));
        again.apply(UiAction::Unasked);
        again.apply(UiAction::Cancel);
        again.died_out(11, Some(save()));
        assert!(again.apply(UiAction::Recolonise(false)).is_empty(), "not remembered");
    }

    #[test]
    fn the_settings_say_what_happens_after_an_extinction_and_change_it() {
        let line = |shell: &Shell| {
            shell.settings().into_iter().find_map(|row| match row {
                Row::Choice { label, options, chosen }
                    if label == "Founders after an extinction" =>
                {
                    Some((options.into_iter().map(|(name, _)| name).collect::<Vec<_>>(), chosen))
                }
                _ => None,
            })
        };
        let mut shell = watching();
        shell.screen = Screen::Settings;
        let names = ["Ask", "Random", "From a saved experiment"].map(str::to_owned).to_vec();
        assert_eq!(line(&shell), Some((names, Some(0))), "it asks, to begin with");
        let effects = shell.apply(UiAction::AfterExtinction(AfterExtinction::LastSave));
        assert_eq!(effects, vec![Effect::SaveSettings], "stored right away");
        assert_eq!(line(&shell).and_then(|(_, chosen)| chosen), Some(2), "and shown");
        let new = Shell::new(Locale::En, &ExperimentConfig::default());
        assert_eq!(line(&new), None, "not there before founding from a save is open");
    }
}
