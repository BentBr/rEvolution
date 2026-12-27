//! Habitats and the store the game was started from: what it answers to an offer or to
//! a goodbye, and what it has brought from other players.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;

use super::awards::Shop;
use super::effects::Store;
use crate::shell::{Notice, Screen, Shell};
use crate::trade::{Farewell, Fetch, Seen, heard, looks, overdue};

/// The habitats the store was asked to stop bringing, until it has answered.
#[derive(Debug, Default, Resource)]
pub(crate) struct Parting(pub(crate) Vec<Farewell>);

/// Whether what was said is about a habitat that was to be removed.
const fn of_a_goodbye(said: &Notice) -> bool {
    matches!(said, Notice::HabitatUnsubscribed(_) | Notice::HabitatStillHere(..))
}

/// Lets the store work, every frame, and tells the player what it answered. At the
/// start of the game and whenever a list of habitats opens it also takes in the habitats
/// of others that the store has brought - beside the window, on a thread of its own -
/// and asks which of them it still brings.
pub(crate) fn trade(
    store: Res<Store>,
    time: Res<Time>,
    (mut shop, mut parting): (ResMut<Shop>, ResMut<Parting>),
    mut shell: ResMut<Shell>,
    mut seen: Local<Seen>,
    mut before: Local<Option<Screen>>,
    mut fetch: Local<Fetch>,
) {
    // Every answer is acted on, also several in one frame: each habitat that is gone
    // is taken off the creator's canvas, and the last one is what is said.
    let mut said: Vec<Notice> = shop
        .0
        .news()
        .into_iter()
        .filter_map(|news| heard(&store.0, &mut parting.0, news))
        .collect();
    if !parting.0.is_empty() {
        said.extend(overdue(&mut parting.0, time.delta_secs()));
    }
    let look = looks(*before, shell.screen);
    *before = Some(shell.screen);
    if look && shell.at_a_store() {
        let subscribed = shop.0.subscribed();
        // Only when something changed is the shell touched: a touched shell is drawn anew.
        if shell.subscribed != subscribed {
            shell.subscribed = subscribed;
        }
        if !fetch.is_running() {
            fetch.start(store.today(), shop.0.arrivals(), shell.customs.clone(), seen.clone());
        }
    }
    if let Some(brought) = fetch.finished() {
        *seen = brought.seen;
        if let Some(customs) = brought.customs {
            shell.customs = customs;
            shell.notice = brought.said;
        } else if brought.said.is_some() {
            shell.notice = brought.said;
        }
    }
    if !said.is_empty() {
        shell.customs = store.0.habitats().unwrap_or_default();
    }
    for answer in said {
        if of_a_goodbye(&answer) {
            shell.habitat_gone(answer);
        } else {
            shell.notice = Some(answer);
        }
    }
}
