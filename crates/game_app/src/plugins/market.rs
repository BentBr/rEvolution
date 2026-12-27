//! Habitats and the store the game was started from: what it answers to an offer, and
//! what it has brought from other players.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use std::collections::BTreeSet;

use bevy::prelude::*;

use super::awards::Shop;
use super::effects::Store;
use crate::shell::Shell;
use crate::trade::{heard, take_in};

/// How long the store is left alone between two looks at what it has brought.
const BETWEEN_LOOKS: f32 = 3.0;

/// Lets the store work, every frame, and tells the player what it answered. Every few
/// seconds it also takes in the habitats of others that have arrived.
pub(crate) fn trade(
    time: Res<Time<Real>>,
    store: Res<Store>,
    mut shop: ResMut<Shop>,
    mut shell: ResMut<Shell>,
    mut seen: Local<BTreeSet<(u64, u64)>>,
    mut wait: Local<f32>,
) {
    let mut said = None;
    for news in shop.0.news() {
        said = Some(heard(&store.0, news));
    }
    *wait -= time.delta_secs();
    if shell.at_a_store() && *wait <= 0.0 {
        *wait = BETWEEN_LOOKS;
        let arrivals = shop.0.arrivals();
        said = take_in(&store.0, &arrivals, &shell.customs, &mut seen).or(said);
    }
    // Only then is the shell touched: a touched shell is drawn anew.
    if said.is_some() {
        shell.notice = said;
        shell.customs = store.0.habitats().unwrap_or_default();
    }
}
