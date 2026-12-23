//! Cards: a habitat with its picture, an achievement with its badge, a line of a list.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use domain_achievements::AchievementId;
use domain_habitat::Habitat;

use super::menu::Clickable;
use super::stage::miniature;
use super::theme::{ABYSS, EVOLY, HULL, Icon, LIFT, MIST, RADIUS_CARD, SHELL};
use super::widgets::{Kit, column, icon, line, rounded, words};
use crate::shell::{Card, Picture};

/// The habitat pictures have two pixels per habitat unit.
const UNITS_PER_PIXEL: f32 = 0.5;
const BADGE_SIZE: f32 = 84.0;

/// `habitat` drawn small with the textures of the real one, `width` pixels wide.
pub(crate) fn habitat_picture(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    habitat: &Habitat,
    width: f32,
) {
    let (patches, height) = miniature(habitat, width);
    let stretch = UNITS_PER_PIXEL * width / habitat.bounds().width();
    let canvas = Node {
        width: Val::Px(width),
        height: Val::Px(height),
        flex_shrink: 0.0,
        overflow: Overflow::clip(),
        border_radius: rounded(9.0),
        ..default()
    };
    parent.spawn((canvas, BackgroundColor(ABYSS))).with_children(|canvas| {
        for (layer, [left, top, wide, tall]) in patches {
            let patch = Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                top: Val::Px(top),
                width: Val::Px(wide),
                height: Val::Px(tall),
                ..default()
            };
            match layer.tile() {
                Some(tile) => canvas.spawn((
                    patch,
                    ImageNode {
                        image_mode: NodeImageMode::Tiled {
                            tile_x: true,
                            tile_y: true,
                            stretch_value: stretch,
                        },
                        ..ImageNode::new(kit.server.load(tile))
                    },
                )),
                None => canvas.spawn((patch, BackgroundColor(layer.color()))),
            };
        }
    });
}

/// Where the badge of an achievement is, below `assets/`; `None` is the padlock.
pub(crate) const fn badge_path(id: Option<AchievementId>) -> &'static str {
    match id {
        None => "badges/locked.png",
        Some(AchievementId::Abiogenesis) => "badges/abiogenesis.png",
        Some(AchievementId::FirstRefuge) => "badges/first_refuge.png",
        Some(AchievementId::MassExtinction) => "badges/mass_extinction.png",
        Some(AchievementId::Bottleneck) => "badges/bottleneck.png",
        Some(AchievementId::LazarusTaxon) => "badges/lazarus_taxon.png",
        Some(AchievementId::TotalAdaptation) => "badges/total_adaptation.png",
        Some(AchievementId::Stasis) => "badges/stasis.png",
        Some(AchievementId::Punctuated) => "badges/punctuated_equilibrium.png",
        Some(AchievementId::Century) => "badges/century.png",
        Some(AchievementId::Millennium) => "badges/millennium.png",
        Some(AchievementId::DeepTime) => "badges/deep_time.png",
        Some(AchievementId::Hecatomb) => "badges/hecatomb.png",
    }
}

fn card_texts(parent: &mut ChildSpawnerCommands, kit: &Kit, card: &Card, title: f32) {
    let texts = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..column(2.0) };
    parent.spawn(texts).with_children(|texts| {
        texts.spawn(words(&card.title, kit.fonts.display(title), SHELL));
        for (index, text) in card.lines.iter().enumerate() {
            let color = if index == 0 { SHELL } else { MIST };
            texts.spawn(words(text, kit.fonts.text(14.0), color));
        }
    });
}

/// A card `width` pixels wide. A habitat has its picture on top, a badge sits beside its
/// text, and a card without a picture is one line of a list.
pub(crate) fn card(parent: &mut ChildSpawnerCommands, kit: &Kit, card: &Card, width: f32) {
    let locked = card.picture == Picture::Badge(None);
    let rest = if locked { ABYSS } else { HULL };
    let frame = Node {
        width: Val::Px(width),
        border: UiRect::all(Val::Px(3.0)),
        border_radius: rounded(RADIUS_CARD),
        overflow: Overflow::clip(),
        ..default()
    };
    let edge = if card.chosen {
        EVOLY
    } else if locked {
        HULL
    } else {
        rest
    };
    let mut entity = parent.spawn((frame, BackgroundColor(rest), BorderColor::all(edge)));
    if let Some(action) = card.action {
        entity.insert(Clickable::new(action, rest, LIFT));
    }
    entity.with_children(|inside| match &card.picture {
        Picture::Habitat(habitat) => {
            inside.spawn(column(0.0)).with_children(|stack| {
                habitat_picture(stack, kit, habitat, width - 6.0);
                let below =
                    Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)), ..default() };
                stack.spawn(below).with_children(|below| card_texts(below, kit, card, 18.0));
            });
        }
        Picture::Badge(id) => {
            let row = Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(118.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                ..line(14.0)
            };
            inside.spawn(row).with_children(|row| {
                let badge = Node {
                    width: Val::Px(BADGE_SIZE),
                    height: Val::Px(BADGE_SIZE),
                    flex_shrink: 0.0,
                    ..default()
                };
                row.spawn((badge, ImageNode::new(kit.server.load(badge_path(*id)))));
                card_texts(row, kit, card, 18.0);
            });
        }
        Picture::None => {
            let row = Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(62.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                ..line(14.0)
            };
            inside.spawn(row).with_children(|row| {
                row.spawn(icon(kit, Icon::Open, 26.0, EVOLY));
                card_texts(row, kit, card, 19.0);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn every_achievement_has_a_badge_picture_and_locked_ones_share_the_padlock() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut seen = std::collections::BTreeSet::new();
        for id in AchievementId::ALL {
            let path = badge_path(Some(id));
            assert!(assets.join(path).is_file(), "{id:?} has no badge: {path}");
            assert!(seen.insert(path), "{id:?} shares its badge with another: {path}");
        }
        assert!(assets.join(badge_path(None)).is_file(), "the padlock");
        assert!(!seen.contains(badge_path(None)), "no achievement looks locked when it is not");
    }
}
