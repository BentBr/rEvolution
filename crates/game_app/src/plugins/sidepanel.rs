//! The sidebar of a running experiment, drawn from the pure `sidebar` model: gene rows
//! with their arrows, the temperament, the family line.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use domain_math::Vec2 as Point;

use super::art::facing;
use super::bars::RunPanel;
use super::callout::Explained;
use super::form::{form, form_folder};
use super::hud::SIDE;
use super::keep::keep_switch;
use super::press::{Control, Press};
use super::scroll::{GeneList, GeneScroll};
use super::theme::{
    ABYSS, EVOLY, EVOLY_BRIGHT, Fonts, HULL, INK, Icon, KELP, LIFT, MIST, SHELL, WATER,
};
use super::tooltip::Hint;
use super::view::OnScreen;
use super::widgets::{Kit, icon, rounded, words};
use crate::shell::Target;
use crate::sidebar::{GeneRow, Portrait, Sidebar, TraitRow, opened, shown, sidebar};

/// Genomes longer than this get lower rows, so that all of them fit.
const ROOMY: usize = 8;
const METER: f32 = 36.0;

/// The column the sidebar is drawn into.
#[derive(Debug, Component)]
pub(crate) struct SidePanel;

pub(crate) fn setup(mut commands: Commands) {
    let zero = Val::Px(0.0);
    let node = Node {
        position_type: PositionType::Absolute,
        top: zero,
        right: zero,
        bottom: zero,
        width: Val::Px(SIDE),
        padding: UiRect::all(Val::Px(16.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(10.0),
        overflow: Overflow::clip(),
        ..default()
    };
    let marks = (RunPanel, SidePanel, Explained(Target::Sidebar));
    commands.spawn((marks, node, BackgroundColor(HULL), Visibility::Hidden));
}

/// Which arrow picture shows a push of this strength; `None` is the dot for none.
pub(crate) fn arrow_picture(thrust: Point) -> (&'static str, f32) {
    let strength = thrust.x.hypot(thrust.y);
    match facing(thrust) {
        None => ("genes/rest.png", 0.0),
        Some(angle) if strength < 0.35 => ("genes/arrow_weak.png", angle),
        Some(angle) if strength < 0.75 => ("genes/arrow_medium.png", angle),
        Some(angle) => ("genes/arrow_strong.png", angle),
    }
}

fn square(size: f32) -> Node {
    Node { width: Val::Px(size), height: Val::Px(size), flex_shrink: 0.0, ..default() }
}

fn small_button(parent: &mut ChildSpawnerCommands, kit: &Kit, picture: Icon, control: Control) {
    let node = Node {
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(9.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..square(32.0)
    };
    let press = Press { control, rest: LIFT, hover: EVOLY };
    parent.spawn((press, node, BackgroundColor(LIFT), BorderColor::all(LIFT))).with_children(
        |inside| {
            inside.spawn(icon(kit, picture, 16.0, SHELL));
        },
    );
}

/// A bar from 0 to 1, with a thin line below it for the survivors of the last generation.
fn meter(
    parent: &mut ChildSpawnerCommands,
    width: Val,
    value: f32,
    survivors: Option<f32>,
    (fill, track): (Color, Color),
) {
    let column =
        Node { width, flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() };
    parent.spawn(column).with_children(|column| {
        let bar = |share: f32, height: f32| Node {
            width: Val::Percent(share.clamp(0.0, 1.0) * 100.0),
            height: Val::Px(height),
            border_radius: rounded(height / 2.0),
            ..default()
        };
        let rail = |height: f32| Node {
            width: Val::Percent(100.0),
            height: Val::Px(height),
            border_radius: rounded(height / 2.0),
            ..default()
        };
        column.spawn((rail(5.0), BackgroundColor(track))).with_children(|rail| {
            rail.spawn((bar(value, 5.0), BackgroundColor(fill)));
        });
        if let Some(share) = survivors {
            column.spawn(rail(2.0)).with_children(|rail| {
                rail.spawn((bar(share, 2.0), BackgroundColor(KELP)));
            });
        }
    });
}

fn header(parent: &mut ChildSpawnerCommands, kit: &Kit, model: &Sidebar) {
    let row = Node { align_items: AlignItems::Center, column_gap: Val::Px(6.0), ..default() };
    parent.spawn(row).with_children(|row| {
        let title = Node { flex_grow: 1.0, ..default() };
        row.spawn(title).with_children(|title| {
            title.spawn(words(&model.title, kit.fonts.display(21.0), SHELL));
        });
        if model.steps {
            small_button(row, kit, Icon::Back, Control::Ancestor { older: true });
            small_button(row, kit, Icon::Next, Control::Ancestor { older: false });
        }
        if model.selected {
            small_button(row, kit, Icon::Close, Control::Deselect);
        }
    });
}

fn portrait(parent: &mut ChildSpawnerCommands, kit: &Kit, shown: &Portrait) {
    let row = Node { align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() };
    parent.spawn(row).with_children(|row| {
        let (file, color) =
            if shown.sheltered { ("portrait_sheltered", KELP) } else { ("portrait", EVOLY) };
        let picture = format!("{}/{file}.png", form_folder(form(shown.genes)));
        let frame = Node {
            border_radius: rounded(32.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..square(64.0)
        };
        row.spawn((frame, BackgroundColor(ABYSS))).with_children(|frame| {
            frame.spawn((square(52.0), ImageNode::new(kit.server.load(picture))));
        });
        let lines =
            Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() };
        row.spawn(lines).with_children(|lines| {
            lines.spawn(words(&shown.state, kit.fonts.display(16.0), color));
            for line in &shown.lines {
                lines.spawn(words(line, kit.fonts.text(12.0), MIST));
            }
        });
    });
}

fn gene(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    row: &GeneRow,
    compass: &[String; 4],
    height: f32,
) {
    let (ground, ink, faint, track) =
        if row.active { (EVOLY, INK, INK, EVOLY_BRIGHT) } else { (WATER, SHELL, MIST, HULL) };
    let node = Node {
        height: Val::Px(height),
        padding: UiRect::horizontal(Val::Px(9.0)),
        column_gap: Val::Px(8.0),
        align_items: AlignItems::Center,
        border_radius: rounded(9.0),
        flex_shrink: 0.0,
        ..default()
    };
    parent.spawn((node, BackgroundColor(ground), Hint(row.hint.clone()))).with_children(|inside| {
        let (picture, angle) = arrow_picture(row.thrust);
        inside.spawn((
            square(20.0),
            ImageNode::new(kit.server.load(picture)).with_color(ink),
            // The interface's y axis points down, so the angle changes its sign.
            UiTransform::from_rotation(Rot2::radians(-angle)),
        ));
        let names = Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, ..default() };
        inside.spawn(names).with_children(|names| {
            names.spawn(words(&row.name, kit.fonts.display(13.0), ink));
            names.spawn(words(&row.note, kit.fonts.text(10.0), faint));
        });
        for (index, letter) in compass.iter().enumerate() {
            let column = Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(1.0),
                flex_shrink: 0.0,
                ..default()
            };
            inside.spawn(column).with_children(|column| {
                column.spawn(words(letter, kit.fonts.strong(9.0), faint));
                let value = row.pushes.get(index).copied().unwrap_or(0.0);
                let survivors = row.survivors.and_then(|pushes| pushes.get(index).copied());
                meter(column, Val::Px(METER), value, survivors, (ink, track));
            });
        }
    });
}

fn temperament(parent: &mut ChildSpawnerCommands, kit: &Kit, rows: &[TraitRow]) {
    // Two beside each other, two lines: the names need the room.
    let (wrap, apart) = (FlexWrap::Wrap, JustifyContent::SpaceBetween);
    let line = Node { flex_wrap: wrap, justify_content: apart, row_gap: Val::Px(8.0), ..default() };
    parent.spawn(line).with_children(|line| {
        for row in rows {
            let column = Node {
                width: Val::Percent(48.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                ..default()
            };
            line.spawn((column, Hint(row.hint.clone()))).with_children(|column| {
                let caption = Node { justify_content: JustifyContent::SpaceBetween, ..default() };
                column.spawn(caption).with_children(|caption| {
                    caption.spawn(words(&row.name, kit.fonts.text(11.0), MIST));
                    caption.spawn(words(&shown(row.value), kit.fonts.strong(11.0), SHELL));
                });
                meter(column, Val::Percent(100.0), row.value, row.survivors, (EVOLY, WATER));
            });
        }
    });
}

fn fill(parent: &mut ChildSpawnerCommands, kit: &Kit, model: &Sidebar, scrolled: f32) {
    header(parent, kit, model);
    if let Some(shown) = &model.portrait {
        portrait(parent, kit, shown);
    }
    for line in &model.lines {
        parent.spawn(words(line, kit.fonts.text(12.0), MIST));
    }
    let height = if model.genes.len() > ROOMY { 28.0 } else { 38.0 };
    // The list gives way when the genome is longer than the sidebar: it scrolls, and
    // what stands below it stays in sight.
    let genes = Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(4.0),
        flex_shrink: 1.0,
        min_height: Val::Px(0.0),
        overflow: Overflow::scroll_y(),
        ..default()
    };
    let position = ScrollPosition(Vec2::new(0.0, scrolled));
    parent.spawn((GeneList, genes, position)).with_children(|genes| {
        for row in &model.genes {
            gene(genes, kit, row, &model.compass, height);
        }
    });
    if !model.traits.is_empty() {
        temperament(parent, kit, &model.traits);
    }
    if let Some(legend) = &model.legend {
        parent.spawn(words(legend, kit.fonts.text(10.0), MIST));
    }
    if !model.family_title.is_empty() {
        parent.spawn(words(&model.family_title, kit.fonts.display(15.0), SHELL));
    }
    for line in &model.family {
        parent.spawn(words(line, kit.fonts.text(12.0), MIST));
    }
    if let Some(keep) = &model.keep {
        keep_switch(parent, kit, keep);
    }
}

/// Redraws the sidebar when what it shows has changed.
pub(crate) fn draw(
    mut commands: Commands,
    scene: OnScreen,
    fonts: Res<Fonts>,
    server: Res<AssetServer>,
    panels: Query<Entity, With<SidePanel>>,
    scroll: Res<GeneScroll>,
    mut drawn: Local<Option<Sidebar>>,
) {
    let wanted = scene.lab().map(|lab| opened(sidebar(lab, scene.locale()), scene.step()));
    if *drawn == wanted {
        return;
    }
    let kit = Kit { fonts: &fonts, server: &server, current: None };
    for panel in &panels {
        let mut entity = commands.entity(panel);
        entity.despawn_related::<Children>();
        if let Some(model) = &wanted {
            entity.with_children(|inside| fill(inside, &kit, model, scroll.0));
        }
    }
    *drawn = wanted;
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_gene_arrow_grows_with_the_push_and_turns_where_it_goes() {
        assert_eq!(arrow_picture(Point::new(0.0, 0.0)).0, "genes/rest.png", "no push: a dot");
        assert_eq!(arrow_picture(Point::new(0.2, 0.0)).0, "genes/arrow_weak.png", "a weak one");
        assert_eq!(arrow_picture(Point::new(0.0, -0.5)).0, "genes/arrow_medium.png", "medium");
        assert_eq!(arrow_picture(Point::new(-0.9, 0.0)).0, "genes/arrow_strong.png", "strong");
        let (_, east) = arrow_picture(Point::new(0.9, 0.0));
        let (_, north) = arrow_picture(Point::new(0.0, 0.9));
        assert!(east.abs() < 1e-6, "the pictures face east: {east}");
        assert!((north - std::f32::consts::FRAC_PI_2).abs() < 1e-6, "north is a quarter turn");
    }

    #[test]
    fn every_picture_of_the_sidebar_exists() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let arrows = ["genes/rest.png", "genes/arrow_weak.png", "genes/arrow_medium.png"];
        let rest = ["genes/arrow_strong.png", "evoly/form_01/portrait.png"];
        for picture in arrows.into_iter().chain(rest) {
            assert!(assets.join(picture).is_file(), "{picture} is in the assets folder");
        }
    }
}
