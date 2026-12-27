//! What the player can do, where that leads, and what it asks of the outside world.

use std::path::PathBuf;

use domain_experiment::{ExperimentConfig, HabitatChoice};
use domain_habitat::Habitat;
use domain_i18n::Locale;
use infra_persistence::DisplayMode;

use super::{Dial, Field, Step, Switch, Tool};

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
    /// The habitats that can be put on the creator's canvas.
    HabitatList,
    /// Asks whether the creator's unsaved drawing is saved before the player goes on.
    Unsaved(Leaving),
    /// Asks whether one of the player's habitats should really be removed.
    DeleteHabitat,
    /// Every habitat with a small picture, to choose one for the new experiment.
    HabitatPicker,
    /// Random founders or every saved experiment, to choose who founds the new one.
    FoundersPicker,
    /// Every habitat, to move the running experiment's population to another one.
    HabitatChange,
    /// The question after an extinction: who founds the habitat anew.
    Extinct,
    /// Every saved experiment, to let its Evolies take over the running one.
    Refound,
    Achievements,
    /// Asks whether every unlocked achievement should really be removed.
    AchievementsReset,
    Settings,
    /// Who and what the game is made of, and its licence.
    Credits,
    /// The settings of the running experiment: to read, and to change what can change.
    ExperimentSettings,
    /// Asks whether changed settings are applied before their page is left.
    Staged(Onward),
    /// Asks whether the experiment is saved before generations are lost.
    Lose(Going),
}

/// Where the player was going when the settings page had changes that were not applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Onward {
    /// Back to where the page was opened from.
    Back,
    /// To the habitats, to move the experiment.
    Habitat,
    /// To the founders.
    Founders,
}

/// What the player was about to do with an experiment that has generations not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Going {
    Restart,
    /// Out of it, to the main menu.
    Menu,
}

/// Where the player was going when the creator's drawing had unsaved changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Leaving {
    /// Out of the creator.
    Back,
    /// To the list of habitats, to open another one.
    Load,
    /// To the habitat of a file that was dropped on the creator.
    Drop,
}

/// Something the player did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiAction {
    Open(Screen),
    Adjust(Field, Step),
    /// Type the value of this line of the setup form instead of stepping to it.
    Edit(Field),
    /// Paste or type a settings code into the setup form.
    EditCode,
    /// Type what a habitat of one's own is about, instead of its name.
    Describe,
    /// Type the name again, after what the habitat is about.
    NameIt,
    /// Give the setup form another random seed.
    Reseed,
    /// Switch something of the setup form on or off.
    Toggle(Switch),
    /// Put something of the running experiment on the clipboard.
    Copy(Copied),
    Start,
    Load(usize),
    /// Put a habitat on the creator's canvas: built-in ones first, then the saved ones.
    LoadHabitat(usize),
    /// Choose habitat number n of the picker for the new experiment.
    PickHabitat(usize),
    /// Open or close the list of languages.
    Languages,
    Locale(Locale),
    /// Speak the language of the operating system again.
    LocaleOfSystem,
    /// The controls of the settings screen.
    Display(DisplayMode),
    /// One of the offered window sizes, by its place in the list.
    Resolution(usize),
    /// The window was given this size by hand, in logical pixels.
    Sized(u32, u32),
    Dial(Dial, u8),
    Mute(Dial),
    /// Switch the step-by-step opening of the game off, or on again.
    OpenEverything,
    /// The button of a callout: its next stop, or its end.
    CalloutNext,
    /// Who founds the new experiment: a saved one by its place in the list, or random.
    Founders(Option<usize>),
    /// Move the running experiment to the habitat at this place of the list.
    MoveTo(usize),
    /// After an extinction: the Evolies of the saved experiment (`true`) or random ones.
    Recolonise(bool),
    /// Tick or clear "Always, without asking".
    Unasked,
    /// Apply the changed settings to the running experiment.
    Retune,
    /// Give up the changes to the settings that are not applied yet.
    Unstage,
    /// Show what was done to the experiment (`true`) or its settings.
    History(bool),
    /// Go on without saving the experiment: its unsaved generations are lost.
    Abandon,
    /// Tick or clear "Never ask again".
    Never,
    /// Switch the question before unsaved generations are lost on or off.
    AskUnsaved,
    /// Let the Evolies of the saved experiment at this place of the list take over.
    RefoundFrom(usize),
    /// Random founders after an extinction of the running experiment again.
    RefoundRandom,
    /// Leave the mastered habitat of the running experiment for the setup of the next
    /// one that is not mastered yet.
    NextHabitat,
    /// Start the experiment on screen anew: the same settings, the same seed.
    Restart,
    Quit,
    /// Show one of the addresses of the credits page in the browser.
    OpenLink(Link),
    /// Escape, or a "Back" button.
    Cancel,
    /// Enter, or a "Save" button in a name dialog.
    Confirm,
    Type(char),
    Erase,
    Tool(Tool),
    /// Empty the creator's drawing.
    ClearDraft,
    /// Take the last finished action of the drawing back, or do it again.
    Undo,
    Redo,
    /// Go on without saving the creator's drawing: what was changed is given up.
    Discard,
    /// Save the creator's drawing, then go on.
    SaveAnd,
    /// Put the saved habitat on the creator's canvas out for others, with its picture.
    ShareHabitat,
    /// Ask whether the saved habitat at this place among the player's own is removed.
    AskDelete(usize),
    /// Remove the habitat that was asked about.
    DeleteHabitat,
    /// Put away what the overlay says.
    CloseNotice,
    /// Remove every unlocked achievement (asked for on the confirmation screen).
    ResetAchievements,
}

/// An address the credits page leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Link {
    /// Where the game's source is.
    Repository,
    /// The full text of the licence.
    Licence,
    /// Every credit with its link and licence.
    Credits,
    /// Who made the game.
    Maker,
}

impl Link {
    pub(crate) const fn address(self) -> &'static str {
        match self {
            Self::Repository => "https://github.com/BentBr/rEvolution",
            Self::Licence => "https://github.com/BentBr/rEvolution/blob/main/LICENSE",
            Self::Credits => "https://github.com/BentBr/rEvolution/blob/main/CREDITS.md",
            Self::Maker => "https://slothlike.eu",
        }
    }
}

/// What of a running experiment can be copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Copied {
    Seed,
    /// Every setting, as a code the setup form takes.
    Settings,
}

/// Something the outside world has to do after an action.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Effect {
    Start(ExperimentConfig),
    /// Start an experiment founded by the population of this saved one.
    Found(ExperimentConfig, PathBuf),
    /// The running experiment lives in this habitat from the next generation on.
    MoveTo(HabitatChoice),
    /// The Evolies of this saved experiment found the habitat on screen anew.
    Refound(PathBuf),
    /// From the next generation on the Evolies of this saved experiment live there.
    Resettle(PathBuf),
    /// Random founders found the habitat on screen after an extinction again.
    Unfound,
    /// Random founders after every extinction of the experiment on screen, unasked.
    AskNoMore,
    /// The running experiment goes on under these settings from the next generation on.
    Retune(ExperimentConfig),
    Load(PathBuf),
    Save(String),
    SaveHabitat {
        name: String,
        description: String,
        habitat: Habitat,
    },
    /// Put this saved habitat and its picture into the folder for sharing, and show it.
    ShareHabitat(String),
    /// Remove this saved habitat for good.
    DeleteHabitat(String),
    /// End the subscription to `item` at the store, and remove the habitat of this
    /// name once the store has said that it is ended.
    Unsubscribe {
        name: String,
        item: u64,
    },
    SaveSettings,
    /// Store what the career has noted.
    SaveCareer,
    /// Forget every unlocked achievement, on disk as well.
    ResetAchievements,
    /// Give the setup form a random seed.
    NewSeed,
    /// Put this text on the clipboard.
    Copy(String),
    /// Show this address in the browser.
    OpenLink(&'static str),
    /// Re-read the saved experiments and custom habitats from disk.
    RefreshLibrary,
    /// Drop the running experiment.
    LeaveLab,
    Quit,
}
