//! Mouse input for the habitat creator: press, drag, release on the canvas.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;

use super::pointer::Pointer;
use crate::shell::{Screen, Shell};

pub(crate) fn input(
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    mut shell: ResMut<Shell>,
) {
    if shell.screen != Screen::Creator {
        return;
    }
    let Some(point) = pointer.habitat else { return };
    if mouse.just_pressed(MouseButton::Left) {
        if !pointer.over_ui {
            shell.creator.press(point);
        }
    } else if mouse.pressed(MouseButton::Left) && shell.creator.is_dragging() {
        shell.creator.drag_to(point);
    }
    if mouse.just_released(MouseButton::Left) && shell.creator.is_dragging() {
        shell.creator.release();
    }
}
