//! The game and the store it was started from: what it tells the store, what it offers
//! it, what the store answers and what it brings. The file work behind `plugins/market.rs`.

use std::collections::BTreeSet;

use domain_achievements::AchievementId;
use infra_persistence::{Imported, Library, Palette, SavedHabitat};
use infra_store::{Arrival, News, Offer, Storefront};

use crate::shell::{Fault, Notice};

/// Tells the store the game runs in that the player has these achievements, each by
/// the name the store knows it by.
pub(crate) fn told(
    store: &mut dyn Storefront,
    achievements: impl IntoIterator<Item = AchievementId>,
) {
    for achievement in achievements {
        store.unlock(achievement.api_name());
    }
}

/// Lays the saved habitat `name` out and offers it to the players of the store. What
/// the store says comes later, with [`heard`].
pub(crate) fn offer_habitat(
    library: &Library,
    store: &mut dyn Storefront,
    name: &str,
    palette: &Palette,
) -> Notice {
    match library.stage_habitat(name, palette) {
        Ok(staged) => {
            let said = Notice::HabitatPublishing(staged.name.clone());
            store.publish(Offer {
                name: staged.name,
                description: staged.description,
                folder: staged.folder,
                picture: staged.picture,
                item: staged.item,
            });
            said
        }
        Err(error) => Notice::SaveFailed(Fault::from(&error)),
    }
}

/// What the store answered to an offer: a habitat it took keeps the store's name for
/// it, so that sharing it again renews it.
pub(crate) fn heard(library: &Library, news: News) -> Notice {
    match news {
        News::Published { name, item, terms_open } => {
            // Best effort: without the note the next sharing makes a second item.
            drop(library.note_shared(&name, item));
            if terms_open { Notice::HabitatTermsOpen(name) } else { Notice::HabitatPublished(name) }
        }
        News::Refused { name } => Notice::HabitatRefused(name),
    }
}

/// Takes in what the store has brought - each delivery once (`seen`: the item and when
/// it was put there), and never an item the player shared themselves (`own`). An item
/// that came before and was changed by its maker renews the habitat it became. Says what came in last, or what went wrong last;
/// nothing when all of it was known.
pub(crate) fn take_in(
    library: &Library,
    arrivals: &[Arrival],
    own: &[SavedHabitat],
    seen: &mut BTreeSet<(u64, u64)>,
) -> Option<Notice> {
    let mut said = None;
    for arrival in arrivals {
        let mine = own.iter().any(|saved| !saved.imported && saved.item == Some(arrival.item));
        if mine || !seen.insert((arrival.item, arrival.stamp)) {
            continue;
        }
        match library.import_delivery(&arrival.folder, arrival.item) {
            Ok(Imported::Added(name)) => said = Some(Notice::HabitatImported(name)),
            Ok(Imported::Renewed(name)) => said = Some(Notice::HabitatRenewed(name)),
            Ok(Imported::Known(_)) => {}
            Err(error) => said = Some(Notice::LoadFailed(Fault::from(&error))),
        }
    }
    said
}

#[cfg(test)]
mod tests {
    use std::fs;

    use domain_habitat::HabitatId;

    use super::*;

    const fn palette() -> Palette {
        Palette {
            around: [0; 3],
            ground: [1; 3],
            impediment: [2; 3],
            tar_pit: [3; 3],
            nursery: [4; 3],
            refuge: [5; 3],
            barrier: [6; 3],
        }
    }

    /// A store that takes every offer as item 77 and brings what it was given.
    #[derive(Debug, Default)]
    struct Market {
        offers: Vec<Offer>,
        answers: Vec<News>,
    }

    impl Storefront for Market {
        fn unlock(&mut self, _achievement: &str) {}

        fn shares_habitats(&self) -> bool {
            true
        }

        fn publish(&mut self, offer: Offer) {
            let name = offer.name.clone();
            self.offers.push(offer);
            self.answers.push(News::Published { name, item: 77, terms_open: false });
        }

        fn news(&mut self) -> Vec<News> {
            std::mem::take(&mut self.answers)
        }
    }

    #[test]
    fn a_habitat_goes_to_the_store_and_one_of_somebody_else_comes_from_it() {
        let dir = std::env::temp_dir().join(format!("revolution-trade-{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        let (mine, theirs) = (Library::new(dir.join("mine")), Library::new(dir.join("theirs")));
        mine.save_habitat("My Bog", "wet", &HabitatId::TheMire.build()).unwrap();
        let mut store = Market::default();

        let missing = offer_habitat(&mine, &mut store, "No Such", &palette());
        assert!(matches!(missing, Notice::SaveFailed(_)), "nothing saved under that name");
        assert!(store.offers.is_empty(), "and nothing offered");

        let said = offer_habitat(&mine, &mut store, "My Bog", &palette());
        assert_eq!(said, Notice::HabitatPublishing("My Bog".to_owned()), "on its way");
        assert_eq!(store.offers[0].item, None, "new to the store");
        let answers: Vec<Notice> =
            store.news().into_iter().map(|news| heard(&mine, news)).collect();
        assert_eq!(answers, [Notice::HabitatPublished("My Bog".to_owned())], "it arrived");
        let own = mine.habitats().unwrap();
        assert_eq!(own[0].item, Some(77), "the store's name for it is kept");
        offer_habitat(&mine, &mut store, "My Bog", &palette());
        assert_eq!(store.offers[1].item, Some(77), "shared again, it is renewed");

        let open = News::Published { name: "My Bog".to_owned(), item: 77, terms_open: true };
        assert_eq!(heard(&mine, open), Notice::HabitatTermsOpen("My Bog".to_owned()), "terms");
        let refused = News::Refused { name: "My Bog".to_owned() };
        assert_eq!(heard(&mine, refused), Notice::HabitatRefused("My Bog".to_owned()), "refused");

        // The store brings the folder to somebody else - and to its maker, who is
        // subscribed to their own habitat.
        let arrivals = [Arrival { item: 77, folder: store.offers[0].folder.clone(), stamp: 1 }];
        let mut seen = BTreeSet::new();
        assert_eq!(take_in(&mine, &arrivals, &own, &mut seen), None, "the maker's own stays out");
        assert_eq!(mine.habitats().unwrap().len(), 1, "nothing doubled");
        let came = take_in(&theirs, &arrivals, &[], &mut seen);
        assert_eq!(came, Some(Notice::HabitatImported("My Bog".to_owned())), "it came in");
        assert!(theirs.habitats().unwrap()[0].imported, "as somebody else's");
        theirs.save_habitat("Other", "", &HabitatId::TheWall.build()).unwrap();
        assert_eq!(take_in(&theirs, &arrivals, &[], &mut seen), None, "each item once");
        assert_eq!(take_in(&theirs, &arrivals, &[], &mut BTreeSet::new()), None, "known: silence");

        // The maker changes the habitat and shares it again: the store brings the same
        // item anew, and the habitat it became is renewed where it is.
        mine.save_habitat("My Bog", "drier", &HabitatId::Chicane.build()).unwrap();
        offer_habitat(&mine, &mut store, "My Bog", &palette());
        let later = [Arrival { item: 77, folder: store.offers[2].folder.clone(), stamp: 2 }];
        let theirs_now = theirs.habitats().unwrap();
        let renewed = take_in(&theirs, &later, &theirs_now, &mut seen);
        assert_eq!(renewed, Some(Notice::HabitatRenewed("My Bog".to_owned())), "renewed");
        let after = theirs.habitats().unwrap();
        assert_eq!(after.len(), 2, "no second copy beside it");
        let bog = after.iter().find(|saved| saved.name == "My Bog").unwrap();
        assert_eq!(bog.habitat, HabitatId::Chicane.build(), "what its maker made of it");
        assert_eq!(take_in(&theirs, &later, &after, &mut seen), None, "that delivery once");

        let empty = [Arrival { item: 5, folder: dir.join("nothing"), stamp: 1 }];
        let failed = take_in(&theirs, &empty, &[], &mut seen);
        assert!(matches!(failed, Some(Notice::LoadFailed(_))), "a delivery without a habitat");
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn the_store_hears_every_achievement_by_its_fixed_name() {
        #[derive(Debug, Default)]
        struct Heard(Vec<String>);
        impl Storefront for Heard {
            fn unlock(&mut self, achievement: &str) {
                self.0.push(achievement.to_owned());
            }
        }
        let mut store = Heard::default();
        told(&mut store, []);
        assert!(store.0.is_empty(), "nothing unlocked, nothing said");
        told(&mut store, [AchievementId::Abiogenesis, AchievementId::Mastered(HabitatId::TheWall)]);
        assert_eq!(store.0, ["ABIOGENESIS", "MASTERED_THE_WALL"], "each by its name, in order");
    }
}
