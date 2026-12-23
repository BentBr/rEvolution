//! Drives the lab at a fixed tick rate and maps keys to playback controls.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;

use crate::lab::{Lab, Playback, Speed};
use crate::shell::{Notice, Screen, Shell};

/// Whole generations simulated per frame while fast-forwarding.
const GENERATIONS_PER_FRAME: u32 = 4;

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

/// What the pressed keys make of the playback state.
fn after_keys(mut playback: Playback, pressed: &[KeyCode]) -> Playback {
    for key in pressed {
        match key {
            // Space always ends fast-forward; otherwise it toggles the pause.
            KeyCode::Space if playback.fast => playback.fast = false,
            KeyCode::Space => playback.paused = !playback.paused,
            KeyCode::Digit6 => {
                playback.fast = !playback.fast;
                playback.paused = false;
            }
            other => {
                if let Some(speed) = speed_for(*other) {
                    playback.speed = speed;
                    playback.fast = false;
                }
            }
        }
    }
    playback
}

/// Run condition: an experiment exists and its screen is open.
pub(crate) fn playing(shell: Res<Shell>, lab: Option<Res<Lab>>) -> bool {
    shell.screen == Screen::Lab && lab.is_some()
}

pub(crate) fn advance(mut lab: ResMut<Lab>, playback: Res<Playback>) {
    if !playback.paused && !playback.fast {
        lab.advance(*playback);
    }
}

pub(crate) fn controls(keys: Res<ButtonInput<KeyCode>>, mut playback: ResMut<Playback>) {
    let pressed: Vec<KeyCode> = keys.get_just_pressed().copied().collect();
    let next = after_keys(*playback, &pressed);
    if next != *playback {
        *playback = next;
    }
}

pub(crate) fn fast_forward(
    mut lab: ResMut<Lab>,
    mut playback: ResMut<Playback>,
    mut shell: ResMut<Shell>,
) {
    if !playback.fast {
        return;
    }
    if let Some(record) = lab.fast_forward(GENERATIONS_PER_FRAME) {
        playback.fast = false;
        playback.paused = true;
        shell.notice = Some(Notice::AllSurvived(record.generation));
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

    #[test]
    fn space_toggles_the_pause() {
        let paused = after_keys(Playback::default(), &[KeyCode::Space]);
        assert!(paused.paused, "paused");
        assert!(!after_keys(paused, &[KeyCode::Space]).paused, "resumed");
    }

    #[test]
    fn six_toggles_fast_forward_and_lifts_the_pause() {
        let paused = Playback { paused: true, ..Playback::default() };
        let fast = after_keys(paused, &[KeyCode::Digit6]);
        assert!(fast.fast && !fast.paused, "fast-forward runs even from a pause: {fast:?}");
        assert!(!after_keys(fast, &[KeyCode::Digit6]).fast, "6 again stops it");
    }

    #[test]
    fn space_or_a_speed_key_ends_fast_forward() {
        let fast = Playback { fast: true, ..Playback::default() };
        let stopped = after_keys(fast, &[KeyCode::Space]);
        assert!(
            !stopped.fast && !stopped.paused,
            "Space stops fast-forward without pausing: {stopped:?}"
        );
        let watching = after_keys(fast, &[KeyCode::Digit3]);
        assert_eq!(
            (watching.fast, watching.speed),
            (false, Speed::X5),
            "a speed key goes back to watching"
        );
    }

    #[test]
    fn unrelated_keys_change_nothing() {
        assert_eq!(
            after_keys(Playback::default(), &[KeyCode::KeyQ, KeyCode::Enter]),
            Playback::default(),
            "ignored"
        );
    }
}
