//! Leaving the page of an experiment's settings: applying what was changed there, giving
//! it up, and the question in between.

use domain_i18n::Msg;

use super::action::Onward;
use super::panel::Row;
use super::{Effect, Screen, SetupForm, Shell, UiAction};

/// What the page of an experiment's settings shows, and where it was opened from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tuning {
    /// Whether it shows what was done to the experiment, not its settings.
    pub(super) history: bool,
    /// Where it was opened from, and goes back to.
    pub(super) from: Screen,
}

impl Default for Tuning {
    fn default() -> Self {
        Self { history: false, from: Screen::Lab }
    }
}

impl Shell {
    /// Asks whether the changes that are not applied are, before the page is left.
    pub(super) fn staged_rows(&self) -> Vec<Row> {
        vec![
            Row::Title(self.label(Msg::StagedTitle)),
            Row::Text(self.label(Msg::StagedText)),
            self.button(Msg::UnsavedStay, UiAction::Cancel),
            self.button(Msg::StagedLeave, UiAction::Unstage),
            self.button(Msg::StagedApply, UiAction::Retune),
        ]
    }

    /// Opens the page from `previous`: what is changed starts from what is.
    pub(super) fn open_tuning(&mut self, previous: Screen) {
        if let Some(running) = &self.running {
            self.form = SetupForm::from_config(running);
        }
        self.tuning.history = false;
        if matches!(previous, Screen::Pause | Screen::Lab) {
            self.tuning.from = previous;
        }
    }

    /// Where a way out of the page leads that has to wait for an answer first, if
    /// there are changes that are not applied.
    pub(super) fn held_back(&self, to: Screen) -> Option<Onward> {
        if self.screen != Screen::ExperimentSettings || self.unapplied() == 0 {
            return None;
        }
        match to {
            Screen::HabitatChange => Some(Onward::Habitat),
            Screen::Refound => Some(Onward::Founders),
            _ => None,
        }
    }

    /// Goes where the player was going when the page was left.
    fn onward(&mut self, onward: Onward) -> Vec<Effect> {
        self.screen = Screen::ExperimentSettings;
        match onward {
            Onward::Back => {
                self.screen = self.tuning.from;
                Vec::new()
            }
            Onward::Habitat => self.open(Screen::HabitatChange),
            Onward::Founders => self.open(Screen::Refound),
        }
    }

    /// Applies what the form says to the running experiment, then goes back to where
    /// the page was opened from - or on to where the player was going.
    pub(super) fn retune(&mut self) -> Vec<Effect> {
        let onward = match self.screen {
            Screen::ExperimentSettings => Onward::Back,
            Screen::Staged(onward) => onward,
            _ => return Vec::new(),
        };
        let Some(running) = self.running.clone().filter(|_| self.unapplied() > 0) else {
            return Vec::new();
        };
        self.editing = None;
        let wanted = self.wanted(&running);
        self.running = Some(wanted.clone());
        let mut effects = vec![Effect::Retune(wanted)];
        effects.extend(self.onward(onward));
        effects
    }

    /// Gives up the changes that are not applied: on the page they are simply gone,
    /// in its question the player then goes on.
    pub(super) fn unstage(&mut self) -> Vec<Effect> {
        let onward = match self.screen {
            Screen::ExperimentSettings => None,
            Screen::Staged(onward) => Some(onward),
            _ => return Vec::new(),
        };
        if let Some(running) = &self.running {
            self.form = SetupForm::from_config(running);
        }
        self.editing = None;
        onward.map_or_else(Vec::new, |onward| self.onward(onward))
    }

    /// Shows what was done to the experiment (`true`), or its settings.
    pub(super) fn show_history(&mut self, on: bool) {
        if self.screen == Screen::ExperimentSettings {
            self.tuning.history = on;
        }
    }
}
