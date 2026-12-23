//! Drives the lab at a fixed tick rate and maps keys to playback controls.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_experiment::{ExperimentConfig, TICKS_PER_SECOND};

use crate::lab::{Lab, Playback, Speed};

/// The speed a number key selects, if any.
const fn speed_for(key: KeyCode) -> Option<Speed> {
    match key {
        KeyCode::Digit1 => Some(Speed::X1),
        KeyCode::Digit2 => Some(Speed::X3),
        KeyCode::Digit3 => Some(Speed::X5),
        KeyCode::Digit4 => Some(Speed::X10),
        KeyCode::Digit5 => Some(Speed::X20),
        _ => None,
    }
}

fn advance(mut lab: ResMut<Lab>, playback: Res<Playback>) {
    lab.advance(*playback);
}

fn controls(keys: Res<ButtonInput<KeyCode>>, mut playback: ResMut<Playback>) {
    if keys.just_pressed(KeyCode::Space) {
        playback.paused = !playback.paused;
    }
    if let Some(speed) = keys.get_just_pressed().copied().find_map(speed_for) {
        playback.speed = speed;
    }
}

pub(crate) fn plugin(config: ExperimentConfig) -> impl Fn(&mut App) {
    move |app: &mut App| {
        app.insert_resource(Lab::new(config))
            .init_resource::<Playback>()
            .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
            .add_systems(FixedUpdate, advance)
            .add_systems(Update, controls);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_keys_select_speeds() {
        assert_eq!(speed_for(KeyCode::Digit1), Some(Speed::X1), "1 is real time");
        assert_eq!(speed_for(KeyCode::Digit5), Some(Speed::X20), "5 is the fastest");
        assert_eq!(speed_for(KeyCode::KeyA), None, "other keys do nothing");
    }
}
