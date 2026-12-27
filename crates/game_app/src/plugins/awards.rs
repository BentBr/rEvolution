//! Unlocks achievements while an experiment runs, after one was loaded, and for what
//! the player does beyond one experiment.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use chrono::{Datelike, Local as Clock, Timelike};
use domain_achievements::{LONG_TERM_SECONDS, Player, Trade};
use domain_i18n::DateTime;
use infra_store::Storefront;

use super::effects::Store;
use super::playback::Forward;
use super::toast::Toasts;
use crate::lab::{Lab, Playback};
use crate::session::{Watch, earned_now, note_own, note_progress, unlock};
use crate::shell::{Screen, Shell};
use crate::trade::told;

/// The local date and time right now, for the record of when something was unlocked.
/// `None` only for a clock outside the years 0 to 65535.
pub(crate) fn now() -> Option<DateTime> {
    #[expect(
        clippy::disallowed_methods,
        reason = "when an achievement was unlocked is a fact about the player's day; \
                  it never reaches the simulation"
    )]
    let clock = Clock::now();
    let part = |value: u32| u8::try_from(value).ok();
    DateTime::new(
        u16::try_from(clock.year()).ok()?,
        part(clock.month())?,
        part(clock.day())?,
        part(clock.hour())?,
        part(clock.minute())?,
        part(clock.second())?,
    )
}

/// How long the simulation has been running without a pause, in microseconds of the
/// window's time. It is a fact about the player's patience and never reaches the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Resource)]
pub(crate) struct Unpaused(u64);

impl Unpaused {
    /// Whole seconds so far.
    fn seconds(self) -> u32 {
        u32::try_from(self.0.checked_div(1_000_000).unwrap_or(0)).unwrap_or(u32::MAX)
    }
}

/// Whether generations are being simulated right now: an experiment is on screen, it
/// is not paused, and no dialog is in front of it. Fast-forward counts.
pub(crate) const fn simulating(screen: Screen, playback: Playback, experiment: bool) -> bool {
    experiment
        && matches!(screen, Screen::Lab)
        && (playback.fast || !playback.paused)
        && playback.entry.is_none()
}

/// The time without a pause after a frame of `delta` microseconds: it grows while
/// `simulating` and starts over as soon as it stops.
pub(crate) const fn counted(before: u64, simulating: bool, delta: u64) -> u64 {
    if simulating { before.saturating_add(delta) } else { 0 }
}

/// Counts the time the simulation runs without a pause.
pub(crate) fn clock(
    time: Res<Time>,
    shell: Res<Shell>,
    playback: Res<Playback>,
    lab: Option<Res<Lab>>,
    forward: Option<Res<Forward>>,
    mut unpaused: ResMut<Unpaused>,
) {
    let running = simulating(shell.screen, *playback, lab.is_some() || forward.is_some());
    let delta = u64::try_from(time.delta().as_micros()).unwrap_or(0);
    let next = counted(unpaused.0, running, delta);
    if next != unpaused.0 {
        unpaused.0 = next;
    }
}

/// What decides whether there is anything new to check.
type Checked = (Option<(u32, u32)>, (usize, Option<Trade>), bool);

/// The store the game was started from, if any: it is told what the player achieves.
#[derive(Debug, Resource)]
pub(crate) struct Shop(pub(crate) Box<dyn Storefront>);

/// At the start the store hears every achievement the player has: what was unlocked
/// without it, or before it knew the game, is there from then on.
pub(crate) fn greet(shell: Res<Shell>, mut shop: ResMut<Shop>) {
    told(shop.0.as_mut(), shell.achievements.keys().copied());
}

/// Checks what was earned - once per finished generation, per saved habitat and when
/// the hour is full - and announces what was unlocked in the pop-up, one after the other.
pub(crate) fn record(
    lab: Option<Res<Lab>>,
    (store, mut shop): (Res<Store>, ResMut<Shop>),
    unpaused: Res<Unpaused>,
    mut shell: ResMut<Shell>,
    mut toasts: ResMut<Toasts>,
    mut watch: Local<Watch>,
    mut checked: Local<Option<Checked>>,
) {
    let generation = lab.as_deref().map(|lab| (lab.id(), lab.experiment().upcoming_generation()));
    let hour = unpaused.seconds() >= LONG_TERM_SECONDS;
    let key = (generation, (shell.customs.len(), shell.trade()), hour);
    if *checked == Some(key) {
        return;
    }
    *checked = Some(key);
    let on_screen = lab.as_deref();
    let progress = on_screen.map(|seen| watch.follow(seen.id(), seen.experiment().chronicle()));
    let mut career = shell.career.clone();
    if let (Some(seen), Some(progress)) = (on_screen, progress.as_ref())
        && note_progress(&store.0, &mut career, seen.experiment(), progress)
    {
        shell.career = career;
    }
    if let Some(seen) = on_screen {
        note_own(&store.0, &mut shell.customs, seen.experiment());
    }
    let (mastered, opened) = shell.standing();
    let player = Player {
        habitats: shell.built(),
        adapted: shell.career.adapted.len(),
        unpaused_seconds: unpaused.seconds(),
        mastered,
        opened,
        store: shell.trade(),
    };
    let mut known = shell.achievements.clone();
    let earned = earned_now(progress.as_ref(), &player, &known);
    let fresh = unlock(&store.0, &mut known, &earned, now());
    if !fresh.is_empty() {
        shell.achievements = known;
        told(shop.0.as_mut(), fresh.iter().copied());
        toasts.announce(&fresh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unpaused_experiment_on_screen_counts_as_simulating() {
        let watching = Playback::default();
        assert!(simulating(Screen::Lab, watching, true), "watching");
        let fast = Playback { fast: true, paused: true, ..watching };
        assert!(simulating(Screen::Lab, fast, true), "fast-forward counts, whatever came before");
        assert!(!simulating(Screen::Lab, Playback { paused: true, ..watching }, true), "paused");
        assert!(!simulating(Screen::Pause, watching, true), "behind the pause menu");
        assert!(!simulating(Screen::SaveDialog, watching, true), "behind a dialog");
        assert!(!simulating(Screen::MainMenu, watching, false), "in the menu");
        assert!(!simulating(Screen::Lab, watching, false), "no experiment");
        let asked = Playback { entry: Some(5), ..watching };
        assert!(!simulating(Screen::Lab, asked, true), "while a number is being typed");
    }

    #[test]
    fn the_time_without_a_pause_grows_and_starts_over() {
        let mut micros = 0;
        for _ in 0..120 {
            micros = counted(micros, true, 500_000);
        }
        assert_eq!(Unpaused(micros).seconds(), 60, "a minute of half-second frames");
        assert_eq!(counted(micros, false, 500_000), 0, "a pause: it starts over");
        assert_eq!(Unpaused(3_599_999_999).seconds(), 3_599, "just short of the hour");
        assert_eq!(Unpaused(3_600_000_000).seconds(), LONG_TERM_SECONDS, "the hour");
        assert_eq!(counted(u64::MAX, true, 5), u64::MAX, "it never wraps around");
    }
}
