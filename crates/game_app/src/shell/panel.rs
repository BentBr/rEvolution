//! What a screen is made of: rows the UI draws without knowing what they mean.

use domain_achievements::AchievementId;
use domain_habitat::{Habitat, Level};
use domain_i18n::Locale;

use super::UiAction;
use super::prefs::Dial;

/// The picture on a card.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Picture {
    None,
    /// A habitat drawn small from its own rectangles.
    Habitat(Box<Habitat>),
    /// The badge of an achievement; `None` is the padlock of a locked one.
    Badge(Option<AchievementId>),
}

/// Whether a built-in habitat can be chosen by this player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    /// A habitat of the level below has to be mastered first.
    Locked,
    Open,
    /// A full population got home completely here.
    Mastered,
}

/// A picture with a title and a few lines. Cards that follow each other are laid out
/// side by side.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Card {
    pub(crate) picture: Picture,
    pub(crate) title: String,
    pub(crate) lines: Vec<String>,
    /// What a click on the card does, if anything.
    pub(crate) action: Option<UiAction>,
    /// Whether this is the one currently chosen.
    pub(crate) chosen: bool,
    /// For a habitat in the picker: how hard it is (a built-in one) and how the player
    /// stands with it.
    pub(crate) standing: Option<(Option<Level>, Access)>,
    /// Whether what it shows has just come in: it is marked for a moment.
    pub(crate) fresh: bool,
    /// When a habitat of the player's own came to be and was last changed: a word and
    /// a day each, at the foot of the card. None for a built-in one or a file without.
    pub(crate) dates: Vec<(String, String)>,
    /// A button on the card that takes what it shows away: what it does and what it
    /// is called.
    pub(crate) remove: Option<(UiAction, String)>,
}

/// What stands beside the title of a part of a page: how more of its kind get here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Aside {
    /// Whether they come from the store by themselves, not as files dropped here.
    pub(crate) store: bool,
    pub(crate) text: String,
}

/// What a line about the running experiment is about: it gives the line its picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Habitat,
    Settings,
    FoundersRandom,
    FoundersSaved,
    Preserved,
    Nature,
}

/// Something that is so and cannot change: its name, what it stands at, and - where
/// there is one - a button of its own with what that is called.
pub(crate) type Fact = (String, String, Option<(String, UiAction)>);

/// One line of a menu.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Row {
    Title(String),
    Text(String),
    /// A line that says something failed or was not taken.
    Warning(String),
    /// A thin line between two things that do not belong together.
    Rule,
    /// The heading of the rows that follow.
    Group(String),
    /// The title of a part of a page of cards.
    Section {
        title: String,
        aside: Option<Aside>,
    },
    Button(String, UiAction),
    /// A labelled value with a button to either side.
    Stepper {
        label: String,
        value: String,
        /// "Less"; a line without it has one button only.
        down: Option<UiAction>,
        up: UiAction,
        /// What the tooltip says about this line.
        hint: String,
        /// What a click on the value does: start typing it, where it can be typed.
        edit: Option<UiAction>,
        /// Whether the value is being typed right now.
        typing: bool,
        /// Whether what was typed was not taken: it is shown as wrong.
        refused: bool,
        /// What it was before it was changed here, in words: "was 10".
        was: Option<String>,
    },
    /// Something that is on or off; a click switches it over.
    Check {
        label: String,
        on: bool,
        action: UiAction,
        hint: String,
        /// What its value was before it was switched off here, in words.
        was: Option<String>,
    },
    /// A box to type or paste a text into. `value` is what was typed so far, or what
    /// the box is for while it is empty.
    Entry {
        label: String,
        value: String,
        edit: UiAction,
        typing: bool,
    },
    /// Names and what they stand at, to read: side by side, two in a line.
    Facts(Vec<(String, String)>),
    /// The language in use; a click opens the list of all of them.
    Languages {
        label: String,
        chosen: Locale,
        open: bool,
        /// The entry of the list that follows the operating system, and whether the
        /// game does so right now: then it stands behind the name of the language too.
        system: (String, Option<String>),
    },
    Card(Card),
    /// A labelled choice of one among a few, all of them visible.
    Choice {
        label: String,
        options: Vec<(String, UiAction)>,
        chosen: Option<usize>,
    },
    /// A labelled value on a track, from its smallest (`share` 0) to its largest (1).
    Slider {
        label: String,
        dial: Dial,
        share: f32,
        value: String,
        /// Whether it is silenced; `None` for something that makes no sound.
        muted: Option<bool>,
    },
    /// How much of something is done: `part` of `whole`.
    Progress {
        part: usize,
        whole: usize,
    },
    /// What is open: a small label and, below it, the name.
    Named {
        label: String,
        name: String,
    },
    /// Whether what is open is on disk as it is: said in words, with a picture.
    State {
        saved: bool,
        text: String,
    },
    /// A tool to choose; `chosen` is the one in the hand.
    Tool {
        caption: String,
        action: UiAction,
        chosen: bool,
    },
    /// Buttons side by side that show a picture only: the name of each (its tooltip),
    /// what it does, and whether it can be pressed right now.
    Icons(Vec<(String, UiAction, bool)>),
    /// One button that shows a picture only: its name (its tooltip) and what it does.
    Pictured(String, UiAction),
    /// A button that cannot be pressed right now. Its action is what it would do, and
    /// gives it its picture.
    Idle(String, UiAction),
    /// What the thing in the hand does: its picture (from `action`), its name, a sentence.
    Hint {
        action: UiAction,
        name: String,
        text: String,
    },
    /// Whether what is being made can be used, and if not, why.
    Verdict {
        usable: bool,
        text: String,
    },
    /// Something of the running experiment that can change, and how it is now: a
    /// click leads to where it is changed. With a habitat, its picture stands for it.
    Link {
        picture: Option<Box<Habitat>>,
        sign: Sign,
        title: String,
        text: String,
        action: UiAction,
    },
    /// What of an experiment cannot change, to read: a heading, then names and values;
    /// a value may have a button of its own, with what that is called.
    Fixed(String, Vec<Fact>),
    /// The picture of a habitat, large.
    View(Box<Habitat>),
    /// What follows stands in the next column.
    Turn,
    /// One thing that was done to the experiment, and in which generation.
    Change {
        generation: String,
        sign: Sign,
        text: String,
    },
    /// What a page says about itself at its foot: what will happen, or what just did.
    Status(String),
}

/// How the rows of a screen are arranged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Layout {
    /// A card in the middle of the window, over whatever lies behind it.
    #[default]
    Dialog,
    /// The entries on the west side, the pool with its Evolies beside them.
    Main,
    /// A whole page: the title on top, cards and lists below.
    Page,
    /// The chosen habitat on the west side, every setting on the east side.
    Setup,
    /// The creator: files along the top, tools on the west side, the hint and the
    /// verdict along the bottom; the habitat has the rest.
    Workbench,
    /// The pause menu: the game on the west side, what can change of the experiment
    /// on the east side.
    Pause,
    /// The settings of the running experiment: a bar on top, the habitat and what is
    /// fixed on the west side, every value on the east side, a bar at the foot. A
    /// stepper right after a check box is that box's value and stands in its line.
    Tuning,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Panel {
    pub(crate) layout: Layout,
    pub(crate) rows: Vec<Row>,
}
