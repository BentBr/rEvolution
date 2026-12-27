//! What a file over the window and on it looks like: the shade, the dashed frame, the
//! plate with its film, and the habitat on its way to its place.

use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};
use domain_habitat::Habitat;

use super::cards::habitat_picture;
use super::dropping::{Scene, verdict};
use super::menu::Solid;
use super::overlay::film_path;
use super::shelf::dashed;
use super::theme::{DESIGN_HEIGHT, DESIGN_WIDTH, EVOLY, HULL, MIST, SHELL};
use super::widgets::{Kit, column, rounded, words};
use super::workbench::{BOTTOM, RAIL, TOP};
use crate::shell::{Screen, Shell};

/// The shade over everything while a file hangs over the window.
const SHADE: Color = Color::srgba(0.020, 0.071, 0.086, 0.72);
const HOVER_FILM: &str = "ui/overlay_hover.png";
const PLATE_WIDTH: f32 = 440.0;
const FILM_SIZE: f32 = 128.0;

/// The width of a page's content, and of one habitat card on it.
const PAGE: f32 = 1184.0;
const CARD: f32 = 277.5;
/// How far below the top of the window the first card of a list is.
const FIRST_CARD: f32 = 136.0;

/// The room the interface is laid out in: the window, measured in the interface's own
/// pixels. A window of the designed shape at 100 % is 1280 x 720; a smaller interface
/// scale makes the room larger, a larger one smaller.
pub(crate) fn room(window: Vec2, scale: f32) -> Vec2 {
    if scale > 0.0 {
        Vec2::new(window.x / scale, window.y / scale)
    } else {
        Vec2::new(DESIGN_WIDTH, DESIGN_HEIGHT)
    }
}

/// Where the flying habitat lands in a `room`: west edge, top edge, width. On the list
/// it is the first card of the player's habitats - the page stands in the middle of the
/// room -, in the creator the canvas, in the middle of what the three panels leave.
pub(crate) fn landing(screen: Screen, room: Vec2) -> (f32, f32, f32) {
    if screen == Screen::Creator {
        let free = Vec2::new(room.x - RAIL, room.y - TOP - BOTTOM);
        let width = free.x.min(free.y * 16.0 / 9.0).max(0.0);
        let height = width * 9.0 / 16.0;
        (RAIL + (free.x - width) / 2.0, TOP + (free.y - height) / 2.0, width)
    } else {
        (((room.x - PAGE) / 2.0).max(0.0), FIRST_CARD, CARD)
    }
}

/// How far from its landing place the habitat starts, so that it starts in the middle
/// of the `room`, where the plate was: the way from the centre of where it lands.
pub(crate) fn way(room: Vec2, (left, top, width): (f32, f32, f32), height: f32) -> Vec2 {
    Vec2::new(room.x / 2.0 - (left + width / 2.0), room.y / 2.0 - (top + height / 2.0))
}

#[derive(Debug, Component)]
pub(crate) struct DropStage;

/// A film on the plate: it goes round and round, or plays once.
#[derive(Debug, Component)]
pub(crate) struct Spool {
    pub(crate) age: f32,
    pub(crate) loops: bool,
}

/// The habitat on its way.
#[derive(Debug, Component)]
pub(crate) struct Flyer {
    /// Where it starts, relative to where it lands, and how small.
    pub(crate) from: Vec2,
    pub(crate) small: f32,
}

fn plate(rim: Color) -> impl Bundle + use<> {
    let node = Node {
        width: Val::Px(PLATE_WIDTH),
        min_height: Val::Px(200.0),
        padding: UiRect::all(Val::Px(24.0)),
        border: UiRect::all(Val::Px(3.0)),
        border_radius: rounded(20.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..column(10.0)
    };
    (node, BackgroundColor(HULL), BorderColor::all(rim))
}

fn spool(
    kit: &Kit,
    path: &'static str,
    layout: Handle<TextureAtlasLayout>,
    loops: bool,
) -> impl Bundle + use<> {
    let node = Node {
        width: Val::Px(FILM_SIZE),
        height: Val::Px(FILM_SIZE),
        flex_shrink: 0.0,
        ..default()
    };
    let picture =
        ImageNode::from_atlas_image(kit.server.load(path), TextureAtlas { layout, index: 0 });
    (Spool { age: 0.0, loops }, node, picture)
}

fn centred() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

pub(crate) fn draw(
    commands: &mut Commands,
    kit: &Kit,
    scene: &Scene,
    (shell, room): (&Shell, Vec2),
    layout: Handle<TextureAtlasLayout>,
) {
    match scene {
        Scene::Nothing => {}
        Scene::Hover => {
            let (title, text) = shell.drop_words();
            commands
                .spawn((DropStage, Solid, centred(), BackgroundColor(SHADE), GlobalZIndex(85)))
                .with_children(|stage| {
                    let frame = Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.0),
                        right: Val::Px(12.0),
                        top: Val::Px(12.0),
                        bottom: Val::Px(12.0),
                        ..default()
                    };
                    stage.spawn((frame, dashed(kit, EVOLY)));
                    stage.spawn(plate(EVOLY)).with_children(|plate| {
                        plate.spawn(spool(kit, HOVER_FILM, layout, true));
                        let centre = TextLayout::justify(Justify::Center);
                        plate.spawn((words(&title, kit.fonts.display(22.0), SHELL), centre));
                        plate.spawn((words(&text, kit.fonts.text(17.0), MIST), centre));
                    });
                });
        }
        Scene::Plate(said) => {
            let (film, rim) = verdict(said);
            commands
                .spawn((DropStage, Solid, centred(), BackgroundColor(SHADE), GlobalZIndex(85)))
                .with_children(|stage| {
                    stage.spawn(plate(rim)).with_children(|plate| {
                        plate.spawn(spool(kit, film_path(film), layout, false));
                    });
                });
        }
        Scene::Flight(said) => {
            let Some(habitat) = shell.brought(said) else { return };
            flight(commands, kit, habitat, landing(shell.screen, room), room);
        }
    }
}

/// The habitat on its way from the middle of the plate to where it belongs.
fn flight(
    commands: &mut Commands,
    kit: &Kit,
    habitat: &Habitat,
    place: (f32, f32, f32),
    room: Vec2,
) {
    let (left, top, width) = place;
    let height = width * habitat.bounds().height() / habitat.bounds().width();
    let from = way(room, place, height);
    let small = FILM_SIZE / width;
    let node = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        ..default()
    };
    let start = UiTransform {
        translation: Val2::px(from.x, from.y),
        scale: Vec2::splat(small),
        ..UiTransform::IDENTITY
    };
    commands
        .spawn((DropStage, Flyer { from, small }, node, start, GlobalZIndex(85)))
        .with_children(|flyer| habitat_picture(flyer, kit, habitat, width));
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const DESIGNED: Vec2 = Vec2::new(DESIGN_WIDTH, DESIGN_HEIGHT);

    #[test]
    fn the_habitat_lands_on_the_canvas_or_on_the_first_card() {
        let (left, top, width) = landing(Screen::Creator, DESIGNED);
        assert!(left >= RAIL && top >= TOP, "clear of the creator's panels: {left} {top}");
        assert!(left + width <= DESIGN_WIDTH, "and within the window");
        assert!(top + width * 9.0 / 16.0 <= DESIGN_HEIGHT - BOTTOM + 0.01, "above the bottom bar");
        let (west, north, card) = landing(Screen::HabitatList, DESIGNED);
        assert!((west - 48.0).abs() < 0.01, "the first card stands at the page's margin");
        assert!((north - FIRST_CARD).abs() < 0.01, "below the title and the section's heading");
        assert!(card < width / 3.0, "a card is much smaller than the canvas");
    }

    #[test]
    fn the_room_is_the_window_in_the_interfaces_own_pixels() {
        let near = |found: Vec2, wanted: Vec2| (found - wanted).length() < 0.01;
        assert!(near(room(DESIGNED, 1.0), DESIGNED), "the designed window at 100 %");
        let fit = Vec2::new(1600.0, 900.0);
        assert!(near(room(fit, 1.25), DESIGNED), "a larger window, fitted: the same room");
        assert!(near(room(DESIGNED, 0.8), fit), "a smaller interface has more room around it");
        assert!(near(room(DESIGNED, 0.0), DESIGNED), "no scale yet: the designed room");
    }

    #[test]
    fn at_every_scale_and_shape_the_flight_starts_in_the_middle_of_the_window() {
        // What is drawn is the room times the scale: the start must come out at the
        // centre of the real window, whatever the player set and however it is shaped.
        let windows = [DESIGNED, Vec2::new(1600.0, 900.0), Vec2::new(2560.0, 1080.0)];
        for window in windows {
            for scale in [0.6, 0.8, 1.0, 1.25, 1.5] {
                for screen in [Screen::HabitatList, Screen::Creator] {
                    let space = room(window, scale);
                    let place = landing(screen, space);
                    let height = place.2 * 9.0 / 16.0;
                    let centre = Vec2::new(place.0 + place.2 / 2.0, place.1 + height / 2.0);
                    let start = (centre + way(space, place, height)) * scale;
                    assert!(
                        (start - window / 2.0).length() < 0.01,
                        "{screen:?} in {window} at {scale}: starts at {start}"
                    );
                }
            }
        }
    }

    #[test]
    fn at_every_scale_and_shape_the_habitat_lands_inside_the_window() {
        let windows = [DESIGNED, Vec2::new(1600.0, 900.0), Vec2::new(2560.0, 1080.0)];
        for window in windows {
            for scale in [0.6, 0.8, 1.0, 1.25] {
                let space = room(window, scale);
                let (left, top, width) = landing(Screen::Creator, space);
                let height = width * 9.0 / 16.0;
                assert!(left >= RAIL - 0.01 && top >= TOP - 0.01, "clear of rail and top bar");
                assert!(left + width <= space.x + 0.01, "within the window: {window} at {scale}");
                assert!(top + height <= space.y - BOTTOM + 0.01, "above the bottom bar");
                // In the middle of what the panels leave, as the canvas is.
                let east = space.x - (left + width);
                assert!((east - (left - RAIL)).abs() < 0.01, "as much room east as west");
                let (west, _, card) = landing(Screen::HabitatList, space);
                let page_east = space.x - west - PAGE;
                assert!((page_east - west).abs() < 0.01 || west < 0.01, "the page is centred");
                assert!(west + card <= space.x, "the card is within the window");
            }
        }
    }

    #[test]
    fn the_pictures_of_a_drop_are_there() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        assert!(assets.join(HOVER_FILM).is_file(), "the film of a file over the window");
        assert!(assets.join(crate::plugins::shelf::DROP_FRAME).is_file(), "the dashed frame");
    }
}
