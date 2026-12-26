//! Drives the lab at a fixed tick rate and maps keys to playback controls.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_opening::{Feature, Step as Opened};

use super::effects::Store;
use super::extinct::takeover;
use crate::lab::{Lab, Playback, Speed};
use crate::readout::Summary;
use crate::shell::{Screen, Shell};
use crate::worker::{Finished, Goal, Takeover, Worker};

/// The speed a number key selects, if any.
pub(crate) const fn speed_for(key: KeyCode) -> Option<Speed> {
    match key {
        KeyCode::Digit1 => Some(Speed::X1),
        KeyCode::Digit2 => Some(Speed::X3),
        KeyCode::Digit3 => Some(Speed::X5),
        KeyCode::Digit4 => Some(Speed::X10),
        KeyCode::Digit5 => Some(Speed::X20),
        // 6 and 7 fast-forward.
        KeyCode::Digit8 => Some(Speed::X50),
        KeyCode::Digit9 => Some(Speed::X100),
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
pub(crate) fn after_keys(mut playback: Playback, pressed: &[KeyCode]) -> Playback {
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

/// The fast-forward running on its own thread, and the counters it last reported.
/// While it exists the [`Lab`] is with the worker, not in the world.
#[derive(Debug, Resource)]
pub(crate) struct Forward {
    worker: Worker,
    pub(crate) summary: Summary,
}

/// Run condition: an experiment is on screen - here, or away fast-forwarding.
pub(crate) fn playing(
    shell: Res<Shell>,
    lab: Option<Res<Lab>>,
    forward: Option<Res<Forward>>,
) -> bool {
    shell.screen == Screen::Lab && (lab.is_some() || forward.is_some())
}

pub(crate) fn advance(lab: Option<ResMut<Lab>>, playback: Res<Playback>) {
    if let Some(mut lab) = lab
        && !playback.paused
        && !playback.fast
    {
        lab.advance(*playback);
    }
}

/// The part of the game a key of the run belongs to, if it is not there from the start.
pub(crate) const fn opened_by(key: KeyCode) -> Option<Feature> {
    match key {
        KeyCode::Digit4 | KeyCode::Digit5 | KeyCode::Digit8 | KeyCode::Digit9 => {
            Some(Feature::FastSpeeds)
        }
        KeyCode::Digit6 => Some(Feature::UntilAdapted),
        KeyCode::Digit7 => Some(Feature::SkipGenerations),
        _ => None,
    }
}

/// Whether a key does anything at this `step` of the opening. While a number is being
/// typed every key belongs to that number.
pub(crate) fn answers_at(step: Opened, key: KeyCode, typing: bool) -> bool {
    typing || opened_by(key).is_none_or(|feature| step.opens(feature))
}

pub(crate) fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    shell: Res<Shell>,
    mut playback: ResMut<Playback>,
) {
    let (step, typing) = (shell.step(), playback.entry.is_some());
    let pressed: Vec<KeyCode> =
        keys.get_just_pressed().copied().filter(|key| answers_at(step, *key, typing)).collect();
    let next = after_keys(*playback, &pressed);
    if next != *playback {
        *playback = next;
    }
}

/// What fast-forward needs this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Nothing,
    /// Hand the lab to a worker thread.
    Start,
    /// Show the worker's latest counters.
    Watch,
    /// Take the lab back: the goal is reached, the player stopped it or left the screen.
    Finish,
}

const fn step(wanted: bool, running: bool, done: bool) -> Step {
    match (wanted, running) {
        (true, true) if !done => Step::Watch,
        (_, true) => Step::Finish,
        (true, false) => Step::Start,
        (false, false) => Step::Nothing,
    }
}

/// Keeps the fast-forward worker in step with what the player asked for. Runs every
/// frame, also outside the lab screen: leaving it has to bring the lab back.
pub(crate) fn fast_forward(world: &mut World) {
    let playback = *world.resource::<Playback>();
    let on_screen = world.resource::<Shell>().screen == Screen::Lab;
    let done = world.get_resource::<Forward>().map(|forward| forward.worker.is_done());
    match step(playback.fast && on_screen, done.is_some(), done.unwrap_or(false)) {
        Step::Nothing => {}
        Step::Start => start(world, playback),
        Step::Watch => watch(world),
        Step::Finish => finish(world),
    }
}

fn start(world: &mut World, playback: Playback) {
    let locale = world.resource::<Shell>().locale;
    let Some(lab) = world.remove_resource::<Lab>() else {
        world.resource_mut::<Playback>().fast = false;
        return;
    };
    let takeover = world
        .get_resource::<Store>()
        .map_or(Takeover::Never, |store| takeover(world.resource::<Shell>(), &store.0));
    match Worker::start(lab, Goal::of(playback), takeover, locale) {
        Ok(worker) => {
            let summary = worker.status().summary;
            world.insert_resource(Forward { worker, summary });
        }
        Err(lab) => {
            // No thread to be had: the lab stays here and nothing is fast-forwarded.
            world.insert_resource(*lab);
            let mut stopped = world.resource_mut::<Playback>();
            stopped.fast = false;
            stopped.left = None;
        }
    }
}

fn watch(world: &mut World) {
    let Some(status) = world.get_resource::<Forward>().map(|forward| forward.worker.status())
    else {
        return;
    };
    if world.resource::<Playback>().left != status.left {
        world.resource_mut::<Playback>().left = status.left;
    }
    if let Some(mut forward) = world.get_resource_mut::<Forward>()
        && forward.summary != status.summary
    {
        forward.summary = status.summary;
    }
}

fn finish(world: &mut World) {
    let Some(forward) = world.remove_resource::<Forward>() else { return };
    let finished = forward.worker.finish();
    let mut playback = world.resource_mut::<Playback>();
    playback.fast = false;
    playback.left = None;
    playback.paused |= finished.as_ref().is_some_and(|finished| finished.notice.is_some());
    match finished {
        Some(Finished { lab, notice }) => {
            world.insert_resource(lab);
            if notice.is_some() {
                world.resource_mut::<Shell>().notice = notice;
            }
        }
        // The worker thread died and took the experiment with it: back to the menu.
        None => world.resource_mut::<Shell>().screen = Screen::MainMenu,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_keys_select_speeds() {
        assert_eq!(speed_for(KeyCode::Digit1), Some(Speed::X1), "1 is real time");
        assert_eq!(speed_for(KeyCode::Digit5), Some(Speed::X20), "5 is twenty times");
        assert_eq!(speed_for(KeyCode::Digit9), Some(Speed::X100), "9 is the fastest");
        assert_eq!(speed_for(KeyCode::Digit6), None, "6 and 7 fast-forward");
        assert_eq!(speed_for(KeyCode::Digit7), None, "6 and 7 fast-forward");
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

    #[test]
    fn the_worker_is_started_watched_and_called_back_as_the_player_asks() {
        assert_eq!(step(false, false, false), Step::Nothing, "watching: no worker needed");
        assert_eq!(step(true, false, false), Step::Start, "fast-forward asked for");
        assert_eq!(step(true, true, false), Step::Watch, "running: show its counters");
        assert_eq!(step(true, true, true), Step::Finish, "its goal is reached");
        assert_eq!(step(false, true, false), Step::Finish, "stopped, or the screen was left");
        assert_eq!(step(false, true, true), Step::Finish, "both at once");
    }

    fn world(playback: Playback) -> World {
        let config = domain_experiment::ExperimentConfig {
            habitat: domain_habitat::HabitatId::OpenPlain.into(),
            ..domain_experiment::ExperimentConfig::default()
        };
        let mut shell = Shell::unlocked(domain_i18n::Locale::En, &config);
        shell.screen = Screen::Lab;
        let mut world = World::new();
        world.insert_resource(shell);
        world.insert_resource(playback);
        world.insert_resource(Lab::new(1, config));
        world
    }

    #[test]
    fn a_counted_fast_forward_takes_the_lab_away_and_brings_it_back_paused() {
        let mut world = world(Playback { fast: true, left: Some(30), ..Playback::default() });
        fast_forward(&mut world);
        assert!(!world.contains_resource::<Lab>(), "the lab is with the worker");
        assert!(
            world.resource::<Forward>().summary.title.starts_with("Fast-forward: "),
            "counters to show from the first frame"
        );
        while world.contains_resource::<Forward>() {
            fast_forward(&mut world);
            std::thread::yield_now();
        }
        let generations = world.resource::<Lab>().experiment().chronicle().generations();
        assert_eq!(generations, 30, "exactly the generations asked for");
        let playback = *world.resource::<Playback>();
        assert_eq!(
            (playback.fast, playback.left, playback.paused),
            (false, None, true),
            "stopped and paused"
        );
        assert_eq!(
            world.resource::<Shell>().notice,
            Some(crate::shell::Notice::FastDone(30)),
            "and the player is told"
        );
    }

    #[test]
    fn stopping_or_leaving_the_screen_brings_the_lab_back_at_once() {
        let endless = Playback { fast: true, left: Some(u32::MAX), ..Playback::default() };
        let mut stopped = world(endless);
        fast_forward(&mut stopped);
        stopped.resource_mut::<Playback>().fast = false;
        fast_forward(&mut stopped);
        assert!(stopped.contains_resource::<Lab>(), "Space or 6: the lab is back");
        assert!(!stopped.resource::<Playback>().paused, "stopping does not pause");
        assert_eq!(stopped.resource::<Shell>().notice, None, "and announces nothing");

        let mut left = world(endless);
        fast_forward(&mut left);
        left.resource_mut::<Shell>().screen = Screen::Pause;
        fast_forward(&mut left);
        assert!(left.contains_resource::<Lab>(), "Esc: the lab is back before the menu needs it");
        assert!(!left.contains_resource::<Forward>(), "no worker keeps running");
        assert!(!left.resource::<Playback>().fast, "fast-forward is over");
    }

    #[test]
    fn without_a_lab_fast_forward_switches_itself_off() {
        let mut world = world(Playback { fast: true, ..Playback::default() });
        world.remove_resource::<Lab>();
        fast_forward(&mut world);
        assert!(!world.resource::<Playback>().fast, "nothing to fast-forward");
        assert!(!world.contains_resource::<Forward>(), "no worker started");
    }

    #[test]
    fn unrelated_keys_change_nothing() {
        assert_eq!(
            after_keys(Playback::default(), &[KeyCode::KeyQ, KeyCode::Enter]),
            Playback::default(),
            "ignored"
        );
    }

    #[test]
    fn a_key_answers_once_its_step_is_reached_and_always_while_a_number_is_typed() {
        let at = |step: Opened, key: KeyCode| answers_at(step, key, false);
        for key in [KeyCode::Space, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3] {
            assert!(at(Opened::Start, key), "{key:?} is there from the start");
        }
        for key in [KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit8, KeyCode::Digit9] {
            assert!(!at(Opened::Genes, key), "{key:?}: no faster than 5x before its step");
            assert!(at(Opened::Time, key), "{key:?}: from then on");
        }
        assert!(!at(Opened::Genes, KeyCode::Digit7), "no skipping yet");
        assert!(at(Opened::Time, KeyCode::Digit7), "skipping comes with the speeds");
        assert!(!at(Opened::Saves, KeyCode::Digit6), "until all survive: not yet");
        assert!(at(Opened::Habitats, KeyCode::Digit6), "with the other habitats");
        assert!(answers_at(Opened::Time, KeyCode::Digit6, true), "a 6 typed into a number");
    }
}
