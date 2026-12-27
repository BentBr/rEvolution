//! Before generations are lost: restarting or leaving an experiment that has moved on
//! since it was last saved asks first, unless the player switched the question off.

use domain_i18n::Msg;

use super::action::Going;
use super::panel::Row;
use super::{Effect, Notice, Screen, Shell, UiAction};

/// How far the experiment on screen is, and how far it was when it was last safe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Progress {
    /// Generations that have ended, and the number of the one after the one under way.
    seen: (u32, u32),
    /// When it was last saved, loaded or started: the generations that had ended and
    /// how many things had been done to it.
    kept: (u32, usize),
    /// The name it was saved or loaded under.
    name: Option<String>,
    /// Whether "Never ask again" is ticked.
    never: bool,
    /// What goes on once it is saved.
    going: Option<Going>,
}

impl Default for Progress {
    fn default() -> Self {
        Self { seen: (0, 2), kept: (0, 0), name: None, never: false, going: None }
    }
}

impl Progress {
    /// An experiment read from the save called `name`, as far as it was then.
    pub(crate) fn loaded(name: Option<String>, lived: u32, changes: usize) -> Self {
        Self {
            seen: (lived, lived.saturating_add(2)),
            kept: (lived, changes),
            name,
            ..Self::default()
        }
    }

    /// The generations that have ended, and the number of the one after the one under way.
    pub(crate) const fn seen(&self) -> (u32, u32) {
        self.seen
    }

    /// Takes note of how far the experiment is.
    pub(crate) const fn see(&mut self, lived: u32, next: u32) {
        self.seen = (lived, next);
    }

    /// The generation from which a change made now counts.
    pub(super) const fn generation(&self) -> u32 {
        self.seen.1
    }
}

impl Shell {
    /// How many generations would be lost if the experiment were given up now - if the
    /// game is to ask about it at all: saving is open to the player, the question is
    /// not switched off, and the experiment has moved on since it was last safe.
    pub(super) fn loses(&self) -> Option<u32> {
        let asks =
            self.settings.ask_unsaved && self.running.is_some() && self.reaches(Screen::SaveDialog);
        let progress = &self.progress;
        let (lived, _) = progress.seen;
        let (kept, changes) = progress.kept;
        let moved = lived > kept || self.history.len() != changes;
        // Never saved, every generation goes; otherwise those since then.
        let since = if progress.name.is_some() { lived.saturating_sub(kept) } else { lived };
        (asks && moved).then_some(since)
    }

    /// Asks before `going` if something would be lost; says whether it did.
    pub(super) fn asks_before(&mut self, going: Going) -> bool {
        let asks = self.screen == Screen::Pause && self.loses().is_some();
        if asks {
            self.progress.never = false;
            self.screen = Screen::Lose(going);
        }
        asks
    }

    /// The question: what would be lost, the box that ends the asking, and the three
    /// answers - stay, go on without saving, save and go on.
    pub(super) fn lose_rows(&self, going: Going) -> Vec<Row> {
        let lost = self.loses().unwrap_or(0).to_string();
        let count = if self.progress.name.is_some() { Msg::LoseSince } else { Msg::LoseAll };
        let (without, saving) = match going {
            Going::Restart => (Msg::LoseRestart, Msg::LoseSaveRestart),
            Going::Menu => (Msg::LoseLeave, Msg::LoseSaveLeave),
        };
        vec![
            Row::Title(self.label(Msg::LoseTitle)),
            Row::Text(count.with(self.locale, &[&lost])),
            Row::Check {
                label: self.label(Msg::LoseNever),
                on: self.progress.never,
                action: UiAction::Never,
                hint: String::new(),
                was: None,
            },
            self.button(Msg::LoseStay, UiAction::Cancel),
            self.button(without, UiAction::Abandon),
            self.button(saving, UiAction::SaveAnd),
        ]
    }

    /// What is done with the experiment as a whole: its settings applied or given up,
    /// its history looked at, itself started anew - after the question, if it has one.
    pub(super) fn with_the_experiment(&mut self, action: UiAction) -> Vec<Effect> {
        match action {
            UiAction::Retune => self.retune(),
            UiAction::Unstage => self.unstage(),
            UiAction::Abandon => self.abandon(),
            UiAction::Restart if self.asks_before(Going::Restart) => Vec::new(),
            UiAction::Restart => self.restart(),
            UiAction::History(on) => {
                self.show_history(on);
                Vec::new()
            }
            UiAction::Never => {
                self.tick_never();
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Ticks or clears "Never ask again".
    const fn tick_never(&mut self) {
        if matches!(self.screen, Screen::Lose(_)) {
            self.progress.never = !self.progress.never;
        }
    }

    /// With the box ticked, an answer that goes on switches the question off for good.
    fn settle_never(&mut self) -> Vec<Effect> {
        if !std::mem::take(&mut self.progress.never) {
            return Vec::new();
        }
        self.settings.ask_unsaved = false;
        vec![Effect::SaveSettings]
    }

    /// Does what was asked about. Nothing is left to ask: what is lost is lost, or safe.
    fn go(&mut self, going: Going) -> Vec<Effect> {
        self.progress.kept = (self.progress.seen.0, self.history.len());
        self.screen = Screen::Pause;
        match going {
            Going::Restart => self.restart(),
            Going::Menu => self.open(Screen::MainMenu),
        }
    }

    /// Goes on without saving: the generations are lost.
    pub(super) fn abandon(&mut self) -> Vec<Effect> {
        let Screen::Lose(going) = self.screen else { return Vec::new() };
        let mut effects = self.settle_never();
        effects.extend(self.go(going));
        effects
    }

    /// Saves first, under the name the experiment has - without one the save dialog
    /// asks for it - and goes on once it is saved.
    pub(super) fn save_and_go(&mut self) -> Vec<Effect> {
        let Screen::Lose(going) = self.screen else { return Vec::new() };
        let mut effects = self.settle_never();
        self.progress.going = Some(going);
        if let Some(name) = self.progress.name.clone() {
            self.screen = Screen::Pause;
            effects.push(Effect::Save(name));
        } else {
            self.name.clear();
            self.screen = Screen::SaveDialog;
        }
        effects
    }

    /// The save dialog opens with the name the experiment has.
    pub(super) fn name_the_save(&mut self) {
        if let Some(name) = &self.progress.name {
            self.name.clone_from(name);
        }
    }

    /// Nothing waits for a save any more: the player turned back.
    pub(super) const fn stay(&mut self) {
        self.progress.going = None;
        self.progress.never = false;
    }

    /// What saving the experiment came to. Saved, it is safe as it is now, and what
    /// waited for that goes on; not saved, nothing is lost: the player stays and
    /// reads why.
    pub(crate) fn saved(&mut self, said: Notice) -> Vec<Effect> {
        let going = self.progress.going.take();
        let effects = if let Notice::Saved(name, _) = &said {
            self.progress.name = Some(name.clone());
            self.progress.kept = (self.progress.seen.0, self.history.len());
            going.map_or_else(Vec::new, |going| self.go(going))
        } else {
            Vec::new()
        };
        self.notice = Some(said);
        effects
    }

    /// A new experiment: nothing of it is saved, nothing has happened to it.
    pub(super) fn begin(&mut self) {
        self.progress = Progress::default();
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::{Change, Deed, ExperimentConfig};
    use domain_i18n::Locale;

    use super::super::{Fault, Layout};
    use super::*;

    fn paused(mut shell: Shell) -> Shell {
        shell.running = Some(ExperimentConfig { seed: 36, ..ExperimentConfig::default() });
        shell.screen = Screen::Pause;
        shell
    }

    /// A paused experiment of a player who can save, `lived` generations old.
    fn aged(lived: u32) -> Shell {
        let mut shell = paused(Shell::unlocked(Locale::En, &ExperimentConfig::default()));
        shell.progress.see(lived, lived.saturating_add(2));
        shell
    }

    fn saved(name: &str) -> Notice {
        Notice::Saved(name.to_owned(), 512)
    }

    #[test]
    fn nothing_lost_nothing_asked() {
        let mut shell = aged(0);
        assert_eq!(shell.loses(), None, "no generation has ended");
        let effects = shell.apply(UiAction::Restart);
        assert!(matches!(effects.as_slice(), [Effect::Start(_)]), "restarted at once: {effects:?}");
        assert_eq!(shell.screen, Screen::Lab, "and running");
        let mut leaving = aged(0);
        assert_eq!(leaving.apply(UiAction::Open(Screen::MainMenu)), vec![Effect::LeaveLab], "left");
        assert_eq!(leaving.screen, Screen::MainMenu, "at once as well");
    }

    #[test]
    fn restarting_asks_when_generations_would_be_lost() {
        let mut shell = aged(87);
        assert!(shell.apply(UiAction::Restart).is_empty(), "nothing happens yet");
        assert_eq!(shell.screen, Screen::Lose(Going::Restart), "the question is on screen");
        let expected = [
            Row::Title("Save this experiment first?".to_owned()),
            Row::Text("It has never been saved. Generations that would be lost: 87.".to_owned()),
            Row::Check {
                label: "Never ask again".to_owned(),
                on: false,
                action: UiAction::Never,
                hint: String::new(),
                was: None,
            },
            Row::Button("Cancel".to_owned(), UiAction::Cancel),
            Row::Button("Restart without saving".to_owned(), UiAction::Abandon),
            Row::Button("Save and restart".to_owned(), UiAction::SaveAnd),
        ];
        let panel = shell.panel();
        assert_eq!((panel.layout, panel.rows), (Layout::Dialog, expected.to_vec()), "what it says");
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Pause, "cancel: the pause menu again");
        assert!(shell.running.is_some(), "and the experiment is still there");

        assert!(shell.apply(UiAction::Open(Screen::MainMenu)).is_empty(), "leaving waits too");
        assert_eq!(shell.screen, Screen::Lose(Going::Menu), "with the same question");
        let rows = shell.panel().rows;
        assert!(
            rows.contains(&Row::Button("Leave without saving".to_owned(), UiAction::Abandon))
                && rows.contains(&Row::Button("Save and leave".to_owned(), UiAction::SaveAnd)),
            "and its own answers: {rows:?}"
        );
    }

    #[test]
    fn going_on_without_saving_does_what_was_asked_about() {
        let mut shell = aged(5);
        shell.apply(UiAction::Restart);
        let effects = shell.apply(UiAction::Abandon);
        assert!(matches!(effects.as_slice(), [Effect::Start(_)]), "restarted: {effects:?}");
        assert_eq!(shell.screen, Screen::Lab, "and running");
        assert_eq!(shell.progress, Progress::default(), "a new experiment: nothing to lose");

        let mut leaving = aged(5);
        leaving.apply(UiAction::Open(Screen::MainMenu));
        assert_eq!(leaving.apply(UiAction::Abandon), vec![Effect::LeaveLab], "left");
        assert_eq!((leaving.screen, leaving.running.is_none()), (Screen::MainMenu, true), "gone");
        assert!(leaving.apply(UiAction::Abandon).is_empty(), "only from the question");
        assert!(leaving.apply(UiAction::SaveAnd).is_empty(), "saving first as well");
    }

    #[test]
    fn something_done_to_the_experiment_counts_like_a_generation() {
        let mut shell = aged(0);
        shell.history = vec![Change { generation: 1, deed: Deed::Preserved(true) }];
        assert_eq!(shell.loses(), Some(0), "no generation, but a change");
        shell.apply(UiAction::Restart);
        assert_eq!(shell.screen, Screen::Lose(Going::Restart), "asked about");
    }

    #[test]
    fn a_saved_experiment_is_saved_under_its_name_and_then_goes_on() {
        let mut shell = aged(0);
        shell.progress = Progress::loaded(Some("Bog run".to_owned()), 40, 2);
        shell.history = vec![
            Change { generation: 3, deed: Deed::Preserved(true) },
            Change { generation: 4, deed: Deed::Preserved(false) },
        ];
        assert_eq!(shell.loses(), None, "just loaded: nothing to lose");
        shell.progress.see(47, 48);
        shell.apply(UiAction::Restart);
        let said = "Generations since your last save that would be lost: 7.";
        assert!(shell.panel().rows.contains(&Row::Text(said.to_owned())), "those since then");
        let effects = shell.apply(UiAction::SaveAnd);
        assert_eq!(effects, vec![Effect::Save("Bog run".to_owned())], "saved under its name");
        assert_eq!(shell.screen, Screen::Pause, "the pause menu waits for the save");
        let more = shell.saved(saved("Bog run"));
        assert!(matches!(more.as_slice(), [Effect::Start(_)]), "saved: restarted: {more:?}");
        assert_eq!(shell.screen, Screen::Lab, "and running");
        assert_eq!(shell.notice, Some(saved("Bog run")), "the player reads that it was saved");
    }

    #[test]
    fn a_save_that_fails_loses_nothing() {
        let mut shell = aged(0);
        shell.progress = Progress::loaded(Some("Bog run".to_owned()), 40, 0);
        shell.progress.see(47, 48);
        shell.apply(UiAction::Open(Screen::MainMenu));
        shell.apply(UiAction::SaveAnd);
        let failed = Notice::SaveFailed(Fault::Full);
        assert!(shell.saved(failed.clone()).is_empty(), "not saved: nothing goes on");
        assert_eq!(shell.screen, Screen::Pause, "the pause menu stays open");
        assert!(shell.running.is_some(), "with the experiment");
        assert_eq!(shell.notice, Some(failed), "and says why");
        let rows = shell.panel().rows;
        assert!(rows.iter().any(|row| matches!(row, Row::Warning(_))), "as a warning: {rows:?}");
        assert_eq!(shell.loses(), Some(7), "the generations are still not saved");
        // A save by hand afterwards is only a save: nobody is waiting for it any more.
        assert!(shell.saved(saved("Bog run")).is_empty(), "nothing goes on behind the back");
        assert_eq!((shell.screen, shell.loses()), (Screen::Pause, None), "saved, and still here");
    }

    #[test]
    fn without_a_name_the_save_dialog_asks_for_one_first() {
        let mut shell = aged(5);
        shell.name = "left over".to_owned();
        shell.apply(UiAction::Open(Screen::MainMenu));
        assert!(shell.apply(UiAction::SaveAnd).is_empty(), "nothing to save under yet");
        assert_eq!(shell.screen, Screen::SaveDialog, "the name is asked for");
        assert_eq!(shell.name, "", "from an empty box");
        for letter in "Run".chars() {
            shell.apply(UiAction::Type(letter));
        }
        assert_eq!(shell.apply(UiAction::Confirm), vec![Effect::Save("Run".to_owned())], "saved");
        assert_eq!(shell.saved(saved("Run")), vec![Effect::LeaveLab], "then on to the menu");
        assert_eq!(shell.screen, Screen::MainMenu, "as asked");

        let mut turned = aged(5);
        turned.apply(UiAction::Restart);
        turned.apply(UiAction::SaveAnd);
        turned.apply(UiAction::Cancel);
        assert_eq!(turned.screen, Screen::Pause, "turned back in the save dialog");
        turned.apply(UiAction::Open(Screen::SaveDialog));
        turned.apply(UiAction::Type('A'));
        turned.apply(UiAction::Confirm);
        assert!(turned.saved(saved("A")).is_empty(), "a save by hand restarts nothing");
        assert_eq!(turned.screen, Screen::Pause, "the player stays");
        turned.apply(UiAction::Open(Screen::SaveDialog));
        assert_eq!(turned.name, "A", "and the dialog knows the name from now on");
    }

    #[test]
    fn never_ask_again_counts_with_an_answer_that_goes_on() {
        let mut shell = aged(5);
        shell.apply(UiAction::Restart);
        shell.apply(UiAction::Never);
        let ticked = |asked: &Shell| {
            asked.panel().rows.into_iter().find_map(|row| match row {
                Row::Check { on, .. } => Some(on),
                _ => None,
            })
        };
        assert_eq!(ticked(&shell), Some(true), "ticked");
        shell.apply(UiAction::Cancel);
        assert!(shell.settings.ask_unsaved, "cancel does not count");
        shell.apply(UiAction::Restart);
        assert_eq!(ticked(&shell), Some(false), "and the box is empty the next time");
        shell.apply(UiAction::Never);
        let effects = shell.apply(UiAction::Abandon);
        assert!(
            matches!(effects.as_slice(), [Effect::SaveSettings, Effect::Start(_)]),
            "stored, then restarted: {effects:?}"
        );
        assert!(!shell.settings.ask_unsaved, "the question is switched off");
        shell.screen = Screen::Pause;
        shell.progress.see(9, 10);
        assert_eq!(shell.loses(), None, "for every experiment");
        assert_eq!(
            shell.apply(UiAction::Open(Screen::MainMenu)),
            vec![Effect::LeaveLab],
            "one click"
        );
        shell.screen = Screen::Pause;
        shell.apply(UiAction::Never);
        assert!(!shell.progress.never, "the box is only in the question");
    }

    #[test]
    fn the_question_can_be_switched_back_on_in_the_settings() {
        let mut shell = aged(5);
        shell.settings.ask_unsaved = false;
        shell.screen = Screen::Settings;
        let switch = |shown: &Shell| {
            shown.panel().rows.into_iter().find_map(|row| match row {
                Row::Check { label, on, action: UiAction::AskUnsaved, .. } => Some((label, on)),
                _ => None,
            })
        };
        let label = "Ask before unsaved generations are lost".to_owned();
        assert_eq!(switch(&shell), Some((label.clone(), false)), "off, as the player left it");
        assert_eq!(shell.apply(UiAction::AskUnsaved), vec![Effect::SaveSettings], "stored at once");
        assert_eq!(switch(&shell), Some((label, true)), "on again");
        shell.screen = Screen::Pause;
        shell.apply(UiAction::Restart);
        assert_eq!(shell.screen, Screen::Lose(Going::Restart), "and the game asks again");
        assert!(infra_persistence::Settings::default().ask_unsaved, "on at first");
    }

    #[test]
    fn early_in_the_game_nothing_is_asked() {
        let mut shell = paused(Shell::new(Locale::En, &ExperimentConfig::default()));
        shell.progress.see(9, 10);
        assert_eq!(shell.loses(), None, "saving is not open yet");
        let effects = shell.apply(UiAction::Restart);
        assert!(matches!(effects.as_slice(), [Effect::Start(_)]), "restarted at once: {effects:?}");
        shell.screen = Screen::Settings;
        let rows = shell.panel().rows;
        assert!(
            !rows.iter().any(|row| matches!(row, Row::Check { action: UiAction::AskUnsaved, .. })),
            "and no switch for a question that is never asked"
        );
    }
}
