//! What happens when a lineage has died out: random founders as always - or, once the
//! player has seen enough extinctions and has a saved experiment, the question whether
//! its Evolies take over.

use std::path::PathBuf;

use domain_i18n::Msg;
use domain_opening::Feature;

use super::panel::Row;
use super::{Effect, Screen, Shell, UiAction};

/// The extinction of an experiment from which on the game asks: until then extinctions
/// are what a beginner sees most.
pub(crate) const ASK_FROM: u32 = 10;

impl Shell {
    /// Whether a saved experiment could take over after the `extinctions`-th
    /// extinction of the experiment on screen: only then is it worth looking for one.
    pub(crate) fn wonders(&self, extinctions: u32) -> bool {
        extinctions >= ASK_FROM
            && self.screen == Screen::Lab
            && self.shows(Feature::FoundersFromSave)
    }

    /// A lineage of the experiment on screen has died out for the `extinctions`-th
    /// time; `save` is the saved experiment written last. Asks the player, if there
    /// is something to ask. The answer holds for this experiment only: a lab that has
    /// chosen founders, or random ones for good, reports no extinction here.
    pub(crate) fn died_out(&mut self, extinctions: u32, save: Option<PathBuf>) {
        if let Some(save) = save.filter(|_| self.wonders(extinctions)) {
            self.offered = Some(save);
            self.unasked = false;
            self.screen = Screen::Extinct;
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
                was: None,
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
    /// founders that are there already. The Evolies of a save stay the founders of
    /// this experiment by themselves; with the box ticked random ones do too.
    pub(super) fn recolonise(&mut self, saved: bool) -> Vec<Effect> {
        if self.screen != Screen::Extinct {
            return Vec::new();
        }
        self.screen = Screen::Lab;
        let always = std::mem::take(&mut self.unasked);
        let offered = self.offered.take();
        if saved {
            offered.map(Effect::Refound).into_iter().collect()
        } else if always {
            vec![Effect::AskNoMore]
        } else {
            Vec::new()
        }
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
        shell.died_out(9, Some(save()));
        assert_eq!(shell.screen, Screen::Lab, "and no question");
        assert!(shell.wonders(10), "the tenth");
        shell.died_out(10, None);
        assert_eq!(shell.screen, Screen::Lab, "so no question either");
        shell.died_out(10, Some(save()));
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
                hint: "For this experiment. Its founders can be changed in the pause menu."
                    .to_owned(),
                was: None,
            },
        ];
        assert_eq!(rows, expected, "what it says and offers");
    }

    #[test]
    fn a_new_player_is_not_asked_and_neither_is_anybody_on_another_screen() {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Lab;
        shell.died_out(50, Some(save()));
        assert_eq!(shell.screen, Screen::Lab, "founding from a save is not open: no question");
        let mut paused = watching();
        paused.screen = Screen::Pause;
        paused.died_out(50, Some(save()));
        assert_eq!(paused.screen, Screen::Pause, "not over another dialog, which stays");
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
        shell.died_out(13, Some(save()));
        assert_eq!(shell.screen, Screen::Extinct, "and it asks again");
    }

    #[test]
    fn always_without_asking_holds_for_this_experiment_and_no_other() {
        let mut shell = watching();
        let before = shell.settings;
        shell.died_out(10, Some(save()));
        shell.apply(UiAction::Unasked);
        let ticked = shell
            .panel()
            .rows
            .iter()
            .any(|row| matches!(row, Row::Check { on: true, action: UiAction::Unasked, .. }));
        assert!(ticked, "the box is ticked");
        // The Evolies of a save stay the founders by themselves: nothing else to remember.
        let effects = shell.apply(UiAction::Recolonise(true));
        assert_eq!(effects, vec![Effect::Refound(PathBuf::from("/saves/chicane.revo"))], "done");

        let mut random = watching();
        random.died_out(10, Some(save()));
        random.apply(UiAction::Unasked);
        let told = random.apply(UiAction::Recolonise(false));
        assert_eq!(told, vec![Effect::AskNoMore], "the experiment on screen is told");
        assert_eq!(random.settings, before, "and nothing is stored for the experiments to come");
        // Bug: the answer was a setting of the game, so the next experiment - started
        // with random founders - got the Evolies of the last save after its extinctions.
        random.died_out(10, Some(save()));
        assert_eq!(random.screen, Screen::Extinct, "another experiment is asked again");

        // The box belongs to one question: the next one starts unticked.
        let mut again = watching();
        again.died_out(10, Some(save()));
        again.apply(UiAction::Unasked);
        again.apply(UiAction::Cancel);
        again.died_out(11, Some(save()));
        assert!(again.apply(UiAction::Recolonise(false)).is_empty(), "not remembered");
    }
}
