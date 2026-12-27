//! The parts of a page of habitats: the title of each part, with how more of its kind
//! get here, the button that removes the habitat of a card, and a habitat as a
//! question shows it.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::text::LineHeight;
use bevy::ui::widget::NodeImageMode;

use super::cards::habitat_picture;
use super::menu::Clickable;
use super::theme::{EDGE, EMBER, Icon, LIFT, MIST, SHELL};
use super::tooltip::Hint;
use super::widgets::{Kit, column, icon, line, rounded, words};
use crate::shell::{Aside, Card, Picture, UiAction};

/// The widest the words in the box beside a title get.
const HINT_WIDTH: f32 = 460.0;

/// The dashed frame: white, to be tinted. Its corners are 48 px of the picture.
pub(crate) const DROP_FRAME: &str = "ui/drop_frame.png";

/// The dashed frame around a node, in `colour`: drawn at half size, its sides
/// repeated and not stretched, so that the dashes keep their length.
pub(crate) fn dashed(kit: &Kit, colour: Color) -> ImageNode {
    let slicer = TextureSlicer {
        border: BorderRect::all(48.0),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Tile { stretch_value: 0.5 },
        max_corner_scale: 0.5,
    };
    ImageNode {
        color: colour,
        image_mode: NodeImageMode::Sliced(slicer),
        ..ImageNode::new(kit.server.load(DROP_FRAME))
    }
}

/// The title of a part of a page; beside it, in a dashed box, how more get here.
pub(crate) fn section(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    title: &str,
    aside: Option<&Aside>,
) {
    let node = Node {
        width: Val::Percent(100.0),
        min_height: Val::Px(34.0),
        // In a list that scrolls a row gives way: this one keeps its box whole.
        flex_shrink: 0.0,
        margin: UiRect::top(Val::Px(4.0)),
        justify_content: JustifyContent::SpaceBetween,
        ..line(16.0)
    };
    parent.spawn(node).with_children(|row| {
        row.spawn(words(title, kit.fonts.display(22.0), SHELL));
        let Some(aside) = aside else { return };
        let frame = Node {
            min_height: Val::Px(56.0),
            flex_shrink: 0.0,
            padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
            ..line(12.0)
        };
        row.spawn(frame).with_children(|frame| {
            // The dashes lie behind the words: a picture as the box itself would
            // give the box the picture's size.
            let around = Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                ..default()
            };
            frame.spawn((around, dashed(kit, EDGE)));
            let picture = if aside.store { Icon::FromOthers } else { Icon::DropFile };
            frame.spawn(icon(kit, picture, 22.0, MIST));
            // Long sentences in some languages: the text breaks, the box grows.
            let flowing = Node { max_width: Val::Px(HINT_WIDTH), ..default() };
            frame.spawn((words(&aside.text, kit.fonts.text(16.0), MIST), flowing));
        });
    });
}

/// The button on a card that takes its habitat away. It lies on the card and is hit
/// before it: a click here does not open the habitat.
pub(crate) fn remove(parent: &mut ChildSpawnerCommands, kit: &Kit, action: UiAction, name: &str) {
    let node = Node {
        width: Val::Px(44.0),
        height: Val::Px(44.0),
        flex_shrink: 0.0,
        align_self: AlignSelf::FlexEnd,
        justify_content: JustifyContent::Center,
        border_radius: rounded(12.0),
        ..line(0.0)
    };
    let hint = Hint(name.to_owned());
    parent
        .spawn((Clickable::new(action, LIFT, EMBER), node, BackgroundColor(LIFT), hint))
        .with_children(|inside| {
            inside.spawn(icon(kit, Icon::Delete, 24.0, SHELL));
        });
}

/// A habitat as a question about it shows it: its picture, and its name beside it.
pub(crate) fn portrait(parent: &mut ChildSpawnerCommands, kit: &Kit, card: &Card) {
    let Picture::Habitat(habitat) = &card.picture else { return };
    parent.spawn(line(16.0)).with_children(|row| {
        habitat_picture(row, kit, habitat, 168.0);
        row.spawn(column(4.0)).with_children(|said| {
            said.spawn(words(&card.title, kit.fonts.display(19.0), SHELL));
            // When it came to be and was changed, in one line under its name.
            if !card.dates.is_empty() {
                said.spawn(line(14.0)).with_children(|dates| {
                    for (word, day) in &card.dates {
                        dates.spawn(line(5.0)).with_children(|date| {
                            for part in [word, day] {
                                let spaced = LineHeight::Px(21.0);
                                date.spawn((words(part, kit.fonts.text(16.0), MIST), spaced));
                            }
                        });
                    }
                });
            }
        });
    });
}
