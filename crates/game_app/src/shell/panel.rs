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
}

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
    },
    /// Something that is on or off; a click switches it over.
    Check {
        label: String,
        on: bool,
        action: UiAction,
        hint: String,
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
    /// Buttons side by side along the top edge, texts below them.
    TopBar,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Panel {
    pub(crate) layout: Layout,
    pub(crate) rows: Vec<Row>,
}
