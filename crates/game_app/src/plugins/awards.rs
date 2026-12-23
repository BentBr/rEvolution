//! Unlocks achievements while an experiment runs or after one was loaded.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use chrono::{Datelike, Local as Clock, Timelike};
use domain_i18n::DateTime;

use super::effects::Store;
use crate::lab::Lab;
use crate::session::unlock;
use crate::shell::{Notice, Shell};

/// The local date and time right now, for the record of when something was unlocked.
/// `None` only for a clock outside the years 0 to 65535.
fn now() -> Option<DateTime> {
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

/// Checks the chronicle once per finished generation and announces what was unlocked.
pub(crate) fn record(
    lab: Option<Res<Lab>>,
    store: Res<Store>,
    mut shell: ResMut<Shell>,
    mut checked: Local<Option<(u32, u32)>>,
) {
    let key = lab.as_deref().map(|lab| (lab.id(), lab.experiment().upcoming_generation()));
    if *checked == key {
        return;
    }
    *checked = key;
    let Some(lab) = lab else { return };
    let mut known = shell.achievements.clone();
    let fresh = unlock(&store.0, &mut known, lab.experiment().chronicle(), now());
    if let Some(first) = fresh.first() {
        shell.achievements = known;
        // The message that fast-forward reached its goal stays; it says more.
        if !matches!(shell.notice, Some(Notice::AllSurvived(_))) {
            shell.notice = Some(Notice::Unlocked(*first));
        }
    }
}
