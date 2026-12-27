//! Moving between the screens: opening one, going back, confirming a dialog - and the
//! keys that are text.

use super::notice::is_reserved;
use super::{
    Effect, Going, Leaving, MAX_DESCRIPTION_LENGTH, MAX_NAME_LENGTH, Notice, Onward, Screen, Shell,
    UiAction,
};

impl Shell {
    pub(super) fn open(&mut self, screen: Screen) -> Vec<Effect> {
        if !self.reaches(screen) {
            return Vec::new();
        }
        let previous = self.screen;
        let leaving_lab = matches!(previous, Screen::Pause) && screen == Screen::MainMenu;
        // Generations that are not saved are asked about before they are left behind.
        if leaving_lab && self.asks_before(Going::Menu) {
            return Vec::new();
        }
        // So are changed settings that are not applied.
        if let Some(onward) = self.held_back(screen) {
            self.screen = Screen::Staged(onward);
            return Vec::new();
        }
        self.languages_open = false;
        if screen == Screen::HabitatList && self.unsaved() {
            self.screen = Screen::Unsaved(Leaving::Load);
            return Vec::new();
        }
        let effects = match screen {
            Screen::MainMenu if leaving_lab => {
                self.running = None;
                self.begin();
                vec![Effect::LeaveLab]
            }
            // A new experiment starts from a seed of its own.
            Screen::Setup if self.screen == Screen::MainMenu && !self.asked.seed => {
                vec![Effect::RefreshLibrary, Effect::NewSeed]
            }
            Screen::Setup
            | Screen::Load
            | Screen::HabitatList
            | Screen::HabitatPicker
            | Screen::HabitatChange
            | Screen::Refound
            | Screen::FoundersPicker => {
                vec![Effect::RefreshLibrary]
            }
            Screen::HabitatNameDialog => {
                // Only a habitat that can be used gets a name.
                if let Err(flaw) = self.creator.draft.build() {
                    self.notice = Some(Notice::Flaw(flaw));
                    return Vec::new();
                }
                self.name = self.creator.name.clone().unwrap_or_default();
                self.describing = false;
                Vec::new()
            }
            Screen::SaveDialog => {
                self.name_the_save();
                Vec::new()
            }
            _ => Vec::new(),
        };
        self.screen = screen;
        if screen == Screen::Setup {
            self.settle_habitat();
        }
        // What is changed starts from what is.
        if screen == Screen::ExperimentSettings {
            self.open_tuning(previous);
        }
        effects
    }

    pub(super) fn cancel(&mut self) -> Vec<Effect> {
        // Escape first gives up what is open on the screen, then the screen.
        if self.editing.take().is_some() || std::mem::take(&mut self.describing) {
            return Vec::new();
        }
        if self.languages_open {
            self.languages_open = false;
            return Vec::new();
        }
        let back = match self.screen {
            Screen::MainMenu => return Vec::new(),
            // A drawing that is not saved is asked about first.
            Screen::Creator if self.unsaved() => Screen::Unsaved(Leaving::Back),
            Screen::Setup
            | Screen::Load
            | Screen::Creator
            | Screen::Achievements
            | Screen::Settings => Screen::MainMenu,
            Screen::Credits => Screen::Settings,
            Screen::SaveDialog | Screen::Lose(_) => {
                self.stay();
                Screen::Pause
            }
            Screen::Lab | Screen::HabitatChange | Screen::Refound => Screen::Pause,
            Screen::Pause | Screen::Extinct => Screen::Lab,
            // Changes that are not applied are asked about first.
            Screen::ExperimentSettings if self.unapplied() > 0 => Screen::Staged(Onward::Back),
            Screen::ExperimentSettings => self.tuning.from,
            Screen::Staged(_) => Screen::ExperimentSettings,
            Screen::HabitatNameDialog => {
                self.creator.then = None;
                self.waiting = None;
                Screen::Creator
            }
            Screen::Unsaved(_) => {
                self.waiting = None;
                self.bound = None;
                Screen::Creator
            }
            Screen::HabitatList => Screen::Creator,
            Screen::DeleteHabitat => self.back_from_delete(),
            Screen::AchievementsReset => Screen::Achievements,
            Screen::HabitatPicker | Screen::FoundersPicker => Screen::Setup,
        };
        self.screen = back;
        Vec::new()
    }

    pub(super) fn confirm(&mut self) -> Vec<Effect> {
        if self.editing.is_some() {
            self.commit();
            return Vec::new();
        }
        // Enter first ends the description, then saves.
        if std::mem::take(&mut self.describing) {
            return Vec::new();
        }
        let name = self.name.trim().to_owned();
        if !self.names() {
            return Vec::new();
        }
        if name.is_empty() {
            self.notice = Some(Notice::NameRequired);
            return Vec::new();
        }
        if self.screen == Screen::SaveDialog {
            self.screen = Screen::Pause;
            return vec![Effect::Save(name)];
        }
        if is_reserved(&name) {
            self.notice = Some(Notice::NameReserved);
            return Vec::new();
        }
        match self.creator.draft.build() {
            Ok(habitat) => {
                self.screen = Screen::Creator;
                let description = self.creator.description.trim().to_owned();
                let mut effects = vec![Effect::SaveHabitat { name, description, habitat }];
                // The name was asked for on the way somewhere: go on there.
                if let Some(leaving) = self.creator.then.take() {
                    effects.extend(self.leave_saving(leaving));
                }
                effects
            }
            Err(flaw) => {
                self.notice = Some(Notice::Flaw(flaw));
                Vec::new()
            }
        }
    }

    /// A key that is text: a character, or the one that takes the last away.
    pub(super) fn text_action(&mut self, action: UiAction) {
        match action {
            UiAction::Type(character) if self.editing.is_some() => self.type_value(character),
            UiAction::Erase if self.editing.is_some() => self.erase_value(),
            UiAction::Type(character) if self.describing => {
                let text = &mut self.creator.description;
                if !character.is_control() && text.chars().count() < MAX_DESCRIPTION_LENGTH {
                    text.push(character);
                }
            }
            UiAction::Erase if self.describing => {
                self.creator.description.pop();
            }
            UiAction::Type(character) => {
                if self.names()
                    && !character.is_control()
                    && self.name.chars().count() < MAX_NAME_LENGTH
                {
                    self.name.push(character);
                }
            }
            UiAction::Erase if self.names() => {
                self.name.pop();
            }
            _ => {}
        }
    }
}
