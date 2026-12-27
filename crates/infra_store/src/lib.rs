//! The store the game is sold in, as the game sees it.
//!
//! The game runs without any store. Where one is there, it is told what the player has
//! achieved, it takes the habitats the player shares and brings those of others - and
//! nothing in the game waits for an answer or goes wrong without one.
//! [`Storefront`] is that seam; [`Offline`] is the store that is not there. Steam is a
//! second implementation behind the feature `steam`, and [`connect`] chooses.

use std::fmt::Debug;
use std::path::PathBuf;

#[cfg(feature = "steam")]
mod steam;

/// A habitat the player offers to the other players of the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// Its name, which is also what the store calls it.
    pub name: String,
    /// What the player wrote about it.
    pub description: String,
    /// A folder that holds the habitat file and nothing else.
    pub folder: PathBuf,
    /// Its picture.
    pub picture: PathBuf,
    /// What the store called it when it was offered before: it is then renewed, not
    /// offered a second time.
    pub item: Option<u64>,
}

/// What the store has to say about an [`Offer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    /// The habitat of this name is at the store, as `item`. With `terms_open` the
    /// player has yet to accept the store's terms before others see it.
    Published { name: String, item: u64, terms_open: bool },
    /// The store did not take the habitat of this name.
    Refused { name: String },
    /// The player asked to be rid of `item`: with `done` the store no longer brings it,
    /// without, it could not be reached or said no.
    Unsubscribed { item: u64, done: bool },
}

/// A habitat of somebody else that the store has brought to this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    /// What the store calls it.
    pub item: u64,
    /// The folder it lies in. Whatever is in there is a file from anywhere.
    pub folder: PathBuf,
    /// When the store put it there: another number once its maker has changed it.
    pub stamp: u64,
}

/// What the game tells the store it runs in, and what it hears from it.
pub trait Storefront: Debug + Send + Sync {
    /// The player has the achievement of this name (`AchievementId::api_name`). The
    /// game tells every achievement it knows at each start, and each new one when it
    /// is unlocked: hearing one twice must change nothing.
    fn unlock(&mut self, achievement: &str);

    /// Whether habitats go to other players and come from them through this store.
    fn shares_habitats(&self) -> bool {
        false
    }

    /// Offers a habitat to the other players. The answer comes later, with [`news`].
    ///
    /// [`news`]: Storefront::news
    fn publish(&mut self, offer: Offer) {
        drop(offer);
    }

    /// What the store has answered since the last call. Called often: this is also
    /// where a store does its own work.
    fn news(&mut self) -> Vec<News> {
        Vec::new()
    }

    /// Every habitat of others the player has asked the store for and that is on this
    /// machine now - all of them, each time.
    fn arrivals(&mut self) -> Vec<Arrival> {
        Vec::new()
    }

    /// What the store calls every habitat the player has asked it for, whether it is
    /// on this machine yet or not. Answers at once.
    fn subscribed(&self) -> Vec<u64> {
        Vec::new()
    }

    /// The player no longer wants `item` brought. The answer comes later, with
    /// [`news`], as [`News::Unsubscribed`]: until it says `done`, nothing may be
    /// deleted, or the store brings the habitat back.
    ///
    /// [`news`]: Storefront::news
    fn unsubscribe(&mut self, _item: u64) {}
}

/// No store: the game was started on its own. Whatever it is told, nothing happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offline;

impl Storefront for Offline {
    fn unlock(&mut self, _achievement: &str) {}
}

/// The store this start of the game talks to: Steam, in a build for Steam that was
/// started from it - otherwise none.
#[must_use]
pub fn connect() -> Box<dyn Storefront> {
    #[cfg(feature = "steam")]
    if let Some(steam) = steam::Steam::start() {
        return Box::new(steam);
    }
    Box::new(Offline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_store_the_game_is_heard_and_nothing_happens() {
        let mut store = Offline;
        store.unlock("ABIOGENESIS");
        store.unlock("ABIOGENESIS");
        assert!(!store.shares_habitats(), "no store, no habitats of others");
        store.publish(Offer {
            name: "Bog".to_owned(),
            description: String::new(),
            folder: PathBuf::from("nowhere"),
            picture: PathBuf::from("nowhere.png"),
            item: None,
        });
        assert_eq!(store.news(), [], "an offer to nobody has no answer");
        assert_eq!(store.arrivals(), [], "and nothing arrives");
        assert_eq!(store.subscribed(), [], "nothing is asked for");
        store.unsubscribe(7);
        assert_eq!(store.news(), [], "and nobody answers a goodbye either");
    }

    #[test]
    fn a_game_started_on_its_own_talks_to_no_store() {
        // No Steam runs where the tests run: also a build for Steam falls back.
        assert!(!connect().shares_habitats(), "started on its own");
    }
}
