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

/// The most generations one fast-forward can be asked for.
const ENTRY_LIMIT: u32 = 1_000_000;

/// The digit a key types, if any.
const fn digit(key: KeyCode) -> Option<u32> {
    match key {
        KeyCode::Digit0 | KeyCode::Numpad0 => Some(0),
        KeyCode::Digit1 | KeyCode::Numpad1 => Some(1),
        KeyCode::Digit2 | KeyCode::Numpad2 => Some(2),
        KeyCode::Digit3 | KeyCode::Numpad3 => Some(3),
        KeyCode::Digit4 | KeyCode::Numpad4 => Some(4),
        KeyCode::Digit5 | KeyCode::Numpad5 => Some(5),
        KeyCode::Digit6 | KeyCode::Numpad6 => Some(6),
        KeyCode::Digit7 | KeyCode::Numpad7 => Some(7),
        KeyCode::Digit8 | KeyCode::Numpad8 => Some(8),
        KeyCode::Digit9 | KeyCode::Numpad9 => Some(9),
        _ => None,
    }
}

/// A key while the number of generations is being typed: `entry` is what stands there.
fn typed(mut playback: Playback, entry: u32, key: KeyCode) -> Playback {
    playback.entry = match key {
        KeyCode::Enter | KeyCode::NumpadEnter => {
            if entry > 0 {
                playback.fast = true;
                playback.left = Some(entry);
                playback.paused = false;
            }
            None
        }
        KeyCode::Backspace => Some(entry / 10),
        KeyCode::Escape | KeyCode::Space => None,
        // 7 opened the question; on an empty answer it closes it again.
        KeyCode::Digit7 if entry == 0 => None,
        other => Some(digit(other).map_or(entry, |digit| {
            entry.saturating_mul(10).saturating_add(digit).min(ENTRY_LIMIT)
        })),
    };
    playback
}

/// What the pressed keys make of the playback state.
fn after_keys(mut playback: Playback, pressed: &[KeyCode]) -> Playback {
    for key in pressed {
        if let Some(entry) = playback.entry {
            playback = typed(playback, entry, *key);
            continue;
        }
        match key {
            // Space always ends fast-forward; otherwise it toggles the pause.
            KeyCode::Space if playback.fast => playback.fast = false,
            KeyCode::Space => playback.paused = !playback.paused,
            KeyCode::Digit6 => {
                playback.fast = !playback.fast;
                playback.left = None;
                playback.paused = false;
            }
            KeyCode::Digit7 => {
                playback.fast = false;
                playback.entry = Some(0);
            }
            other => {
                if let Some(speed) = speed_for(*other) {
                    playback.speed = speed;
                    playback.fast = false;
                }
            }
        }
    }
    if !playback.fast {
        playback.left = None;
    }
    playback
}

/// One frame of fast-forward: a few generations, and what to tell the player if that
/// was the end of it - every Evoly survived, or the asked-for generations are done.
fn forward(lab: &mut Lab, playback: &mut Playback) -> Option<Notice> {
    let notice = match playback.left {
        None => Notice::AllSurvived(lab.fast_forward(GENERATIONS_PER_FRAME)?.generation),
        Some(left) => {
            let now = left.min(GENERATIONS_PER_FRAME);
            let last = lab.skip(now);
            let rest = left.saturating_sub(now);
            if rest > 0 {
                playback.left = Some(rest);
                return None;
            }
            Notice::FastDone(last.map_or(0, |record| record.generation))
        }
    };
    playback.fast = false;
    playback.left = None;
    playback.paused = true;
    Some(notice)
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
    if let Some(notice) = forward(&mut lab, &mut playback) {
        shell.notice = Some(notice);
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
    fn seven_asks_for_a_number_of_generations_and_enter_starts() {
        let asking = after_keys(Playback::default(), &[KeyCode::Digit7]);
        assert_eq!(asking.entry, Some(0), "7 opens the question: {asking:?}");
        let typing = after_keys(asking, &[KeyCode::Digit2, KeyCode::Numpad5, KeyCode::Digit0]);
        assert_eq!(typing.entry, Some(250), "digits are the number, not speeds or 6");
        assert_eq!(typing.speed, Playback::default().speed, "the speed did not change");
        assert!(!typing.fast, "nothing runs before Enter");
        let corrected = after_keys(typing, &[KeyCode::Backspace, KeyCode::KeyQ]);
        assert_eq!(corrected.entry, Some(25), "Backspace removes a digit, other keys nothing");
        let started = after_keys(corrected, &[KeyCode::Enter]);
        assert_eq!(
            (started.fast, started.left, started.entry),
            (true, Some(25), None),
            "Enter starts a counted fast-forward"
        );
        let stopped = after_keys(started, &[KeyCode::Space]);
        assert_eq!(
            (stopped.fast, stopped.left),
            (false, None),
            "Space stops and forgets the count"
        );
    }

    #[test]
    fn the_question_can_be_left_without_starting_anything() {
        let asking = after_keys(Playback::default(), &[KeyCode::Digit7]);
        for key in [KeyCode::Escape, KeyCode::Space, KeyCode::Digit7, KeyCode::Enter] {
            let left = after_keys(asking, &[key]);
            assert_eq!(left, Playback::default(), "{key:?} on an empty answer changes nothing");
        }
        let many = after_keys(asking, &[KeyCode::Digit9; 12]);
        assert_eq!(many.entry, Some(ENTRY_LIMIT), "the number is capped");
        let from_fast =
            after_keys(Playback { fast: true, ..Playback::default() }, &[KeyCode::Digit7]);
        assert!(
            !from_fast.fast && from_fast.entry == Some(0),
            "7 interrupts a running fast-forward"
        );
    }

    fn lab() -> Lab {
        let config = domain_experiment::ExperimentConfig {
            habitat: domain_habitat::HabitatId::OpenPlain.into(),
            ..domain_experiment::ExperimentConfig::default()
        };
        Lab::new(1, config)
    }

    #[test]
    fn a_counted_fast_forward_runs_its_generations_then_pauses_and_says_so() {
        let mut lab = lab();
        let mut playback = Playback { fast: true, left: Some(10), ..Playback::default() };
        assert_eq!(forward(&mut lab, &mut playback), None, "four of ten done: still running");
        assert_eq!(playback.left, Some(6), "six to go");
        assert_eq!(forward(&mut lab, &mut playback), None, "eight of ten");
        let notice = forward(&mut lab, &mut playback);
        assert_eq!(notice, Some(Notice::FastDone(10)), "the tenth generation ends it");
        assert_eq!(
            (playback.fast, playback.left, playback.paused),
            (false, None, true),
            "stopped and paused"
        );
        assert_eq!(lab.experiment().chronicle().generations(), 10, "exactly ten were simulated");
    }

    #[test]
    fn fast_forward_without_a_count_stops_when_all_survive() {
        let mut lab = lab();
        let mut playback = Playback { fast: true, ..Playback::default() };
        let notice = (0..200).find_map(|_| forward(&mut lab, &mut playback));
        assert!(
            matches!(notice, Some(Notice::AllSurvived(_))),
            "the open plain is adapted to: {notice:?}"
        );
        assert!(!playback.fast && playback.paused, "stopped and paused: {playback:?}");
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
