//! Where the mouse pointer is, in habitat coordinates.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use domain_math::Vec2 as Point;

use super::stage::to_habitat;

#[derive(Debug, Default, Resource)]
pub(crate) struct Pointer {
    /// The habitat point under the pointer; `None` while it is outside the window.
    pub(crate) habitat: Option<Point>,
    /// Whether a menu is under the pointer, so a click belongs to it and not to the canvas.
    pub(crate) over_ui: bool,
}

pub(crate) fn track(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut pointer: ResMut<Pointer>,
) {
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    let world = cursor.and_then(|cursor| {
        let (camera, transform) = cameras.single().ok()?;
        camera.viewport_to_world_2d(transform, cursor).ok()
    });
    pointer.habitat = world.map(|world| to_habitat(world.x, world.y));
}
