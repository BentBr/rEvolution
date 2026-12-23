//! The shell around the simulation: which screen is open, what the menus hold,
//! and what a click or key press does.
//!
//! Engine-free on purpose (only the `Resource` derive touches Bevy). A click or
//! key becomes a [`UiAction`]; [`Shell::apply`] changes the state and returns
//! the [`Effect`]s (start, save, load, ...) that need the outside world. What a
//! screen shows comes from [`Shell::panel`].

mod creator;
mod form;
mod rows;

use std::path::PathBuf;

use bevy::prelude::Resource;
pub(crate) use creator::{Creator, Tool};
use domain_experiment::ExperimentConfig;
use domain_habitat::{Habitat, HabitatFlaw};
use domain_i18n::{Locale, Msg};
pub(crate) use form::{Field, SetupForm, Step};
use infra_persistence::{SaveSummary, SavedHabitat};
pub(crate) use rows::{Layout, Panel, Row};

/// Longest name a save or habitat can be given.
const MAX_NAME_LENGTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Screen {
    #[default]
    MainMenu,
    Setup,
    Load,
    /// The experiment is running; the HUD is shown instead of a menu.
    Lab,
    Pause,
    SaveDialog,
    Creator,
    HabitatNameDialog,
}

/// Something the player did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiAction {
    Open(Screen),
    Adjust(Field, Step),
    Start,
    Load(usize),
    SwitchLocale,
    Quit,
    /// Escape, or a "Back" button.
    Cancel,
    /// Enter, or a "Save" button in a name dialog.
    Confirm,
    Type(char),
    Erase,
    Tool(Tool),
    ClearDraft,
}

/// Something the outside world has to do after an action.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Effect {
    Start(ExperimentConfig),
    Load(PathBuf),
    Save(String),
    SaveHabitat(String, Habitat),
    SaveSettings,
    /// Re-read the saved experiments and custom habitats from disk.
    RefreshLibrary,
    /// Drop the running experiment.
    LeaveLab,
    Quit,
}

/// A one-line message for the player, kept until the next action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Notice {
    Saved(String),
    SaveFailed(String),
    LoadFailed(String),
    NameRequired,
    HabitatSaved(String),
    Flaw(HabitatFlaw),
    /// Fast-forward stopped: every Evoly survived this generation.
    AllSurvived(u32),
}

pub(crate) const fn flaw_text(flaw: HabitatFlaw) -> Msg {
    match flaw {
        HabitatFlaw::ZoneOutsideBounds => Msg::FlawOutside,
        HabitatFlaw::ZoneTooSmall => Msg::FlawTooSmall,
        HabitatFlaw::ZonesOverlap => Msg::FlawOverlap,
        HabitatFlaw::ZoneWalledIn => Msg::FlawWalledIn,
        HabitatFlaw::BarrierTooThin => Msg::FlawThin,
    }
}

impl Notice {
    pub(crate) fn text(&self, locale: Locale) -> String {
        match self {
            Self::Saved(name) => Msg::Saved.with(locale, &[name]),
            Self::SaveFailed(reason) => Msg::SaveFailed.with(locale, &[reason]),
            Self::LoadFailed(reason) => Msg::LoadFailed.with(locale, &[reason]),
            Self::NameRequired => Msg::NameRequired.text(locale).to_owned(),
            Self::HabitatSaved(name) => Msg::HabitatSaved.with(locale, &[name]),
            Self::Flaw(flaw) => flaw_text(*flaw).text(locale).to_owned(),
            Self::AllSurvived(generation) => {
                Msg::FastReached.with(locale, &[&generation.to_string()])
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Resource)]
pub(crate) struct Shell {
    pub(crate) screen: Screen,
    pub(crate) locale: Locale,
    pub(crate) form: SetupForm,
    /// Saved custom habitats, as last read from disk.
    pub(crate) customs: Vec<SavedHabitat>,
    /// Saved experiments, as last read from disk.
    pub(crate) saves: Vec<(PathBuf, SaveSummary)>,
    /// The name being typed in a name dialog.
    pub(crate) name: String,
    pub(crate) notice: Option<Notice>,
    pub(crate) creator: Creator,
}

impl Shell {
    pub(crate) fn new(locale: Locale, config: &ExperimentConfig) -> Self {
        Self {
            screen: Screen::MainMenu,
            locale,
            form: SetupForm::from_config(config),
            customs: Vec::new(),
            saves: Vec::new(),
            name: String::new(),
            notice: None,
            creator: Creator::default(),
        }
    }

    /// Whether key presses are text for a name right now.
    pub(crate) const fn is_typing(&self) -> bool {
        matches!(self.screen, Screen::SaveDialog | Screen::HabitatNameDialog)
    }

    fn open(&mut self, screen: Screen) -> Vec<Effect> {
        let leaving_lab = matches!(self.screen, Screen::Pause) && screen == Screen::MainMenu;
        let effects = match screen {
            Screen::MainMenu if leaving_lab => vec![Effect::LeaveLab],
            Screen::Setup | Screen::Load => vec![Effect::RefreshLibrary],
            Screen::HabitatNameDialog => {
                // Only a habitat that can be used gets a name.
                if let Err(flaw) = self.creator.draft.build() {
                    self.notice = Some(Notice::Flaw(flaw));
                    return Vec::new();
                }
                Vec::new()
            }
            _ => Vec::new(),
        };
        self.screen = screen;
        effects
    }

    const fn cancel(&mut self) -> Vec<Effect> {
        let back = match self.screen {
            Screen::MainMenu => return Vec::new(),
            Screen::Setup | Screen::Load | Screen::Creator => Screen::MainMenu,
            Screen::Lab | Screen::SaveDialog => Screen::Pause,
            Screen::Pause => Screen::Lab,
            Screen::HabitatNameDialog => Screen::Creator,
        };
        self.screen = back;
        Vec::new()
    }

    fn confirm(&mut self) -> Vec<Effect> {
        let name = self.name.trim().to_owned();
        if !self.is_typing() {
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
        match self.creator.draft.build() {
            Ok(habitat) => {
                self.screen = Screen::Creator;
                vec![Effect::SaveHabitat(name, habitat)]
            }
            Err(flaw) => {
                self.notice = Some(Notice::Flaw(flaw));
                Vec::new()
            }
        }
    }

    /// Carries out `action` and says what else has to happen.
    pub(crate) fn apply(&mut self, action: UiAction) -> Vec<Effect> {
        self.notice = None;
        match action {
            UiAction::Open(screen) => self.open(screen),
            UiAction::Adjust(field, step) => {
                self.form.adjust(field, step, self.customs.len());
                Vec::new()
            }
            UiAction::Start => {
                self.screen = Screen::Lab;
                vec![Effect::Start(self.form.config(&self.customs))]
            }
            UiAction::Load(index) => self
                .saves
                .get(index)
                .map_or_else(Vec::new, |(path, _)| vec![Effect::Load(path.clone())]),
            UiAction::SwitchLocale => {
                self.locale = self.locale.next();
                vec![Effect::SaveSettings]
            }
            UiAction::Quit => vec![Effect::Quit],
            UiAction::Cancel => self.cancel(),
            UiAction::Confirm => self.confirm(),
            UiAction::Type(character) => {
                if self.is_typing()
                    && !character.is_control()
                    && self.name.chars().count() < MAX_NAME_LENGTH
                {
                    self.name.push(character);
                }
                Vec::new()
            }
            UiAction::Erase => {
                if self.is_typing() {
                    self.name.pop();
                }
                Vec::new()
            }
            UiAction::Tool(tool) => {
                self.creator.tool = tool;
                Vec::new()
            }
            UiAction::ClearDraft => {
                self.creator.clear();
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_math::Vec2;

    use super::*;

    fn shell() -> Shell {
        Shell::new(Locale::En, &ExperimentConfig::default())
    }

    fn type_name(shell: &mut Shell, name: &str) {
        for character in name.chars() {
            shell.apply(UiAction::Type(character));
        }
    }

    #[test]
    fn the_game_opens_on_the_main_menu() {
        assert_eq!(shell().screen, Screen::MainMenu, "main menu first");
        assert!(!shell().is_typing(), "no text field there");
    }

    #[test]
    fn starting_runs_the_experiment_the_form_describes() {
        let mut shell = shell();
        assert_eq!(
            shell.apply(UiAction::Open(Screen::Setup)),
            vec![Effect::RefreshLibrary],
            "custom habitats are re-read"
        );
        shell.apply(UiAction::Adjust(Field::Seed, Step::Up));
        let effects = shell.apply(UiAction::Start);
        let expected = ExperimentConfig { seed: 2, ..ExperimentConfig::default() };
        assert_eq!(effects, vec![Effect::Start(expected)], "the adjusted seed is used");
        assert_eq!(shell.screen, Screen::Lab, "and the lab opens");
    }

    #[test]
    fn escape_walks_back_one_screen() {
        let mut shell = shell();
        for (from, to) in [
            (Screen::Setup, Screen::MainMenu),
            (Screen::Load, Screen::MainMenu),
            (Screen::Creator, Screen::MainMenu),
            (Screen::Lab, Screen::Pause),
            (Screen::Pause, Screen::Lab),
            (Screen::SaveDialog, Screen::Pause),
            (Screen::HabitatNameDialog, Screen::Creator),
            (Screen::MainMenu, Screen::MainMenu),
        ] {
            shell.screen = from;
            assert_eq!(
                shell.apply(UiAction::Cancel),
                Vec::new(),
                "escape needs nothing from outside"
            );
            assert_eq!(shell.screen, to, "escape on {from:?}");
        }
    }

    #[test]
    fn leaving_a_paused_experiment_for_the_main_menu_drops_it() {
        let mut shell = shell();
        shell.screen = Screen::Pause;
        assert_eq!(
            shell.apply(UiAction::Open(Screen::MainMenu)),
            vec![Effect::LeaveLab],
            "the lab is dropped"
        );
        shell.screen = Screen::Setup;
        assert_eq!(
            shell.apply(UiAction::Open(Screen::MainMenu)),
            Vec::new(),
            "nothing to drop from the setup"
        );
    }

    #[test]
    fn switching_the_language_is_remembered() {
        let mut shell = shell();
        assert_eq!(
            shell.apply(UiAction::SwitchLocale),
            vec![Effect::SaveSettings],
            "stored right away"
        );
        assert_eq!(shell.locale, Locale::De, "German after one switch");
        shell.apply(UiAction::SwitchLocale);
        assert_eq!(shell.locale, Locale::En, "and back");
    }

    #[test]
    fn saving_needs_a_name_and_returns_to_the_pause_menu() {
        let mut shell = shell();
        shell.screen = Screen::SaveDialog;
        assert_eq!(shell.apply(UiAction::Confirm), Vec::new(), "no name, no save");
        assert_eq!(shell.notice, Some(Notice::NameRequired), "and the reason is shown");
        type_name(&mut shell, "  Wall rux");
        shell.apply(UiAction::Erase);
        shell.apply(UiAction::Type('n'));
        shell.apply(UiAction::Type('\u{7}'));
        assert_eq!(
            shell.apply(UiAction::Confirm),
            vec![Effect::Save("Wall run".to_owned())],
            "trimmed name"
        );
        assert_eq!(shell.screen, Screen::Pause, "back in the pause menu");
    }

    #[test]
    fn names_have_a_maximum_length_and_keys_only_type_in_dialogs() {
        let mut shell = shell();
        type_name(&mut shell, "abc");
        assert_eq!(shell.name, "", "the main menu has no text field");
        shell.screen = Screen::SaveDialog;
        type_name(&mut shell, &"x".repeat(50));
        assert_eq!(shell.name.chars().count(), MAX_NAME_LENGTH, "typing stops at the limit");
    }

    #[test]
    fn loading_asks_for_the_chosen_file() {
        let mut shell = shell();
        let summary = SaveSummary {
            format: 1,
            game_version: "0.1.0".to_owned(),
            name: "A".to_owned(),
            generations: 3,
        };
        shell.saves = vec![(PathBuf::from("/saves/a.json"), summary)];
        assert_eq!(
            shell.apply(UiAction::Load(0)),
            vec![Effect::Load(PathBuf::from("/saves/a.json"))],
            "first save"
        );
        assert_eq!(shell.apply(UiAction::Load(5)), Vec::new(), "no such entry");
    }

    #[test]
    fn a_flawed_habitat_cannot_be_named_or_saved() {
        let mut shell = shell();
        shell.screen = Screen::Creator;
        shell.creator.press(Vec2::new(600.0, 200.0));
        shell.creator.drag_to(Vec2::new(615.0, 600.0));
        shell.creator.release();
        assert_eq!(shell.apply(UiAction::Open(Screen::HabitatNameDialog)), Vec::new(), "refused");
        assert_eq!(shell.screen, Screen::Creator, "still in the creator");
        assert_eq!(
            shell.notice,
            Some(Notice::Flaw(HabitatFlaw::BarrierTooThin)),
            "with the reason"
        );
    }

    #[test]
    fn a_valid_habitat_is_saved_under_its_name() {
        let mut shell = shell();
        shell.screen = Screen::Creator;
        shell.apply(UiAction::Tool(Tool::Impediment));
        shell.creator.press(Vec2::new(500.0, 200.0));
        shell.creator.drag_to(Vec2::new(900.0, 700.0));
        shell.creator.release();
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        assert!(shell.is_typing(), "the name dialog is open");
        type_name(&mut shell, "Bog");
        let effects = shell.apply(UiAction::Confirm);
        let habitat = shell.creator.draft.build().unwrap();
        assert_eq!(
            effects,
            vec![Effect::SaveHabitat("Bog".to_owned(), habitat)],
            "name and geometry"
        );
        assert_eq!(shell.screen, Screen::Creator, "back in the creator");
    }

    #[test]
    fn clearing_the_draft_keeps_the_tool() {
        let mut shell = shell();
        shell.apply(UiAction::Tool(Tool::Erase));
        shell.creator.draft.place(
            domain_habitat::PieceKind::Barrier,
            Vec2::new(600.0, 200.0),
            Vec2::new(700.0, 600.0),
        );
        shell.apply(UiAction::ClearDraft);
        assert_eq!(shell.creator.draft, domain_habitat::HabitatDraft::default(), "blank canvas");
        assert_eq!(shell.creator.tool, Tool::Erase, "same tool");
    }

    #[test]
    fn an_action_clears_the_previous_notice() {
        let mut shell = shell();
        shell.notice = Some(Notice::Saved("x".to_owned()));
        shell.apply(UiAction::Open(Screen::Creator));
        assert_eq!(shell.notice, None, "notices last until the next action");
        assert_eq!(shell.apply(UiAction::Quit), vec![Effect::Quit], "quit asks the app to exit");
    }

    #[test]
    fn every_notice_has_a_text_in_every_language() {
        let notices = [
            Notice::Saved("a".to_owned()),
            Notice::SaveFailed("b".to_owned()),
            Notice::LoadFailed("c".to_owned()),
            Notice::NameRequired,
            Notice::HabitatSaved("d".to_owned()),
            Notice::Flaw(HabitatFlaw::ZonesOverlap),
            Notice::AllSurvived(12),
        ];
        for notice in notices {
            for locale in Locale::ALL {
                assert!(!notice.text(locale).is_empty(), "{notice:?} in {}", locale.code());
            }
        }
        assert_eq!(
            Notice::AllSurvived(12).text(Locale::En),
            "Every Evoly survived generation 12",
            "filled in"
        );
    }
}
