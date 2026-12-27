//! The store the game is sold in, as the game sees it.
//!
//! The game runs without any store. Where one is there, it is told what the player has
//! achieved - and nothing in the game waits for an answer or goes wrong without one.
//! [`Storefront`] is that seam; [`Offline`] is the store that is not there. A real one
//! (Steam) becomes a second implementation behind a feature of this crate, and
//! [`connect`] chooses.

use std::fmt::Debug;

/// What the game tells the store it runs in.
pub trait Storefront: Debug + Send + Sync {
    /// The player has the achievement of this name (`AchievementId::api_name`). The
    /// game tells every achievement it knows at each start, and each new one when it
    /// is unlocked: hearing one twice must change nothing.
    fn unlock(&mut self, achievement: &str);
}

/// No store: the game was started on its own. Whatever it is told, nothing happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offline;

impl Storefront for Offline {
    fn unlock(&mut self, _achievement: &str) {}
}

/// The store this build of the game talks to: none.
#[must_use]
pub fn connect() -> Box<dyn Storefront> {
    Box::new(Offline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_store_the_game_is_heard_and_nothing_happens() {
        let mut store = connect();
        store.unlock("ABIOGENESIS");
        store.unlock("ABIOGENESIS");
        assert_eq!(format!("{store:?}"), "Offline", "this build talks to no store");
    }
}
