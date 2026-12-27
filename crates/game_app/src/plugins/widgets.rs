//! The pieces every menu is built from: texts, icons, buttons, steppers, cards.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use domain_math::ratio;

pub(crate) use super::looks::{head, look};
use super::menu::Clickable;
use super::theme::{
    EDGE, EMBER, EMBER_BRIGHT, EVOLY, EVOLY_BRIGHT, Fonts, HULL, INK, Icon, KELP, LIFT, MIST,
    RADIUS_CARD, RADIUS_CONTROL, SHELL,
};
use crate::shell::UiAction;

pub(crate) const VALUE_WIDTH: f32 = 118.0;

/// What drawing a menu needs besides its rows.
pub(crate) struct Kit<'a> {
    pub(crate) fonts: &'a Fonts,
    pub(crate) server: &'a AssetServer,
}

/// How much weight a button carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    /// The one main action of a screen.
    Primary,
    /// What is chosen among its neighbours: the tool in the hand.
    Active,
    /// Removes something for good.
    Danger,
    /// A button on a panel.
    Raised,
    /// A button on the page itself.
    Panel,
    /// An entry without a surface of its own.
    Flat,
    /// A step back or aside: a frame without a surface.
    Outline,
}

impl Tone {
    /// Surface at rest, surface under the pointer, and the colour of text and icon.
    pub(crate) const fn colors(self) -> (Color, Color, Color) {
        match self {
            Self::Primary => (EVOLY, EVOLY_BRIGHT, INK),
            Self::Active => (SHELL, SHELL, INK),
            Self::Danger => (EMBER, EMBER_BRIGHT, INK),
            Self::Raised => (LIFT, EDGE, SHELL),
            Self::Panel => (HULL, LIFT, SHELL),
            Self::Flat | Self::Outline => (Color::NONE, LIFT, SHELL),
        }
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

pub(crate) fn button(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    caption: &str,
    action: UiAction,
    shape: Shape,
) {
    let tone = shape.tone;
    let (rest, hover, ink) = tone.colors();
    let strong = matches!(tone, Tone::Primary | Tone::Active | Tone::Danger);
    let framed = tone == Tone::Outline;
    let node = Node {
        height: Val::Px(shape.height),
        border: UiRect::all(Val::Px(if framed { 2.0 } else { 0.0 })),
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
    let frame = BorderColor::all(if framed { EDGE } else { Color::NONE });
    parent
        .spawn((Clickable::new(action, rest, hover), node, BackgroundColor(rest), frame))
        .with_children(|inside| {
            if let (Some(picture), _) = look(action) {
                inside.spawn(icon(kit, picture, shape.text * 1.15, ink));
            }
            let font =
                if strong { kit.fonts.display(shape.text) } else { kit.fonts.medium(shape.text) };
            inside.spawn(words(caption, font, ink));
        });
}

/// A button that cannot be pressed right now: there, with its picture, but dim and
/// without an answer to the pointer.
pub(crate) fn idle(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    caption: &str,
    action: UiAction,
    shape: Shape,
) {
    let node = Node {
        height: Val::Px(shape.height),
        padding: UiRect::horizontal(Val::Px(shape.height / 3.0)),
        flex_shrink: 0.0,
        border_radius: rounded(RADIUS_CONTROL),
        ..line(shape.height / 4.0)
    };
    parent.spawn((node, BackgroundColor(HULL))).with_children(|inside| {
        if let (Some(picture), _) = look(action) {
            inside.spawn(icon(kit, picture, shape.text * 1.15, MIST));
        }
        inside.spawn(words(caption, kit.fonts.medium(shape.text), MIST));
    });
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
    fn the_main_button_is_the_only_amber_one_and_what_is_chosen_is_light() {
        assert_eq!(Tone::Primary.colors().0, EVOLY, "what the screen is for is alive now");
        assert_eq!(Tone::Primary.colors().2, INK, "and read in ink");
        assert_eq!(Tone::Active.colors(), (SHELL, SHELL, INK), "chosen is light, not amber");
        let others =
            [Tone::Active, Tone::Danger, Tone::Raised, Tone::Panel, Tone::Flat, Tone::Outline];
        for tone in others {
            assert_ne!(tone.colors().0, EVOLY, "{tone:?} must not look alive");
        }
        assert_eq!(Tone::Outline.colors().0, Color::NONE, "a step back has no surface");
        assert_eq!(Tone::Danger.colors().0, EMBER, "loss has its own colour");
    }

    #[test]
    fn survival_is_coloured_by_how_it_went() {
        assert_eq!(survival_color(0, 100), EMBER, "nobody");
        assert_eq!(survival_color(37, 100), EVOLY, "some");
        assert_eq!(survival_color(100, 100), KELP, "everyone");
    }
}
