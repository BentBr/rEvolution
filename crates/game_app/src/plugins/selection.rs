//! The selected Evoly: a click picks it, a ring marks it, the arrow keys walk its line.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_opening::Feature;

use super::pointer::Pointer;
use super::stage::to_world;
use super::view::{OnScreen, SelectionRing, Z_EVOLY};
use crate::lab::Lab;
use crate::shell::Shell;

/// How close to an Evoly a click has to be to select it, in habitat units.
const PICK_REACH: f32 = 16.0;

/// Puts the ring on the selected Evoly, and hides it while there is none.
pub(crate) fn mark_selected(
    scene: OnScreen,
    time: Res<Time>,
    mut rings: Query<(&mut Transform, &mut Visibility), With<SelectionRing>>,
) {
    let place = scene.lab().and_then(Lab::selected).map(|(_, evoly)| to_world(evoly.position()));
    for (mut transform, mut visibility) in &mut rings {
        *visibility = if place.is_some() { Visibility::Visible } else { Visibility::Hidden };
        if let Some((x, y)) = place {
            transform.translation = Vec3::new(x, y, Z_EVOLY + 2.0);
            transform.rotation = Quat::from_rotation_z(-0.6 * time.elapsed_secs());
        }
    }
}

/// A click on the habitat selects the Evoly under the pointer.
pub(crate) fn select(
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    shell: Res<Shell>,
    lab: Option<ResMut<Lab>>,
) {
    if let Some(mut lab) = lab
        && shell.shows(Feature::Inspector)
        && mouse.just_pressed(MouseButton::Left)
        && !pointer.over_ui
        && let Some(point) = pointer.habitat
    {
        lab.select_at(point, PICK_REACH);
    }
}

/// Arrow up and down step through the ancestors of the selected Evoly.
pub(crate) fn trace(keys: Res<ButtonInput<KeyCode>>, lab: Option<ResMut<Lab>>) {
    let Some(mut lab) = lab else { return };
    for (key, older) in [(KeyCode::ArrowUp, true), (KeyCode::ArrowDown, false)] {
        if keys.just_pressed(key) {
            lab.step_ancestor(older);
        }
    }
}
