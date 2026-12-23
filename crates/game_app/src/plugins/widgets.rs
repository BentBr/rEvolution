//! The pieces every menu is built from: texts, icons, buttons, steppers, cards.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use domain_math::ratio;

use super::menu::Clickable;
use super::theme::{
    ABYSS, EDGE, EMBER, EMBER_BRIGHT, EVOLY, EVOLY_BRIGHT, Fonts, HULL, INK, Icon, KELP, LIFT,
    RADIUS_CARD, RADIUS_CONTROL, SHELL,
};
use super::tooltip::Hint;
use crate::shell::{Screen, Tool, UiAction};

const VALUE_WIDTH: f32 = 118.0;

/// What drawing a menu needs besides its rows.
pub(crate) struct Kit<'a> {
    pub(crate) fonts: &'a Fonts,
    pub(crate) server: &'a AssetServer,
    /// The action whose button is shown as the active one, if any.
    pub(crate) current: Option<UiAction>,
}

/// How much weight a button carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    /// The one main action of a screen.
    Primary,
    /// The current tool: alive now, like the primary action.
    Active,
    /// Removes something for good.
    Danger,
    /// A button on a panel.
    Raised,
    /// A button on the page itself.
    Panel,
    /// An entry without a surface of its own.
    Flat,
}

impl Tone {
    /// Surface at rest, surface under the pointer, and the colour of text and icon.
    pub(crate) const fn colors(self) -> (Color, Color, Color) {
        match self {
            Self::Primary | Self::Active => (EVOLY, EVOLY_BRIGHT, INK),
            Self::Danger => (EMBER, EMBER_BRIGHT, INK),
            Self::Raised => (LIFT, EDGE, SHELL),
            Self::Panel => (HULL, LIFT, SHELL),
            Self::Flat => (Color::NONE, LIFT, SHELL),
        }
    }
}

/// The icon of an action and whether it is the main one of its screen.
pub(crate) const fn look(action: UiAction) -> (Option<Icon>, bool) {
    match action {
        UiAction::Start | UiAction::Open(Screen::Setup | Screen::Lab) => (Some(Icon::Play), true),
        UiAction::Confirm => (Some(Icon::Check), true),
        UiAction::ResetAchievements | UiAction::Open(Screen::AchievementsReset) => {
            (Some(Icon::Reset), false)
        }
        UiAction::Open(Screen::Load | Screen::HabitatList) => (Some(Icon::Open), false),
        UiAction::Open(Screen::Creator) => (Some(Icon::Barrier), false),
        UiAction::Open(Screen::Achievements) => (Some(Icon::Trophy), false),
        UiAction::Open(Screen::Settings) => (Some(Icon::Settings), false),
        UiAction::Open(Screen::Credits) => (Some(Icon::Info), false),
        UiAction::Open(Screen::SaveDialog | Screen::HabitatNameDialog) => (Some(Icon::Save), false),
        UiAction::Open(Screen::MainMenu) => (Some(Icon::Menu), false),
        UiAction::SwitchLocale => (Some(Icon::Language), false),
        UiAction::Quit => (Some(Icon::Quit), false),
        UiAction::Cancel => (Some(Icon::Back), false),
        UiAction::ClearDraft => (Some(Icon::Undo), false),
        UiAction::Tool(tool) => (
            Some(match tool {
                Tool::Nursery => Icon::Nursery,
                Tool::Refuge => Icon::Refuge,
                Tool::Barrier => Icon::Barrier,
                Tool::Impediment => Icon::Impediment,
                Tool::Move => Icon::Move,
                Tool::Erase => Icon::Erase,
            }),
            false,
        ),
        UiAction::Open(_)
        | UiAction::Adjust(..)
        | UiAction::Load(_)
        | UiAction::LoadHabitat(_)
        | UiAction::PickHabitat(_)
        | UiAction::Type(_)
        | UiAction::Display(_)
        | UiAction::Resolution(_)
        | UiAction::Dial(..)
        | UiAction::Mute(_)
        | UiAction::Erase => (None, false),
    }
}

pub(crate) const fn rounded(radius: f32) -> BorderRadius {
    BorderRadius::px(radius, radius, radius, radius)
}

pub(crate) fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(gap), ..default() }
}

pub(crate) fn line(gap: f32) -> Node {
    Node { align_items: AlignItems::Center, column_gap: Val::Px(gap), ..default() }
}

pub(crate) fn words(content: &str, font: TextFont, color: Color) -> impl Bundle + use<> {
    (Text::new(content), font, TextColor(color))
}

pub(crate) fn icon(kit: &Kit, icon: Icon, size: f32, color: Color) -> impl Bundle + use<> {
    let picture = ImageNode { color, ..ImageNode::new(kit.server.load(icon.path())) };
    (Node { width: Val::Px(size), height: Val::Px(size), flex_shrink: 0.0, ..default() }, picture)
}

/// The size and weight of a button; its icon comes from its action.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shape {
    pub(crate) height: f32,
    pub(crate) text: f32,
    pub(crate) tone: Tone,
    /// Whether the content sits in the middle instead of at the west end.
    pub(crate) centered: bool,
    /// Whether the button takes all the room its line has left.
    pub(crate) grow: bool,
}

impl Shape {
    pub(crate) const fn new(height: f32, text: f32, tone: Tone) -> Self {
        Self { height, text, tone, centered: false, grow: false }
    }

    pub(crate) const fn centered(self) -> Self {
        Self { centered: true, ..self }
    }

    pub(crate) const fn grow(self) -> Self {
        Self { grow: true, ..self }
    }
}

/// A chosen entry is marked with brackets in its text; a button shows it by colour.
fn unmarked(caption: &str) -> &str {
    caption.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')).unwrap_or(caption)
}

pub(crate) fn button(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    caption: &str,
    action: UiAction,
    shape: Shape,
) {
    let chosen = kit.current == Some(action);
    let tone = if chosen { Tone::Active } else { shape.tone };
    let caption = if chosen { unmarked(caption) } else { caption };
    let (rest, hover, ink) = tone.colors();
    let strong = matches!(tone, Tone::Primary | Tone::Active | Tone::Danger);
    let node = Node {
        height: Val::Px(shape.height),
        padding: UiRect::horizontal(Val::Px(shape.height / 3.0)),
        flex_grow: if shape.grow { 1.0 } else { 0.0 },
        flex_shrink: 0.0,
        justify_content: if shape.centered {
            JustifyContent::Center
        } else {
            JustifyContent::FlexStart
        },
        border_radius: rounded(if shape.height > 50.0 { RADIUS_CARD } else { RADIUS_CONTROL }),
        ..line(shape.height / 4.0)
    };
    parent.spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest))).with_children(
        |inside| {
            if let (Some(picture), _) = look(action) {
                inside.spawn(icon(kit, picture, shape.text * 1.15, ink));
            }
            let font =
                if strong { kit.fonts.display(shape.text) } else { kit.fonts.medium(shape.text) };
            inside.spawn(words(caption, font, ink));
        },
    );
}

/// A square button that shows a picture only.
pub(crate) fn icon_button(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    picture: Icon,
    action: UiAction,
    (size, tone): (f32, Tone),
) {
    let (rest, hover, ink) = tone.colors();
    let node = Node {
        width: Val::Px(size),
        height: Val::Px(size),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        border_radius: rounded(RADIUS_CONTROL),
        ..line(0.0)
    };
    parent.spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest))).with_children(
        |inside| {
            inside.spawn(icon(kit, picture, size * 0.55, ink));
        },
    );
}

/// A labelled value with "less" and "more" to either side; the line explains itself
/// in a tooltip.
pub(crate) fn stepper(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (label, value, hint): (&str, &str, &str),
    (down, up): (UiAction, UiAction),
) {
    let row = Node { min_height: Val::Px(52.0), ..line(8.0) };
    parent.spawn((row, Hint(hint.to_owned()))).with_children(|row| {
        let name = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() };
        row.spawn(name).with_children(|name| {
            name.spawn(words(label, kit.fonts.text(16.0), SHELL));
        });
        let well = Node { flex_shrink: 0.0, border_radius: rounded(RADIUS_CONTROL), ..line(0.0) };
        row.spawn((well, BackgroundColor(ABYSS))).with_children(|well| {
            icon_button(well, kit, Icon::Minus, down, (38.0, Tone::Raised));
            let shown = Node {
                width: Val::Px(VALUE_WIDTH),
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(Val::Px(4.0)),
                ..default()
            };
            well.spawn(shown).with_children(|shown| {
                shown.spawn((
                    words(value, kit.fonts.strong(16.0), SHELL),
                    TextLayout { justify: Justify::Center, ..default() },
                ));
            });
            icon_button(well, kit, Icon::Plus, up, (38.0, Tone::Raised));
        });
    });
}

/// A bar that is `part` of `whole` full.
pub(crate) fn progress(
    parent: &mut ChildSpawnerCommands,
    (part, whole): (usize, usize),
    (width, height): (f32, f32),
    fill: Color,
) {
    let count = |number: usize| u32::try_from(number).unwrap_or(u32::MAX);
    let share = if whole == 0 { 0.0 } else { ratio(count(part), count(whole)).clamp(0.0, 1.0) };
    let track = Node {
        width: Val::Px(width),
        height: Val::Px(height),
        flex_shrink: 0.0,
        border_radius: rounded(height / 2.0),
        overflow: Overflow::clip(),
        ..default()
    };
    parent.spawn((track, BackgroundColor(HULL))).with_children(|track| {
        let done = Node {
            width: Val::Percent(share * 100.0),
            height: Val::Percent(100.0),
            border_radius: rounded(height / 2.0),
            ..default()
        };
        track.spawn((done, BackgroundColor(fill)));
    });
}

/// The colour that says how a generation went: everyone, some, nobody.
pub(crate) const fn survival_color(survivors: u32, population: u32) -> Color {
    if survivors == 0 {
        EMBER
    } else if survivors >= population {
        KELP
    } else {
        EVOLY
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn the_chosen_tool_is_shown_by_colour_not_by_brackets() {
        assert_eq!(unmarked("[Barrier]"), "Barrier", "the marker of the text is dropped");
        assert_eq!(unmarked("Barrier"), "Barrier", "an unmarked caption stays");
        assert_eq!(unmarked("[half"), "[half", "half a marker is part of the caption");
    }

    #[test]
    fn each_screen_has_one_main_action_and_every_entry_its_icon() {
        assert_eq!(look(UiAction::Start), (Some(Icon::Play), true), "starting is the main action");
        assert_eq!(
            look(UiAction::Open(Screen::Setup)),
            (Some(Icon::Play), true),
            "a new experiment is the main entry of the menu"
        );
        assert_eq!(look(UiAction::Confirm), (Some(Icon::Check), true), "saving under a name");
        assert_eq!(look(UiAction::Cancel), (Some(Icon::Back), false), "back is never the main one");
        assert_eq!(
            look(UiAction::ResetAchievements),
            (Some(Icon::Reset), false),
            "removing something is not what a screen is for"
        );
        assert_eq!(
            look(UiAction::Tool(Tool::Erase)),
            (Some(Icon::Erase), false),
            "a tool shows what it does"
        );
        assert_eq!(look(UiAction::PickHabitat(2)), (None, false), "a card needs no icon");
    }

    #[test]
    fn the_active_and_the_main_button_are_the_only_amber_ones() {
        for tone in [Tone::Primary, Tone::Active] {
            assert_eq!(tone.colors().0, EVOLY, "{tone:?} is alive now");
            assert_eq!(tone.colors().2, INK, "{tone:?} is read in ink");
        }
        for tone in [Tone::Danger, Tone::Raised, Tone::Panel, Tone::Flat] {
            assert_ne!(tone.colors().0, EVOLY, "{tone:?} must not look alive");
        }
        assert_eq!(Tone::Danger.colors().0, EMBER, "loss has its own colour");
    }

    #[test]
    fn survival_is_coloured_by_how_it_went() {
        assert_eq!(survival_color(0, 100), EMBER, "nobody");
        assert_eq!(survival_color(37, 100), EVOLY, "some");
        assert_eq!(survival_color(100, 100), KELP, "everyone");
    }
}
