//! What the player can do, where that leads, and what it asks of the outside world.

use std::path::PathBuf;

use domain_experiment::ExperimentConfig;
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
    /// Every habitat with a small picture, to choose one for the new experiment.
    HabitatPicker,
    Achievements,
    /// Asks whether every unlocked achievement should really be removed.
    AchievementsReset,
    Settings,
    /// Who and what the game is made of, and its licence.
    Credits,
    /// The settings the running experiment was started with, to read.
    ExperimentSettings,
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
    ClearDraft,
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
    Load(PathBuf),
    Save(String),
    SaveHabitat {
        name: String,
        description: String,
        habitat: Habitat,
    },
    SaveSettings,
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
