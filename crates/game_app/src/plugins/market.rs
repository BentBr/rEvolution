//! Habitats and the store the game was started from: what it answers to an offer, and
//! what it has brought from other players.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;

use super::awards::Shop;
use super::effects::Store;
use crate::shell::{Screen, Shell};
use crate::trade::{Fetch, Seen, heard, looks};

/// Lets the store work, every frame, and tells the player what it answered. At the
/// start of the game and whenever a list of habitats opens it also takes in the habitats
/// of others that the store has brought - beside the window, on a thread of its own.
pub(crate) fn trade(
    store: Res<Store>,
    mut shop: ResMut<Shop>,
    mut shell: ResMut<Shell>,
    mut seen: Local<Seen>,
    mut before: Local<Option<Screen>>,
    mut fetch: Local<Fetch>,
) {
    let mut said = None;
    for news in shop.0.news() {
        said = Some(heard(&store.0, news));
    }
    let look = looks(*before, shell.screen);
    *before = Some(shell.screen);
    if look && shell.at_a_store() && !fetch.is_running() {
        fetch.start(store.0.clone(), shop.0.arrivals(), shell.customs.clone(), seen.clone());
    }
    // Only when there is something to say is the shell touched: a touched shell is
    // drawn anew.
    if let Some(brought) = fetch.finished() {
        *seen = brought.seen;
        if let Some(customs) = brought.customs {
            shell.customs = customs;
            shell.notice = brought.said;
        } else if brought.said.is_some() {
            shell.notice = brought.said;
        }
    }
    if said.is_some() {
        shell.notice = said;
        shell.customs = store.0.habitats().unwrap_or_default();
    }
}
