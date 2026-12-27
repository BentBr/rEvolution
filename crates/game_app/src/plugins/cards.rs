//! Cards: a habitat with its picture, an achievement with its badge, a line of a list.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::widget::NodeImageMode;
use domain_achievements::AchievementId;
use domain_habitat::{Habitat, HabitatId, Level};

use super::menu::Clickable;
use super::stage::miniature;
use super::theme::{ABYSS, EVOLY, HULL, Icon, KELP, LIFT, LINE, MIST, RADIUS_CARD, SHELL};
use super::widgets::{Kit, column, icon, line, look, rounded, words};
use crate::shell::{Access, Card, Picture};

/// The habitat pictures have two pixels per habitat unit.
const UNITS_PER_PIXEL: f32 = 0.5;
const BADGE_SIZE: f32 = 40.0;
const LEVEL_SIZE: f32 = 34.0;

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
        Some(AchievementId::Eon) => "badges/eon.png",
        Some(AchievementId::Supereon) => "badges/supereon.png",
        Some(AchievementId::Megadeath) => "badges/megadeath.png",
        Some(AchievementId::GreatDying) => "badges/great_dying.png",
        Some(AchievementId::CValueParadox) => "badges/c_value_paradox.png",
        Some(AchievementId::TarPit) => "badges/tar_pit.png",
        Some(AchievementId::NicheConstruction) => "badges/niche_construction.png",
        Some(AchievementId::AdaptiveRadiation) => "badges/adaptive_radiation.png",
        Some(AchievementId::CambrianExplosion) => "badges/cambrian_explosion.png",
        Some(AchievementId::LongTermExperiment) => "badges/long_term_experiment.png",
        Some(AchievementId::TreeOfLife) => "badges/tree_of_life.png",
        Some(AchievementId::Mastered(HabitatId::OpenPlain)) => "badges/open_plain.png",
        Some(AchievementId::Mastered(HabitatId::TheMire)) => "badges/the_mire.png",
        Some(AchievementId::Mastered(HabitatId::TheWall)) => "badges/the_wall.png",
        Some(AchievementId::Mastered(HabitatId::Chicane)) => "badges/chicane.png",
        Some(AchievementId::Mastered(HabitatId::TheIsland)) => "badges/the_island.png",
        Some(AchievementId::Mastered(HabitatId::TheMaze)) => "badges/the_maze.png",
        Some(AchievementId::Mastered(HabitatId::TarFields)) => "badges/tar_fields.png",
        Some(AchievementId::Mastered(HabitatId::TheGauntlet)) => "badges/the_gauntlet.png",
        Some(AchievementId::Mastered(HabitatId::TheLabyrinth)) => "badges/the_labyrinth.png",
        Some(AchievementId::Mastered(HabitatId::TheWarren)) => "badges/the_warren.png",
        Some(AchievementId::Mastered(HabitatId::TheCatacombs)) => "badges/the_catacombs.png",
        Some(AchievementId::Mastered(HabitatId::TheMinotaur)) => "badges/the_minotaur.png",
        Some(AchievementId::Extremophile) => "badges/extremophile.png",
        Some(AchievementId::Panspermia) => "badges/panspermia.png",
        Some(AchievementId::Cosmopolitan) => "badges/cosmopolitan.png",
        Some(AchievementId::InvasiveSpecies) => "badges/invasive_species.png",
        Some(AchievementId::Ontogeny) => "badges/ontogeny.png",
    }
}

/// Where the picture of a level is, below `assets/`.
pub(crate) const fn level_path(level: Level) -> &'static str {
    match level {
        Level::Easy => "levels/easy.png",
        Level::Moderate => "levels/moderate.png",
        Level::Medium => "levels/medium.png",
        Level::Hard => "levels/hard.png",
        Level::VeryHard => "levels/very_hard.png",
        Level::Ultra => "levels/ultra.png",
        Level::Deadly => "levels/deadly.png",
    }
}

/// A padlock where the picture of `habitat` would be: what a locked one looks like is
/// found out by opening it.
fn padlock(parent: &mut ChildSpawnerCommands, kit: &Kit, habitat: &Habitat, width: f32) {
    let (_, height) = miniature(habitat, width);
    let canvas = Node {
        width: Val::Px(width),
        height: Val::Px(height),
        flex_shrink: 0.0,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border_radius: rounded(9.0),
        ..default()
    };
    parent.spawn((canvas, BackgroundColor(ABYSS))).with_children(|canvas| {
        canvas.spawn(icon(kit, Icon::Locked, 56.0, MIST));
    });
}

/// The texts of a badge, below it and centred: its name, what it took, and when.
fn badge_texts(parent: &mut ChildSpawnerCommands, kit: &Kit, card: &Card) {
    let centred = TextLayout::justify(Justify::Center);
    parent.spawn((words(&card.title, kit.fonts.display(15.0), SHELL), centred));
    for (index, text) in card.lines.iter().enumerate() {
        let color = if index == 0 { SHELL } else { MIST };
        parent.spawn((words(text, kit.fonts.text(15.0), color), centred));
    }
}

fn card_texts(parent: &mut ChildSpawnerCommands, kit: &Kit, card: &Card, title: f32) {
    let texts = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..column(2.0) };
    parent.spawn(texts).with_children(|texts| {
        texts.spawn(words(&card.title, kit.fonts.display(title), SHELL));
        for (index, text) in card.lines.iter().enumerate() {
            let color = if index == 0 { SHELL } else { MIST };
            let spaced = LineHeight::Px(20.0);
            texts.spawn((words(text, kit.fonts.text(16.0), color), spaced));
        }
    });
}

/// When a habitat came to be and was last changed, at the foot of its card: a thin
/// line, then a word and a day in each half. Without a date there is neither.
fn dates(parent: &mut ChildSpawnerCommands, kit: &Kit, dates: &[(String, String)]) {
    if dates.is_empty() {
        return;
    }
    // Pushed to the foot: the cards of a line are equally high.
    parent.spawn(Node { flex_grow: 1.0, ..default() });
    let rule = Node {
        height: Val::Px(2.0),
        margin: UiRect::horizontal(Val::Px(12.0)),
        flex_shrink: 0.0,
        ..default()
    };
    parent.spawn((rule, BackgroundColor(LINE)));
    let foot = Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)), ..default() };
    parent.spawn(foot).with_children(|foot| {
        for (word, day) in dates {
            let half = Node { width: Val::Percent(50.0), ..column(0.0) };
            foot.spawn(half).with_children(|half| {
                let spaced = LineHeight::Px(18.0);
                half.spawn((words(word, kit.fonts.text(15.0), MIST), spaced));
                half.spawn((words(day, kit.fonts.strong(15.0), SHELL), spaced));
            });
        }
    });
}

/// A card `width` pixels wide. A habitat has its picture on top, a badge sits above its
/// texts, and a card without a picture is one line of a list.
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
    let edge = if card.fresh {
        KELP
    } else if card.chosen {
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
                if card.standing.is_some_and(|(_, access)| access == Access::Locked) {
                    padlock(stack, kit, habitat, width - 6.0);
                } else {
                    habitat_picture(stack, kit, habitat, width - 6.0);
                }
                let below = Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Center,
                    ..default()
                };
                stack.spawn(below).with_children(|below| {
                    // How hard it is comes first, the medal of a mastered one last.
                    if let Some((Some(level), _)) = card.standing {
                        let size = Val::Px(LEVEL_SIZE);
                        let spot =
                            Node { width: size, height: size, flex_shrink: 0.0, ..default() };
                        below.spawn((spot, ImageNode::new(kit.server.load(level_path(level)))));
                    }
                    card_texts(below, kit, card, 19.0);
                    if card.standing.is_some_and(|(_, access)| access == Access::Mastered) {
                        below.spawn(icon(kit, Icon::Mastered, 28.0, KELP));
                    }
                    if let Some((action, name)) = &card.remove {
                        super::shelf::remove(below, kit, *action, name);
                    }
                });
                dates(stack, kit, &card.dates);
            });
        }
        Picture::Badge(id) => {
            // The badge on top, its texts below: five of them fit side by side.
            let stack = Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(96.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                align_items: AlignItems::Center,
                ..column(1.0)
            };
            inside.spawn(stack).with_children(|stack| {
                let badge = Node {
                    width: Val::Px(BADGE_SIZE),
                    height: Val::Px(BADGE_SIZE),
                    flex_shrink: 0.0,
                    ..default()
                };
                stack.spawn((badge, ImageNode::new(kit.server.load(badge_path(*id)))));
                badge_texts(stack, kit, card);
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
                // A card without a picture shows what a click on it does, or a folder.
                let picture = card.action.and_then(|action| look(action).0).unwrap_or(Icon::Open);
                row.spawn(icon(kit, picture, 26.0, EVOLY));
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
