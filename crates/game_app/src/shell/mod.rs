//! The shell around the simulation: which screen is open, what the menus hold,
//! and what a click or key press does.
//!
//! Engine-free on purpose (only the `Resource` derive touches Bevy). A click or
//! key becomes a [`UiAction`]; [`Shell::apply`] changes the state and returns
//! the [`Effect`]s (start, save, load, ...) that need the outside world. What a
//! screen shows comes from [`Shell::panel`].

mod action;
mod arrival;
mod awards;
mod code;
mod creator;
mod credits;
mod entry;
mod extinct;
mod fault;
mod field;
mod form;
mod founders;
mod habitats;
mod history;
mod leaving;
mod moves;
mod notice;
mod overlay;
mod overview;
mod panel;
mod prefs;
mod retune;
mod rows;
mod shelf;
mod steps;
mod tour;
mod typing;
mod workbench;

use std::path::PathBuf;

pub(crate) use action::{Copied, Effect, Leaving, Link, Screen, UiAction};
pub(crate) use arrival::Arrived;
pub(crate) use awards::texts as achievement_texts;
use bevy::prelude::Resource;
pub(crate) use creator::{Creator, Standing, Tool};
use domain_experiment::{Change, ExperimentConfig};
use domain_i18n::Locale;
pub(crate) use extinct::ASK_FROM;
pub(crate) use fault::Fault;
pub(crate) use field::{Field, Step, Switch, preset_name};
pub(crate) use form::SetupForm;
pub(crate) use habitats::Carrier;
use infra_persistence::{Career, SaveSummary, SavedHabitat, Settings, Unlocked};
pub(crate) use notice::{Notice, flaw_text};
pub(crate) use overlay::{Film, Outcome, Overlay, PICTURES};
pub(crate) use panel::{Access, Aside, Card, Layout, Panel, Picture, Row};
pub(crate) use prefs::Dial;
pub(crate) use shelf::Doomed;
pub(crate) use tour::{Callout, Target, Tour};
pub(crate) use typing::Editing;

/// Longest name a save or habitat can be given.
const MAX_NAME_LENGTH: usize = 32;
/// The longest description of a habitat: a sentence or two under its picture.
const MAX_DESCRIPTION_LENGTH: usize = 120;

/// What the command line asked for, for this session only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Asked {
    /// A seed: the form keeps it.
    pub(crate) seed: bool,
    /// Everything open, whatever the player has done. Never stored.
    pub(crate) everything: bool,
}

#[derive(Debug, Clone, PartialEq, Resource)]
pub(crate) struct Shell {
    pub(crate) screen: Screen,
    pub(crate) locale: Locale,
    /// Window, interface scale and sound levels; the language is `locale`.
    pub(crate) settings: Settings,
    /// The size of the screen in pixels while the window takes all of it; the display
    /// tells. Not a setting: it is what the screen is set to.
    pub(crate) screen_size: Option<(u32, u32)>,
    pub(crate) form: SetupForm,
    /// Saved custom habitats, as last read from disk.
    pub(crate) customs: Vec<SavedHabitat>,
    /// How habitats get to others and come from them.
    pub(crate) carrier: Carrier,
    /// Saved experiments, as last read from disk.
    pub(crate) saves: Vec<(PathBuf, SaveSummary)>,
    /// The name being typed in a name dialog.
    pub(crate) name: String,
    pub(crate) notice: Option<Notice>,
    /// The habitat the player is asked about removing.
    pub(crate) doomed: Option<Doomed>,
    /// The habitat a dropped file has just brought, or the one it turned out to be:
    /// its card is marked until the player does something.
    pub(crate) arrived: Option<Arrived>,
    /// What is to be said about a dropped habitat once the creator's question about
    /// its unsaved drawing is answered.
    pub(crate) waiting: Option<Notice>,
    /// Where the player goes once the drawing that was sent to be saved is safe.
    pub(crate) bound: Option<Leaving>,
    /// What the store calls every habitat it brings to this player.
    pub(crate) subscribed: Vec<u64>,
    pub(crate) creator: Creator,
    /// Achievements unlocked so far, over all experiments, with their moments.
    pub(crate) achievements: Unlocked,
    /// What the player did over all experiments, for the achievements that count it.
    pub(crate) career: Career,
    /// Where saves, habitats and settings are stored, for the player to read.
    pub(crate) folder: String,
    /// The value of the setup form that is being typed, if one is.
    pub(crate) editing: Option<Editing>,
    /// The keys go into the description of the habitat being saved, not into its name.
    pub(crate) describing: bool,
    /// What the running experiment was started with.
    pub(crate) running: Option<ExperimentConfig>,
    /// Whether the list of languages is open.
    pub(crate) languages_open: bool,
    /// What the command line asked for.
    pub(crate) asked: Asked,
    /// The language of the operating system, if the game has it.
    pub(crate) system: Option<Locale>,
    /// The tour being told, if one is: the callouts that explain a step.
    /// The saved experiment whose Evolies found the next one; none means random ones.
    pub(crate) founders: Option<PathBuf>,
    /// The saved experiment the question after an extinction offers.
    offered: Option<PathBuf>,
    /// Whether "Always, without asking" is ticked in that question.
    unasked: bool,
    /// What the player did to the experiment on screen, as the experiment keeps it.
    pub(crate) history: Vec<Change>,
    /// Whose Evolies found the experiment on screen again after an extinction, if it
    /// has chosen founders: the name of the saved experiment (empty where it has none).
    pub(crate) founded: Option<String>,
    pub(crate) tour: Option<Tour>,
    /// The generation at which the last tour began: the next one waits for another.
    told_at: Option<u32>,
}

impl Shell {
    pub(crate) fn new(locale: Locale, config: &ExperimentConfig) -> Self {
        Self {
            screen: Screen::MainMenu,
            locale,
            settings: Settings::default(),
            screen_size: None,
            form: SetupForm::from_config(config),
            customs: Vec::new(),
            carrier: Carrier::Files,
            saves: Vec::new(),
            name: String::new(),
            notice: None,
            doomed: None,
            arrived: None,
            waiting: None,
            bound: None,
            subscribed: Vec::new(),
            creator: Creator::default(),
            achievements: Unlocked::new(),
            career: Career::default(),
            folder: String::new(),
            editing: None,
            describing: false,
            running: None,
            languages_open: false,
            asked: Asked::default(),
            system: None,
            founders: None,
            offered: None,
            unasked: false,
            history: Vec::new(),
            founded: None,
            tour: None,
            told_at: None,
        }
    }

    /// A shell with everything open, as for a player who has been through the opening.
    #[cfg(test)]
    pub(crate) fn unlocked(locale: Locale, config: &ExperimentConfig) -> Self {
        Self { asked: Asked { seed: false, everything: true }, ..Self::new(locale, config) }
    }

    /// Carries out `action` and says what else has to happen.
    pub(crate) fn apply(&mut self, action: UiAction) -> Vec<Effect> {
        self.notice = None;
        self.arrived = None;
        // Whatever is done next, a value being typed is taken over first - or refused.
        let goes_on = matches!(
            action,
            UiAction::Type(_) | UiAction::Erase | UiAction::Confirm | UiAction::Cancel
        );
        if !goes_on && !matches!(action, UiAction::Sized(..)) && !self.commit() {
            return Vec::new();
        }
        match action {
            UiAction::Open(screen) => self.open(screen),
            UiAction::Adjust(..)
            | UiAction::Edit(_)
            | UiAction::EditCode
            | UiAction::Describe
            | UiAction::NameIt
            | UiAction::Reseed
            | UiAction::Toggle(_)
            | UiAction::Copy(_)
            | UiAction::Start
            | UiAction::PickHabitat(_) => self.setup_action(action),
            UiAction::Type(_) | UiAction::Erase => {
                self.text_action(action);
                Vec::new()
            }
            UiAction::Load(index) => self
                .saves
                .get(index)
                .map_or_else(Vec::new, |(path, _)| vec![Effect::Load(path.clone())]),
            UiAction::LoadHabitat(index) => {
                self.load_habitat(index);
                Vec::new()
            }
            UiAction::Languages => {
                self.languages_open = !self.languages_open;
                Vec::new()
            }
            UiAction::Locale(locale) => {
                self.languages_open = false;
                // A language picked is a language chosen, also the one the system set.
                let chosen = std::mem::take(&mut self.settings.language_from_system);
                if self.locale == locale && !chosen {
                    return Vec::new();
                }
                self.locale = locale;
                vec![Effect::SaveSettings]
            }
            UiAction::LocaleOfSystem => {
                self.languages_open = false;
                if self.settings.language_from_system {
                    return Vec::new();
                }
                // Back to what the operating system speaks: English where the game lacks it.
                self.settings.language_from_system = true;
                self.locale = self.system.unwrap_or_default();
                vec![Effect::SaveSettings]
            }
            UiAction::Display(_)
            | UiAction::Resolution(_)
            | UiAction::Sized(..)
            | UiAction::Dial(..)
            | UiAction::Mute(_)
            | UiAction::OpenEverything => self.adjust_settings(action),
            UiAction::CalloutNext => self.next_stop(),
            UiAction::Founders(index) => self.choose_founders(index),
            UiAction::MoveTo(index) => self.move_to(index),
            UiAction::Recolonise(saved) => self.recolonise(saved),
            UiAction::Unasked => self.toggle_unasked(),
            UiAction::Retune => self.retune(),
            UiAction::RefoundFrom(index) => self.refound_from(index),
            UiAction::RefoundRandom => self.refound_random(),
            UiAction::NextHabitat => self.move_on(),
            UiAction::Restart => self.restart(),
            UiAction::Quit => vec![Effect::Quit],
            UiAction::OpenLink(link) => vec![Effect::OpenLink(link.address())],
            UiAction::Cancel => self.cancel(),
            UiAction::Confirm => self.confirm(),
            UiAction::Tool(_)
            | UiAction::ClearDraft
            | UiAction::Undo
            | UiAction::Redo
            | UiAction::Discard
            | UiAction::SaveAnd
            | UiAction::ShareHabitat => self.at_the_workbench(action),
            UiAction::AskDelete(place) => {
                self.ask_delete(place);
                Vec::new()
            }
            UiAction::DeleteHabitat => self.delete(),
            UiAction::CloseNotice => {
                self.close_notice();
                Vec::new()
            }
            UiAction::ResetAchievements => {
                self.achievements.clear();
                self.career = Career::default();
                self.screen = Screen::Achievements;
                self.notice = Some(Notice::AchievementsReset);
                vec![Effect::ResetAchievements]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_achievements::AchievementId;
    use domain_habitat::{HabitatFlaw, HabitatId};
    use domain_math::Vec2;

    use super::*;

    fn shell() -> Shell {
        Shell::unlocked(Locale::En, &ExperimentConfig::default())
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
            vec![Effect::RefreshLibrary, Effect::NewSeed],
            "custom habitats are re-read, and the experiment gets a seed of its own"
        );
        shell.apply(UiAction::Adjust(Field::Lifespan, Step::Up));
        let effects = shell.apply(UiAction::Start);
        let expected = ExperimentConfig { lifespan_seconds: 25, ..ExperimentConfig::default() };
        assert_eq!(effects, vec![Effect::Start(expected)], "the adjusted lifespan is used");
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
            (Screen::HabitatList, Screen::Creator),
            (Screen::Achievements, Screen::MainMenu),
            (Screen::AchievementsReset, Screen::Achievements),
            (Screen::HabitatPicker, Screen::Setup),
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
        shell.screen = Screen::Settings;
        assert_eq!(shell.apply(UiAction::Languages), Vec::new(), "opening the list stores nothing");
        assert!(shell.languages_open, "the list is open");
        assert_eq!(
            shell.apply(UiAction::Locale(Locale::Uk)),
            vec![Effect::SaveSettings],
            "stored right away"
        );
        assert_eq!(shell.locale, Locale::Uk, "the chosen language");
        assert!(!shell.settings.language_from_system, "chosen, no longer the system's");
        assert!(!shell.languages_open, "and the list is closed again");
        shell.apply(UiAction::Languages);
        assert_eq!(shell.apply(UiAction::Locale(Locale::Uk)), Vec::new(), "the same: nothing new");
        shell.apply(UiAction::Languages);
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Settings, "Escape first closes the list");
        assert!(!shell.languages_open, "which is closed now");
        shell.apply(UiAction::Languages);
        shell.apply(UiAction::Open(Screen::Credits));
        assert!(!shell.languages_open, "leaving the screen closes it too");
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
            bytes: 0,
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
            vec![Effect::SaveHabitat {
                name: "Bog".to_owned(),
                description: String::new(),
                habitat
            }],
            "name and geometry, and nothing written about it"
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
        shell.notice = Some(Notice::Saved("x".to_owned(), 1));
        shell.apply(UiAction::Open(Screen::Creator));
        assert_eq!(shell.notice, None, "notices last until the next action");
        assert_eq!(shell.apply(UiAction::Quit), vec![Effect::Quit], "quit asks the app to exit");
    }

    #[test]
    fn every_notice_has_a_text_in_every_language() {
        let notices = [
            Notice::Saved("a".to_owned(), 1),
            Notice::SaveFailed(Fault::Full),
            Notice::LoadFailed(Fault::Missing),
            Notice::NameRequired,
            Notice::HabitatSaved("d".to_owned()),
            Notice::HabitatShared("e".to_owned(), false),
            Notice::HabitatImported("f".to_owned()),
            Notice::HabitatKnown("g".to_owned()),
            Notice::HabitatPublishing("h".to_owned()),
            Notice::HabitatPublished("i".to_owned()),
            Notice::HabitatTermsOpen("j".to_owned()),
            Notice::HabitatRefused("k".to_owned()),
            Notice::HabitatRenewed("l".to_owned()),
            Notice::Flaw(HabitatFlaw::ZonesOverlap),
            Notice::AllSurvived(12),
            Notice::NameReserved,
            Notice::AchievementsReset,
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

    fn saved(name: &str, id: HabitatId) -> SavedHabitat {
        SavedHabitat {
            format: 1,
            name: name.to_owned(),
            description: String::new(),
            habitat: id.build(),
            mastered: false,
            imported: false,
            item: None,
            created: None,
            updated: None,
        }
    }

    #[test]
    fn a_built_in_habitat_can_be_loaded_but_not_saved_under_its_own_name() {
        let mut shell = shell();
        shell.screen = Screen::Creator;
        assert_eq!(
            shell.apply(UiAction::Open(Screen::HabitatList)),
            vec![Effect::RefreshLibrary],
            "the saved habitats are re-read for the list"
        );
        shell.apply(UiAction::LoadHabitat(2));
        assert_eq!(shell.screen, Screen::Creator, "back on the canvas");
        assert_eq!(
            shell.creator.draft.build(),
            Ok(HabitatId::TheWall.build()),
            "The Wall is on the canvas"
        );
        assert_eq!(shell.creator.name, None, "a built-in habitat lends no name");
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        assert_eq!(shell.name, "", "so the name has to be typed");
        for reserved in ["The Wall", "  the wall ", "Die Mauer", "CHICANE"] {
            shell.name = reserved.to_owned();
            assert_eq!(shell.apply(UiAction::Confirm), Vec::new(), "{reserved:?} is refused");
            assert_eq!(shell.notice, Some(Notice::NameReserved), "with the reason");
            assert_eq!(shell.screen, Screen::HabitatNameDialog, "the dialog stays open");
        }
        shell.name = "The Wall 2".to_owned();
        assert_eq!(
            shell.apply(UiAction::Confirm),
            vec![Effect::SaveHabitat {
                name: "The Wall 2".to_owned(),
                description: String::new(),
                habitat: HabitatId::TheWall.build()
            }],
            "a name of its own is fine"
        );
    }

    #[test]
    fn a_saved_habitat_is_loaded_changed_and_saved_under_its_name_again() {
        let mut shell = shell();
        shell.screen = Screen::HabitatList;
        shell.customs = vec![saved("Bog", HabitatId::TheMire)];
        shell.apply(UiAction::LoadHabitat(HabitatId::ALL.len()));
        assert_eq!(shell.creator.name.as_deref(), Some("Bog"), "its name is remembered");
        assert_eq!(
            shell.creator.draft.build(),
            Ok(HabitatId::TheMire.build()),
            "its geometry is on the canvas"
        );
        shell.apply(UiAction::Tool(Tool::Barrier));
        shell.creator.press(Vec2::new(1000.0, 100.0));
        shell.creator.drag_to(Vec2::new(1100.0, 300.0));
        shell.creator.release();
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        assert_eq!(shell.name, "Bog", "the name is offered again");
        let effects = shell.apply(UiAction::Confirm);
        let changed = shell.creator.draft.build().unwrap();
        assert_ne!(changed, HabitatId::TheMire.build(), "the change is part of it");
        assert_eq!(
            effects,
            vec![Effect::SaveHabitat {
                name: "Bog".to_owned(),
                description: String::new(),
                habitat: changed
            }],
            "saved under the same name, which replaces the file"
        );
    }

    #[test]
    fn loading_a_habitat_that_is_not_listed_changes_nothing() {
        let mut shell = shell();
        shell.screen = Screen::HabitatList;
        let before = shell.clone();
        assert_eq!(shell.apply(UiAction::LoadHabitat(99)), Vec::new(), "nothing to do");
        assert_eq!(shell, before, "still on the list, canvas untouched");
    }

    #[test]
    fn a_new_name_is_remembered_and_reset_empties_the_drawing_only() {
        let mut shell = shell();
        shell.screen = Screen::Creator;
        shell.name = "left over from a saved experiment".to_owned();
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        assert_eq!(shell.name, "", "a new habitat starts without a name");
        type_name(&mut shell, "Plain two");
        shell.apply(UiAction::Confirm);
        assert_eq!(shell.creator.name, None, "not its name before it is saved under it");
        let mut failed = shell.clone();
        failed.habitat_saved(Notice::HabitatNotSaved("Plain two".to_owned(), Fault::Full));
        assert_eq!(failed.creator.name, None, "a name that could not be saved is not its name");
        assert!(
            !failed
                .panel()
                .rows
                .iter()
                .any(|row| matches!(row, Row::Text(text) if text == "Saved")),
            "and nothing calls it saved: {:?}",
            failed.panel().rows
        );
        shell.habitat_saved(Notice::HabitatSaved("Plain two".to_owned()));
        assert_eq!(shell.creator.name.as_deref(), Some("Plain two"), "now it is being edited");
        // Reset is a step of the drawing that can be taken back: what the habitat is
        // called is not part of it.
        shell.apply(UiAction::ClearDraft);
        assert_eq!(shell.creator.name.as_deref(), Some("Plain two"), "reset keeps the name");
        shell.apply(UiAction::LoadHabitat(0));
        assert_eq!(shell.creator.name, None, "a built-in habitat starts a new one");
    }

    #[test]
    fn resetting_achievements_asks_first_and_then_forgets_them_all() {
        let mut shell = shell();
        shell.achievements = Unlocked::from([(AchievementId::Century, None)]);
        shell.career.adapted.insert(7);
        shell.screen = Screen::Achievements;
        assert_eq!(
            shell.apply(UiAction::Open(Screen::AchievementsReset)),
            Vec::new(),
            "asking changes nothing yet"
        );
        assert_eq!(shell.achievements.len(), 1, "still there while the question is open");
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Achievements, "backing out returns to the list");
        assert_eq!(shell.achievements.len(), 1, "and keeps everything");
        shell.apply(UiAction::Open(Screen::AchievementsReset));
        assert_eq!(
            shell.apply(UiAction::ResetAchievements),
            vec![Effect::ResetAchievements],
            "the file has to be emptied as well"
        );
        assert!(shell.achievements.is_empty(), "nothing is unlocked any more");
        assert!(shell.career.adapted.is_empty(), "and what was counted towards them is gone");
        assert_eq!(shell.screen, Screen::Achievements, "back on the list");
        assert_eq!(shell.notice, Some(Notice::AchievementsReset), "and it says so");
    }

    #[test]
    fn choosing_a_picture_sets_the_habitat_of_the_new_experiment() {
        let mut shell = shell();
        shell.apply(UiAction::Open(Screen::Setup));
        assert_eq!(
            shell.apply(UiAction::Open(Screen::HabitatPicker)),
            vec![Effect::RefreshLibrary],
            "saved habitats are re-read for the pictures"
        );
        assert_eq!(shell.screen, Screen::HabitatPicker, "the pictures are open");
        assert_eq!(shell.apply(UiAction::PickHabitat(3)), Vec::new(), "nothing from outside");
        assert_eq!(shell.screen, Screen::Setup, "back in the form");
        let effects = shell.apply(UiAction::Start);
        let Some(Effect::Start(config)) = effects.first() else {
            panic!("expected a start, got {effects:?}");
        };
        assert_eq!(config.habitat.name(), "Chicane", "the fourth habitat was chosen");

        shell.screen = Screen::HabitatPicker;
        shell.apply(UiAction::PickHabitat(99));
        assert_eq!(
            shell.screen,
            Screen::Setup,
            "a picture that is not there still closes the list"
        );
        assert_eq!(shell.form.habitat_index(), 3, "but changes nothing");
    }

    fn described(text: &str) -> Shell {
        let mut shell = shell();
        shell.screen = Screen::Creator;
        shell.creator.load(None, &HabitatId::TheWall.build());
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        type_name(&mut shell, "Gap");
        shell.apply(UiAction::Describe);
        type_name(&mut shell, text);
        shell
    }

    #[test]
    fn a_habitat_is_saved_with_what_its_maker_wrote_about_it() {
        let mut shell = described("  One gap, far south. ");
        assert_eq!(shell.name, "Gap", "the description does not go into the name");
        assert_eq!(shell.apply(UiAction::Confirm), Vec::new(), "Enter first ends the description");
        assert!(!shell.describing, "the keys are the name's again");
        assert_eq!(shell.screen, Screen::HabitatNameDialog, "the dialog is still open");
        assert_eq!(
            shell.apply(UiAction::Confirm),
            vec![Effect::SaveHabitat {
                name: "Gap".to_owned(),
                description: "One gap, far south.".to_owned(),
                habitat: HabitatId::TheWall.build()
            }],
            "the second Enter saves, without the blanks around the text"
        );
    }

    #[test]
    fn a_description_is_erased_given_up_with_escape_and_limited() {
        let mut shell = described("abc");
        shell.apply(UiAction::Erase);
        assert_eq!(shell.creator.description, "ab", "the last character goes");
        assert_eq!(shell.apply(UiAction::Cancel), Vec::new(), "Escape ends the description");
        assert_eq!(shell.screen, Screen::HabitatNameDialog, "not the dialog");
        type_name(&mut shell, "!");
        assert_eq!(shell.name, "Gap!", "the keys are the name's again");
        shell.apply(UiAction::Describe);
        type_name(&mut shell, &"x".repeat(MAX_DESCRIPTION_LENGTH.saturating_mul(2)));
        shell.apply(UiAction::Type('\n'));
        assert_eq!(
            shell.creator.description.chars().count(),
            MAX_DESCRIPTION_LENGTH,
            "typing stops at the limit, and a line break is not text"
        );
    }

    #[test]
    fn only_the_dialog_of_a_habitat_takes_a_description() {
        let mut shell = shell();
        shell.screen = Screen::SaveDialog;
        shell.apply(UiAction::Describe);
        assert!(!shell.describing, "a saved experiment has none");
        let entries = |shown: &Shell| {
            shown.panel().rows.iter().filter(|row| matches!(row, Row::Entry { .. })).count()
        };
        assert_eq!(entries(&shell), 1, "the name's field, and no box for a description");
        let described = described("South");
        assert_eq!(entries(&described), 2, "a habitat has the box as well");
        assert!(
            described.panel().rows.contains(&Row::Entry {
                label: "Description (optional)".to_owned(),
                value: "South".to_owned(),
                edit: UiAction::Describe,
                typing: true,
            }),
            "which shows what is typed"
        );
    }

    #[test]
    fn a_saved_habitat_brings_its_description_and_a_built_in_one_has_none() {
        let mut shell = shell();
        shell.customs = vec![SavedHabitat {
            description: "Slow going".to_owned(),
            ..saved("Bog", HabitatId::TheMire)
        }];
        shell.screen = Screen::HabitatList;
        shell.apply(UiAction::LoadHabitat(HabitatId::ALL.len()));
        assert_eq!(shell.creator.description, "Slow going", "loaded with the habitat");
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        assert!(
            shell.panel().rows.iter().any(
                |row| matches!(row, Row::Entry { value, typing: false, .. } if value == "Slow going")
            ),
            "and shown in the dialog"
        );
        shell.apply(UiAction::Cancel);
        shell.apply(UiAction::LoadHabitat(0));
        assert_eq!(shell.creator.description, "", "a built-in habitat has no text of the player");
        shell.creator.description = "x".to_owned();
        shell.apply(UiAction::ClearDraft);
        assert_eq!(shell.creator.description, "x", "reset empties the drawing, not the text");
        shell.creator.clear();
        assert_eq!(shell.creator.description, "", "a new habitat has none");
    }
}
