//! The pool behind the main menu: a handful of large Evolies drifting east into the
//! refuge. They are decoration, not simulation: nothing here is an experiment.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_habitat::{STANDARD_HEIGHT, STANDARD_WIDTH};

use super::art::{Art, Pose, depth};
use crate::shell::{Screen, Shell};

/// Above the habitat, below nothing else: menus are drawn by the interface on top.
const Z_DRIFTER: f32 = 1.0;
/// How slowly a sheltered drifter goes on, compared to a swimming one.
const SHELTERED_PACE: f32 = 0.2;
/// Where the refuge of the pool begins, in world units east of the centre.
const REFUGE_WEST: f32 = 600.0;
/// Where a drifter that left in the east comes back in.
const RETURN_X: f32 = -200.0;
/// How far from the north and south edge a drifter turns back.
const MARGIN: f32 = 60.0;

/// Where each drifter starts: x, y, size (all in world units), heading in radians,
/// build (0 to 1) and speed in units per second.
const CROWD: [(f32, f32, f32, f32, f32, f32); 9] = [
    (60.0, 260.0, 230.0, -0.10, 0.5, 40.0),
    (330.0, 120.0, 300.0, 0.16, 0.9, 62.0),
    (10.0, -15.0, 180.0, 0.35, 0.1, 34.0),
    (300.0, -140.0, 200.0, -0.30, 0.5, 55.0),
    (75.0, -290.0, 250.0, 0.05, 0.5, 44.0),
    (460.0, 330.0, 160.0, 0.25, 0.1, 51.0),
    (670.0, -50.0, 240.0, -0.20, 0.5, 37.0),
    (690.0, -310.0, 180.0, 0.40, 0.9, 58.0),
    (650.0, 225.0, 170.0, -0.40, 0.1, 47.0),
];

/// One Evoly of the main menu.
#[derive(Debug, Clone, Copy, PartialEq, Component)]
pub(crate) struct Drifter {
    /// Counter-clockwise from east, in radians.
    heading: f32,
    speed: f32,
    build: f32,
    /// Keeps the crowd from beating their tails in step.
    offset: usize,
}

/// Whether a drifter at `x` has reached the refuge.
fn sheltered(x: f32) -> bool {
    x > REFUGE_WEST
}

/// Where a drifter is after `seconds`, and where it heads then: straight on, back from
/// the north and south edge, slowly once in the refuge, and in again from the west
/// after leaving in the east.
fn drifted(place: Vec2, heading: f32, speed: f32, seconds: f32) -> (Vec2, f32) {
    let slowed = if sheltered(place.x) { speed * SHELTERED_PACE } else { speed };
    let distance = slowed * seconds;
    let (north, east) = heading.sin_cos();
    let mut next = Vec2::new(east.mul_add(distance, place.x), north.mul_add(distance, place.y));
    let mut heading = heading;
    let limit = STANDARD_HEIGHT / 2.0 - MARGIN;
    if next.y.abs() > limit {
        next.y = next.y.clamp(-limit, limit);
        heading = -heading;
    }
    if next.x > STANDARD_WIDTH / 2.0 - MARGIN {
        next.x = RETURN_X;
    }
    (next, heading)
}

/// Shows the drifters on the main menu, moves them, and removes them everywhere else.
pub(crate) fn drift(
    mut commands: Commands,
    shell: Res<Shell>,
    art: Res<Art>,
    time: Res<Time>,
    mut crowd: Query<(Entity, &mut Drifter, &mut Transform, &mut Sprite)>,
) {
    if shell.screen != Screen::MainMenu {
        for (entity, ..) in &crowd {
            commands.entity(entity).despawn();
        }
        return;
    }
    if crowd.is_empty() {
        for (offset, (x, y, size, heading, build, speed)) in CROWD.into_iter().enumerate() {
            let pose = if sheltered(x) { Pose::Sheltered } else { Pose::Swimming };
            // The menu shows the first form: what comes later is for the player to find.
            let (image, atlas) = art.evoly(pose, (1, build), 0, offset);
            commands.spawn((
                Drifter { heading, speed, build, offset },
                Sprite {
                    image,
                    texture_atlas: Some(atlas),
                    custom_size: Some(Vec2::splat(size)),
                    ..default()
                },
                Transform::from_xyz(x, y, depth(Z_DRIFTER, offset))
                    .with_rotation(Quat::from_rotation_z(heading)),
            ));
        }
        return;
    }
    let millis = time.elapsed().as_millis();
    for (_, mut drifter, mut transform, mut sprite) in &mut crowd {
        let place = transform.translation.truncate();
        let (next, heading) = drifted(place, drifter.heading, drifter.speed, time.delta_secs());
        drifter.heading = heading;
        transform.translation = next.extend(depth(Z_DRIFTER, drifter.offset));
        transform.rotation = Quat::from_rotation_z(heading);
        let pose = if sheltered(next.x) { Pose::Sheltered } else { Pose::Swimming };
        let (image, atlas) = art.evoly(pose, (1, drifter.build), millis, drifter.offset);
        sprite.image = image;
        sprite.texture_atlas = Some(atlas);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drifter_swims_where_it_faces() {
        let (next, heading) = drifted(Vec2::new(0.0, 0.0), 0.0, 50.0, 2.0);
        assert!((next - Vec2::new(100.0, 0.0)).length() < 0.01, "east at 50 a second: {next}");
        assert!(heading.abs() < f32::EPSILON, "and keeps its heading");
    }

    #[test]
    fn a_drifter_turns_back_at_the_north_and_south_edge() {
        let limit = STANDARD_HEIGHT / 2.0 - MARGIN;
        let (north, heading) = drifted(Vec2::new(0.0, limit - 1.0), 0.5, 50.0, 1.0);
        assert!(north.y <= limit, "it stays inside: {north}");
        assert!((heading + 0.5).abs() < 1e-6, "and now heads south-east: {heading}");
        let (south, turned) = drifted(Vec2::new(0.0, 1.0 - limit), -0.5, 50.0, 1.0);
        assert!(south.y >= -limit, "the same in the south: {south}");
        assert!((turned - 0.5).abs() < 1e-6, "north-east: {turned}");
    }

    #[test]
    fn a_drifter_slows_down_in_the_refuge_and_comes_back_in_from_the_west() {
        let (inside, _) = drifted(Vec2::new(REFUGE_WEST + 10.0, 0.0), 0.0, 50.0, 1.0);
        assert!((inside.x - (REFUGE_WEST + 20.0)).abs() < 0.01, "a fifth of its pace: {inside}");
        let edge = STANDARD_WIDTH / 2.0 - MARGIN;
        let (back, _) = drifted(Vec2::new(edge - 1.0, 30.0), 0.0, 50.0, 1.0);
        assert!((back.x - RETURN_X).abs() < 0.01, "it starts again further west: {back}");
        assert!((back.y - 30.0).abs() < 0.01, "at the same height: {back}");
    }

    #[test]
    fn the_crowd_starts_inside_the_pool_and_heads_east() {
        let open = domain_habitat::HabitatId::OpenPlain.build();
        let refuge_west = open.refuge().center().x - open.refuge().width() / 2.0;
        assert!(
            (refuge_west - STANDARD_WIDTH / 2.0 - REFUGE_WEST).abs() < 0.01,
            "the refuge of the pool begins where the drifters slow down: {refuge_west}"
        );
        for (x, y, size, heading, build, speed) in CROWD {
            assert!(x.abs() < STANDARD_WIDTH / 2.0 && y.abs() < STANDARD_HEIGHT / 2.0 - MARGIN);
            assert!(heading.abs() < 1.0, "roughly east: {heading}");
            assert!(size > 100.0 && speed > 0.0 && (0.0..=1.0).contains(&build), "{size} {speed}");
        }
    }
}
