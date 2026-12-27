//! The overlay on screen: a small window below the top bar that says what happened to a
//! habitat, with a picture that plays once. Good news goes by itself, bad news stays.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;

use super::menu::{Clickable, OnTop, Solid};
use super::theme::{ABYSS, EMBER, Fonts, Icon, KELP, LIFT, MIST, RADIUS_PANEL, SHELL, SPAWN};
use super::widgets::{Kit, column, icon, line, rounded, words};
use super::workbench::{RAIL, TOP};
use crate::shell::{Film, Outcome, Overlay, PICTURES, Screen, Shell, UiAction};

const WIDTH: f32 = 476.0;
/// Where its top edge rests: clear of the creator's top bar and of a page's title.
const REST: f32 = TOP + 14.0;
/// How far above that it starts, and the seconds it takes to come down.
const RISE: f32 = 22.0;
const SLIDE: f32 = 0.24;
/// Seconds a film takes to play, and seconds good news stays.
const FILM: f32 = 0.95;
const HOLD: f32 = 5.0;
const PICTURE: f32 = 96.0;
/// The side of one picture of a film, in the file.
const FRAME: u32 = 192;

/// The overlay on screen, and how long it has been there.
#[derive(Debug, Component)]
pub(crate) struct OverlayBox {
    age: f32,
    stays: bool,
}

/// The picture of the overlay: a film, or one picture of it that stands still.
#[derive(Debug, Component)]
pub(crate) struct Reel {
    still: Option<usize>,
}

/// Where the film of an overlay is, below `assets/`: twelve pictures in a row.
pub(crate) const fn film_path(film: Film) -> &'static str {
    match film {
        Film::Save => "ui/overlay_save.png",
        Film::Import => "ui/overlay_import.png",
        Film::Export => "ui/overlay_export.png",
        Film::Delete => "ui/overlay_delete.png",
        Film::Refused => "ui/overlay_refused.png",
        Film::Known => "ui/overlay_known.png",
    }
}

/// The colour of the rim: it says how the news is to be taken, with the picture.
const fn rim(outcome: Outcome) -> Color {
    match outcome {
        Outcome::Good => KELP,
        Outcome::Note => SPAWN,
        Outcome::Gone => MIST,
        Outcome::Bad => EMBER,
    }
}

/// The picture of a film `age` seconds after it started: it plays once and stops at
/// its last picture. One that stands `still` shows that picture from the start.
pub(crate) fn picture_at(age: f32, still: Option<usize>, seconds: f32) -> usize {
    let last = PICTURES.saturating_sub(1);
    if let Some(still) = still {
        return still.min(last);
    }
    let real = |number: usize| u16::try_from(number).map_or(0.0, f32::from);
    (0..PICTURES)
        .rev()
        .find(|picture| age * real(PICTURES) >= seconds * real(*picture))
        .unwrap_or(0)
        .min(last)
}

/// Where the top edge of the overlay is `age` seconds after it came: it comes down
/// fast and arrives slowly.
fn top_at(age: f32) -> f32 {
    let share = (age / SLIDE).clamp(0.0, 1.0);
    let left = (1.0 - share) * (1.0 - share);
    left.mul_add(-RISE, REST)
}

/// The twelve pictures of a film as the atlas cuts them.
pub(crate) fn frames() -> TextureAtlasLayout {
    let pictures = u32::try_from(PICTURES).unwrap_or(1);
    TextureAtlasLayout::from_grid(UVec2::splat(FRAME), pictures, 1, None, None)
}

fn spawn(
    commands: &mut Commands,
    kit: &Kit,
    overlay: &Overlay,
    layout: Handle<TextureAtlasLayout>,
    west: f32,
) {
    // A row over the habitat (in the creator) or the window keeps it in the middle.
    let row = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(top_at(0.0)),
        left: Val::Px(west),
        right: Val::Px(0.0),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let window = Node {
        width: Val::Px(WIDTH),
        padding: UiRect::all(Val::Px(12.0)),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: rounded(RADIUS_PANEL),
        align_items: AlignItems::Center,
        column_gap: Val::Px(14.0),
        ..default()
    };
    let state = OverlayBox { age: 0.0, stays: overlay.stays };
    commands.spawn((state, row, GlobalZIndex(80))).with_children(|row| {
        row.spawn((Solid, window, BackgroundColor(ABYSS), BorderColor::all(rim(overlay.outcome))))
            .with_children(|window| {
                let picture = Node {
                    width: Val::Px(PICTURE),
                    height: Val::Px(PICTURE),
                    flex_shrink: 0.0,
                    ..default()
                };
                let atlas = TextureAtlas { layout, index: picture_at(0.0, overlay.still, FILM) };
                let film = kit.server.load(film_path(overlay.film));
                let reel = Reel { still: overlay.still };
                window.spawn((reel, picture, ImageNode::from_atlas_image(film, atlas)));
                let texts = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..column(4.0) };
                window.spawn(texts).with_children(|texts| {
                    texts.spawn(words(&overlay.title, kit.fonts.display(20.0), SHELL));
                    if let Some(more) = &overlay.more {
                        texts.spawn(words(more, kit.fonts.text(17.0), MIST));
                    }
                });
                let close = Node {
                    width: Val::Px(36.0),
                    height: Val::Px(36.0),
                    flex_shrink: 0.0,
                    align_self: AlignSelf::FlexStart,
                    justify_content: JustifyContent::Center,
                    border_radius: rounded(10.0),
                    ..line(0.0)
                };
                let click = Clickable::new(UiAction::CloseNotice, Color::NONE, LIFT);
                window.spawn((OnTop, click, close, BackgroundColor(Color::NONE))).with_children(
                    |close| {
                        close.spawn(icon(kit, Icon::Close, 18.0, MIST));
                    },
                );
            });
    });
}

/// Puts the overlay on screen when the shell has something to say about a habitat,
/// and takes it away when it has not. A new one replaces the old one.
pub(crate) fn show(
    mut commands: Commands,
    shell: Res<Shell>,
    (fonts, server): (Res<Fonts>, Res<AssetServer>),
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut shown: Local<Option<Overlay>>,
    mut cut: Local<Option<Handle<TextureAtlasLayout>>>,
    boxes: Query<Entity, With<OverlayBox>>,
) {
    if !shell.is_changed() {
        return;
    }
    let wanted = shell.overlay();
    if *shown == wanted {
        return;
    }
    for old in &boxes {
        commands.entity(old).despawn();
    }
    if let Some(overlay) = &wanted {
        let layout = cut.get_or_insert_with(|| layouts.add(frames())).clone();
        let kit = Kit { fonts: &fonts, server: &server };
        // In the creator it stands over the habitat, not over the window.
        let west = if shell.screen == Screen::Creator { RAIL } else { 0.0 };
        spawn(&mut commands, &kit, overlay, layout, west);
    }
    *shown = wanted;
}

/// Lets the overlay come down and its film play, and puts good news away in time.
pub(crate) fn play(
    time: Res<Time>,
    mut shell: ResMut<Shell>,
    mut boxes: Query<(&mut OverlayBox, &mut Node)>,
    mut reels: Query<(&Reel, &mut ImageNode)>,
) {
    let mut over = false;
    for (mut state, mut node) in &mut boxes {
        state.age += time.delta_secs();
        let top = Val::Px(top_at(state.age));
        if node.top != top {
            node.top = top;
        }
        for (reel, mut picture) in &mut reels {
            let index = picture_at(state.age, reel.still, FILM);
            if let Some(atlas) = &mut picture.texture_atlas
                && atlas.index != index
            {
                atlas.index = index;
            }
        }
        over |= !state.stays && state.age > HOLD;
    }
    // Only what is still said is put away: the shell is touched once, not every frame.
    if over && shell.overlay().is_some() {
        shell.notice = None;
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_film_plays_once_through_its_twelve_pictures_and_stops_at_the_last() {
        assert_eq!(picture_at(0.0, None, FILM), 0, "it starts with the first picture");
        let mut seen = Vec::new();
        for step in 0..=100u16 {
            let picture = picture_at(f32::from(step) * FILM / 100.0, None, FILM);
            if seen.last() != Some(&picture) {
                seen.push(picture);
            }
        }
        assert_eq!(seen, (0..PICTURES).collect::<Vec<_>>(), "every picture, in order, once");
        assert_eq!(picture_at(FILM * 30.0, None, FILM), 11, "then it stays on the last");
    }

    #[test]
    fn a_film_that_stands_still_shows_its_picture_from_the_start() {
        assert_eq!(picture_at(0.0, Some(7), FILM), 7, "at once");
        assert_eq!(picture_at(9.0, Some(7), FILM), 7, "and for good");
        assert_eq!(picture_at(0.0, Some(99), FILM), 11, "never beyond the last picture");
    }

    #[test]
    fn the_overlay_comes_down_from_above_and_rests_below_the_top_bar() {
        assert!((top_at(0.0) - (REST - RISE)).abs() < 0.01, "it starts above its place");
        assert!(top_at(SLIDE / 2.0) > top_at(0.0), "and comes down");
        assert!((top_at(SLIDE) - REST).abs() < 0.01, "to rest there");
        assert!((top_at(60.0) - REST).abs() < 0.01, "and stay");
    }

    #[test]
    fn every_film_is_a_row_of_twelve_pictures() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let films =
            [Film::Save, Film::Import, Film::Export, Film::Delete, Film::Refused, Film::Known];
        let mut seen = std::collections::BTreeSet::new();
        for film in films {
            let path = film_path(film);
            assert!(assets.join(path).is_file(), "{film:?} has no picture: {path}");
            assert!(seen.insert(path), "{film:?} shares its film with another");
        }
        assert_eq!(frames().len(), PICTURES, "the atlas cuts twelve pictures");
    }
}
