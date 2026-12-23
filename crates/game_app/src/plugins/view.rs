//! Draws the habitat and one sprite per Evoly.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use domain_math::{Rect as Area, Vec2 as Point};

use crate::lab::Lab;

const EVOLY_SIZE: f32 = 8.0;
const Z_GROUND: f32 = -3.0;
const Z_ZONE: f32 = -2.0;
const Z_BARRIER: f32 = -1.0;
const Z_EVOLY: f32 = 0.0;

const GROUND: Color = Color::srgb(0.10, 0.12, 0.10);
const NURSERY: Color = Color::srgb(0.16, 0.22, 0.34);
const REFUGE: Color = Color::srgb(0.14, 0.34, 0.18);
const BARRIER: Color = Color::srgb(0.42, 0.40, 0.38);
const ROAMING: Color = Color::srgb(0.95, 0.80, 0.35);
const SHELTERED: Color = Color::srgb(0.45, 0.95, 0.55);

/// Index of the Evoly a sprite shows, within the generation on screen.
#[derive(Debug, Component)]
struct EvolySprite(usize);

/// Habitat coordinates to screen coordinates: the habitat is centred on the camera.
fn to_screen(point: Point, bounds: Area) -> (f32, f32) {
    let center = bounds.center();
    (point.x - center.x, point.y - center.y)
}

fn area_sprite(area: Area, bounds: Area, color: Color, z: f32) -> (Sprite, Transform) {
    let (x, y) = to_screen(area.center(), bounds);
    (
        Sprite::from_color(color, Vec2::new(area.width(), area.height())),
        Transform::from_xyz(x, y, z),
    )
}

fn setup(mut commands: Commands, lab: Res<Lab>) {
    let habitat = lab.experiment().habitat();
    let bounds = habitat.bounds();
    // Fit the whole habitat into the window whatever its size or aspect ratio.
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
            min_width: bounds.width(),
            min_height: bounds.height(),
        },
        ..OrthographicProjection::default_2d()
    };
    commands.spawn((Camera2d, Projection::Orthographic(projection)));
    commands.spawn(area_sprite(bounds, bounds, GROUND, Z_GROUND));
    commands.spawn(area_sprite(habitat.nursery(), bounds, NURSERY, Z_ZONE));
    commands.spawn(area_sprite(habitat.refuge(), bounds, REFUGE, Z_ZONE));
    for barrier in habitat.barriers() {
        commands.spawn(area_sprite(*barrier, bounds, BARRIER, Z_BARRIER));
    }
}

/// Keeps one sprite per Evoly: respawns them when a new generation starts, moves them otherwise.
fn sync(
    mut commands: Commands,
    lab: Res<Lab>,
    mut shown_generation: Local<u32>,
    mut sprites: Query<(Entity, &EvolySprite, &mut Transform, &mut Sprite)>,
) {
    let bounds = lab.experiment().habitat().bounds();
    let evolies = lab.generation().evolies();
    if *shown_generation != lab.generation_number() {
        *shown_generation = lab.generation_number();
        for (entity, ..) in &sprites {
            commands.entity(entity).despawn();
        }
        for (index, evoly) in evolies.iter().enumerate() {
            let (x, y) = to_screen(evoly.position(), bounds);
            commands.spawn((
                EvolySprite(index),
                Sprite::from_color(ROAMING, Vec2::splat(EVOLY_SIZE)),
                Transform::from_xyz(x, y, Z_EVOLY),
            ));
        }
        return;
    }
    for (_, marker, mut transform, mut sprite) in &mut sprites {
        if let Some(evoly) = evolies.get(marker.0) {
            let (x, y) = to_screen(evoly.position(), bounds);
            transform.translation = Vec3::new(x, y, Z_EVOLY);
            sprite.color = if evoly.is_sheltered() { SHELTERED } else { ROAMING };
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, sync);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_habitat_centre_maps_to_the_screen_origin() {
        let bounds = Area::new(Point::ZERO, Point::new(1600.0, 900.0));
        assert_eq!(to_screen(bounds.center(), bounds), (0.0, 0.0), "centre");
        assert_eq!(to_screen(Point::ZERO, bounds), (-800.0, -450.0), "south-west corner");
        assert_eq!(
            to_screen(Point::new(1600.0, 900.0), bounds),
            (800.0, 450.0),
            "north-east corner"
        );
    }
}
