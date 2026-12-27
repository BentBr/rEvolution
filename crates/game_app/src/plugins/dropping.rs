//! A habitat file over the window and on it: the shade, the dashed frame and the plate
//! while it hangs there; once it is let go, the film of what came of it, and the
//! habitat flying to its place.
//!
//! The position of the pointer is not known during a drag, so nothing follows it.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use std::collections::VecDeque;

use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};
use bevy::window::{FileDragAndDrop, PrimaryWindow};

use super::dropscene::{DropStage, Flyer, Spool, draw, room};
use super::effects::Store;
use super::overlay::{frames, picture_at};
use super::theme::{EMBER, Fonts, KELP, SPAWN};
use super::widgets::Kit;
use crate::session::import_habitat;
use crate::shell::{Film, Notice, Shell};

/// Seconds one round of the hovering film takes, and one play of the others.
const ROUND: f32 = 1.3;
const PLAY: f32 = 0.95;
/// Seconds the plate stays after the file was let go, and the flight takes after it.
const PLATE: f32 = 1.2;
const FLIGHT: f32 = 0.45;
/// Seconds the ring stays round the card of what came.
const RING: f32 = 2.5;
/// What a dropped file is doing on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Phase {
    /// Its film plays on the plate.
    Plate,
    /// Its habitat flies to its place: this share of the way is done.
    Flight(f32),
    /// It has arrived, or was refused: now it is said.
    Done,
}

/// Where a dropped file is `age` seconds after it was let go. Only a new habitat
/// `flies`; anything else is over when the plate goes.
pub(crate) fn phase(age: f32, flies: bool) -> Phase {
    if age < PLATE {
        Phase::Plate
    } else if flies && age < PLATE + FLIGHT {
        Phase::Flight((age - PLATE) / FLIGHT)
    } else {
        Phase::Done
    }
}

/// Slow at both ends: the share of the way done after `share` of the time.
fn eased(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * 2.0f32.mul_add(-share, 3.0)
}

/// The film and the rim of the plate for what came of a dropped file.
pub(crate) const fn verdict(said: &Notice) -> (Film, Color) {
    match said {
        Notice::HabitatImported(_) | Notice::HabitatRenamed { .. } | Notice::HabitatRenewed(_) => {
            (Film::Import, KELP)
        }
        Notice::HabitatKnown(_) => (Film::Known, SPAWN),
        _ => (Film::Refused, EMBER),
    }
}

/// Files over the window and on it.
#[derive(Debug, Default, Resource)]
pub(crate) struct Dropping {
    hovering: bool,
    /// What came of the files that were let go, in their order; the first is on
    /// screen, for `age` seconds.
    landed: VecDeque<Notice>,
    age: f32,
    /// Seconds the ring has left.
    ring: f32,
    /// How many files have had their turn: two in a row that came to the same are two
    /// scenes, and each plays its film.
    turns: u32,
}

/// What is drawn right now.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Scene {
    Nothing,
    Hover,
    Plate(Notice),
    Flight(Notice),
}

impl Dropping {
    fn scene(&self, shell: &Shell) -> Scene {
        match self.landed.front() {
            Some(said) => match phase(self.age, shell.flies(said)) {
                Phase::Plate => Scene::Plate(said.clone()),
                Phase::Flight(_) => Scene::Flight(said.clone()),
                Phase::Done => Scene::Nothing,
            },
            None if self.hovering => Scene::Hover,
            None => Scene::Nothing,
        }
    }
}

/// Takes in what is dropped where habitats are at home, and notes what hangs over
/// the window. At a store no file is taken: nothing is shown either.
pub(crate) fn watch(
    mut drops: MessageReader<FileDragAndDrop>,
    mut shell: ResMut<Shell>,
    store: Res<Store>,
    mut dropping: ResMut<Dropping>,
) {
    for event in drops.read() {
        match event {
            FileDragAndDrop::HoveredFile { .. } => dropping.hovering = shell.takes_files(),
            FileDragAndDrop::HoveredFileCanceled { .. } => dropping.hovering = false,
            FileDragAndDrop::DroppedFile { path_buf, .. } => {
                dropping.hovering = false;
                if shell.takes_files() {
                    dropping.landed.push_back(import_habitat(&store.today(), path_buf));
                    shell.customs = store.0.habitats().unwrap_or_default();
                }
            }
        }
    }
}

/// What is drawn, and for the how-manieth file.
type Shown = (Scene, u32);

/// What drawing a drop needs: fonts, pictures, and the window with its scale - the
/// flight is laid out in the interface's own pixels.
type Means<'w, 's> = (
    Res<'w, Fonts>,
    Res<'w, AssetServer>,
    ResMut<'w, Assets<TextureAtlasLayout>>,
    Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    Res<'w, UiScale>,
);

/// What is on screen of a drop: all of it, its films, and the habitat on its way.
type Moving<'w, 's> = (
    Query<'w, 's, Entity, With<DropStage>>,
    Query<'w, 's, (&'static mut Spool, &'static mut ImageNode)>,
    Query<'w, 's, (&'static Flyer, &'static mut UiTransform)>,
);

/// Draws what the files are doing, lets the films run and the habitat fly, and tells
/// the shell when one has arrived.
pub(crate) fn stage(
    mut commands: Commands,
    time: Res<Time>,
    mut shell: ResMut<Shell>,
    mut dropping: ResMut<Dropping>,
    (fonts, server, mut layouts, windows, scale): Means,
    (mut shown, mut cut): (Local<Option<Shown>>, Local<Option<Handle<TextureAtlasLayout>>>),
    (old, mut spools, mut flyers): Moving,
) {
    let passed = time.delta_secs();
    if dropping.ring > 0.0 {
        dropping.ring -= passed;
        if dropping.ring <= 0.0 && shell.marked().is_some() {
            shell.unmark();
        }
    }
    if let Some(said) = dropping.landed.front().cloned() {
        dropping.age += passed;
        let flies = shell.flies(&said);
        match phase(dropping.age, flies) {
            Phase::Done => {
                dropping.landed.pop_front();
                dropping.age = 0.0;
                dropping.turns = dropping.turns.wrapping_add(1);
                dropping.ring = RING;
                shell.dropped(said);
            }
            Phase::Flight(share) => {
                let left = 1.0 - eased(share);
                for (flyer, mut transform) in &mut flyers {
                    transform.translation = Val2::px(flyer.from.x * left, flyer.from.y * left);
                    transform.scale = Vec2::splat(left.mul_add(flyer.small - 1.0, 1.0));
                }
            }
            Phase::Plate => {}
        }
    }
    for (mut spool, mut picture) in &mut spools {
        spool.age += passed;
        let age = if spool.loops { spool.age % ROUND } else { spool.age };
        let index = picture_at(age, None, if spool.loops { ROUND } else { PLAY });
        if let Some(atlas) = &mut picture.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    }
    let scene = (dropping.scene(&shell), dropping.turns);
    if shown.as_ref() == Some(&scene) {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let layout = cut.get_or_insert_with(|| layouts.add(frames())).clone();
    let kit = Kit { fonts: &fonts, server: &server };
    let window = windows.single().map_or(Vec2::ZERO, Window::size);
    draw(&mut commands, &kit, &scene.0, (&shell, room(window, scale.0)), layout);
    *shown = Some(scene);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_file_shows_its_film_then_flies_then_is_said() {
        assert_eq!(phase(0.0, true), Phase::Plate, "let go: the film plays on the plate");
        assert_eq!(phase(1.19, true), Phase::Plate, "for 1.2 seconds");
        assert!(matches!(phase(1.2, true), Phase::Flight(share) if share < 0.01), "then it flies");
        assert!(
            matches!(phase(1.425, true), Phase::Flight(share) if (share - 0.5).abs() < 0.01),
            "half way after half the time"
        );
        assert!(
            matches!(phase(1.649, true), Phase::Flight(share) if share > 0.99),
            "almost there just before 1.65 seconds"
        );
        assert_eq!(phase(1.651, true), Phase::Done, "and arrived just after");
    }

    #[test]
    fn what_does_not_fly_is_over_when_the_plate_goes() {
        assert_eq!(phase(1.0, false), Phase::Plate, "its film plays too");
        assert_eq!(phase(1.2, false), Phase::Done, "then it is said at once");
    }

    #[test]
    fn the_flight_is_slow_at_both_ends() {
        assert!(eased(0.0).abs() < 0.001 && (eased(1.0) - 1.0).abs() < 0.001, "from start to end");
        assert!(eased(0.1) < 0.1 && eased(0.9) > 0.9, "slow to leave, slow to arrive");
        assert!((eased(0.5) - 0.5).abs() < 0.001, "fastest in the middle");
        assert!((eased(7.0) - 1.0).abs() < 0.001, "and never beyond");
    }

    #[test]
    fn the_plate_shows_what_came_of_the_file() {
        let name = || "Bog".to_owned();
        assert_eq!(verdict(&Notice::HabitatImported(name())), (Film::Import, KELP), "taken in");
        assert_eq!(verdict(&Notice::HabitatKnown(name())), (Film::Known, SPAWN), "there already");
        assert_eq!(verdict(&Notice::HabitatNotOne), (Film::Refused, EMBER), "no habitat");
        assert_eq!(verdict(&Notice::HabitatUnusable(None)), (Film::Refused, EMBER), "damaged");
    }
}
