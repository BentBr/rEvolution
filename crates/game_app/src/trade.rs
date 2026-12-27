//! The game and the store it was started from: what it tells the store, what it offers
//! it, what the store answers and what it brings. The file work behind `plugins/market.rs`.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::thread::{Builder, JoinHandle};

use domain_achievements::AchievementId;
use infra_persistence::{Imported, Library, Palette, SavedHabitat};
use infra_store::{Arrival, News, Offer, Storefront};

use crate::session::{delete_habitat, refusal, taken_in};
use crate::shell::{Fault, Notice, Screen};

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
        Err(error) => Notice::HabitatNotSaved(name.to_owned(), Fault::from(&error)),
    }
}

/// A habitat the store was asked to stop bringing: it is removed once the store says
/// that it has stopped.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Farewell {
    pub(crate) item: u64,
    pub(crate) name: String,
    /// How many seconds the store has left to answer.
    pub(crate) left: f32,
}

/// How long the store has to say that a subscription is ended.
pub(crate) const PATIENCE: f32 = 15.0;

/// Asks to wait for the store's answer about `item`, for the habitat `name`. `false`
/// if that is waited for already: a second request would be answered twice, and the
/// second answer would find the habitat gone.
pub(crate) fn part(waiting: &mut Vec<Farewell>, item: u64, name: String) -> bool {
    if waiting.iter().any(|farewell| farewell.item == item) {
        return false;
    }
    waiting.push(Farewell { item, name, left: PATIENCE });
    true
}

/// The store has answered about `item`: with `done`, the habitat that waited for it
/// is removed - otherwise it stays, and that is said. Nothing if nobody waited.
pub(crate) fn parted(
    library: &Library,
    waiting: &mut Vec<Farewell>,
    item: u64,
    done: bool,
) -> Option<Notice> {
    let at = waiting.iter().position(|farewell| farewell.item == item)?;
    let farewell = waiting.remove(at);
    Some(if done {
        delete_habitat(library, &farewell.name, true)
    } else {
        Notice::HabitatStillHere(farewell.name, None)
    })
}

/// `passed` seconds went by: a habitat the store has not answered about in time
/// stays, and that is said.
pub(crate) fn overdue(waiting: &mut Vec<Farewell>, passed: f32) -> Option<Notice> {
    for farewell in waiting.iter_mut() {
        farewell.left -= passed;
    }
    let at = waiting.iter().position(|farewell| farewell.left <= 0.0)?;
    Some(Notice::HabitatStillHere(waiting.remove(at).name, None))
}

/// What the store answered: to an offer - a habitat it took keeps the store's name
/// for it, so that sharing it again renews it - or about a subscription that one of
/// the habitats in `waiting` wants ended.
pub(crate) fn heard(library: &Library, waiting: &mut Vec<Farewell>, news: News) -> Option<Notice> {
    Some(match news {
        News::Published { name, item, terms_open } => {
            // Best effort: without the note the next sharing makes a second item.
            drop(library.note_shared(&name, item));
            if terms_open { Notice::HabitatTermsOpen(name) } else { Notice::HabitatPublished(name) }
        }
        News::Refused { name } => Notice::HabitatRefused(name),
        News::Unsubscribed { item, done } => return parted(library, waiting, item, done),
    })
}

/// Takes in what the store has brought - each delivery once (`seen`: the item and when
/// it was put there), and never an item the player shared themselves (`own`). An item
/// that came before and was changed by its maker renews the habitat it became. Says what came in last, or what went wrong last;
/// nothing when all of it was known.
pub(crate) fn take_in(
    library: &Library,
    arrivals: &[Arrival],
    own: &[SavedHabitat],
    seen: &mut Seen,
) -> Option<Notice> {
    let mut said = None;
    for arrival in arrivals {
        let mine = own.iter().any(|saved| !saved.imported && saved.item == Some(arrival.item));
        if mine || !seen.insert((arrival.item, arrival.stamp)) {
            continue;
        }
        match library.import_delivery(&arrival.folder, arrival.item) {
            Ok(Imported::Known(_)) => {}
            Ok(came) => said = Some(taken_in(came)),
            Err(error) => said = Some(refusal(&error)),
        }
    }
    said
}

/// Whether now is a moment to look at what the store has brought: at the start of the
/// game (`before` is nothing), and whenever a list of habitats to choose from opens -
/// the creator's and the one of a new experiment.
pub(crate) fn looks(before: Option<Screen>, now: Screen) -> bool {
    let lists = matches!(now, Screen::HabitatList | Screen::HabitatPicker);
    before.is_none_or(|before| before != now && lists)
}

/// Which deliveries were taken in already: the item and when the store put it there.
pub(crate) type Seen = BTreeSet<(u64, u64)>;

/// What a look at the store's deliveries came to.
#[derive(Debug)]
pub(crate) struct Brought {
    /// What to tell the player, if anything.
    pub(crate) said: Option<Notice>,
    /// Every delivery taken in so far.
    pub(crate) seen: Seen,
    /// The player's habitats as they are now, if the look changed anything.
    pub(crate) customs: Option<Vec<SavedHabitat>>,
}

/// Where a look leaves what it came to.
type Result = Arc<Mutex<Option<Brought>>>;

/// Taking in what the store brought, on a thread of its own: reading and checking
/// files never holds up the window.
#[derive(Debug, Default)]
pub(crate) struct Fetch(Option<(Result, JoinHandle<()>)>);

impl Fetch {
    /// Whether a look is under way.
    pub(crate) const fn is_running(&self) -> bool {
        self.0.is_some()
    }

    /// Starts taking `arrivals` in. If no thread is to be had nothing happens now: the
    /// next look tries again.
    pub(crate) fn start(
        &mut self,
        library: Library,
        arrivals: Vec<Arrival>,
        own: Vec<SavedHabitat>,
        mut seen: Seen,
    ) {
        let slot: Result = Arc::new(Mutex::new(None));
        let done = Arc::clone(&slot);
        let work = move || {
            let said = take_in(&library, &arrivals, &own, &mut seen);
            let customs = said.as_ref().and_then(|_| library.habitats().ok());
            if let Ok(mut result) = done.lock() {
                *result = Some(Brought { said, seen, customs });
            }
        };
        if let Ok(thread) = Builder::new().name("workshop".to_owned()).spawn(work) {
            self.0 = Some((slot, thread));
        }
    }

    /// What the look came to, once, when it is done. Until then nothing.
    pub(crate) fn finished(&mut self) -> Option<Brought> {
        let (slot, thread) = self.0.as_ref()?;
        let brought = slot.lock().ok().and_then(|mut result| result.take());
        // A look that ended without a result has failed: the next one starts afresh.
        if brought.is_some() || thread.is_finished() {
            self.0 = None;
        }
        brought
    }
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
        assert!(matches!(missing, Notice::HabitatNotSaved(..)), "nothing saved under that name");
        assert!(store.offers.is_empty(), "and nothing offered");

        let said = offer_habitat(&mine, &mut store, "My Bog", &palette());
        assert_eq!(said, Notice::HabitatPublishing("My Bog".to_owned()), "on its way");
        assert_eq!(store.offers[0].item, None, "new to the store");
        let answers: Vec<Notice> = store
            .news()
            .into_iter()
            .filter_map(|news| heard(&mine, &mut Vec::new(), news))
            .collect();
        assert_eq!(answers, [Notice::HabitatPublished("My Bog".to_owned())], "it arrived");
        let own = mine.habitats().unwrap();
        assert_eq!(own[0].item, Some(77), "the store's name for it is kept");
        offer_habitat(&mine, &mut store, "My Bog", &palette());
        assert_eq!(store.offers[1].item, Some(77), "shared again, it is renewed");

        let open = News::Published { name: "My Bog".to_owned(), item: 77, terms_open: true };
        let answer = |news| heard(&mine, &mut Vec::new(), news);
        assert_eq!(answer(open), Some(Notice::HabitatTermsOpen("My Bog".to_owned())), "terms");
        let refused = News::Refused { name: "My Bog".to_owned() };
        assert_eq!(answer(refused), Some(Notice::HabitatRefused("My Bog".to_owned())), "refused");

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
        assert!(
            matches!(failed, Some(Notice::HabitatUnusable(_))),
            "a delivery without a habitat: {failed:?}"
        );
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn the_store_is_looked_at_on_start_and_when_a_list_of_habitats_opens() {
        assert!(looks(None, Screen::MainMenu), "at the start, wherever the game opens");
        assert!(looks(Some(Screen::Creator), Screen::HabitatList), "the creator's list opens");
        assert!(looks(Some(Screen::Setup), Screen::HabitatPicker), "the setup's list opens");
        assert!(!looks(Some(Screen::HabitatList), Screen::HabitatList), "not while it stays open");
        assert!(!looks(Some(Screen::HabitatPicker), Screen::HabitatPicker), "nor this one");
        for elsewhere in [Screen::MainMenu, Screen::Setup, Screen::Creator, Screen::Lab] {
            assert!(!looks(Some(Screen::HabitatList), elsewhere), "{elsewhere:?} is no list");
        }
    }

    #[test]
    fn deliveries_are_taken_in_beside_the_window_and_reported_once() {
        let dir = std::env::temp_dir().join(format!("revolution-fetch-{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        let (maker, theirs) = (Library::new(dir.join("maker")), Library::new(dir.join("theirs")));
        maker.save_habitat("My Bog", "wet", &HabitatId::TheMire.build()).unwrap();
        let staged = maker.stage_habitat("My Bog", &palette()).unwrap();
        let arrivals = vec![Arrival { item: 3, folder: staged.folder, stamp: 1 }];

        let mut fetch = Fetch::default();
        assert!(!fetch.is_running() && fetch.finished().is_none(), "nothing under way");
        fetch.start(theirs.clone(), arrivals.clone(), Vec::new(), Seen::new());
        assert!(fetch.is_running(), "started, and the caller goes on");
        let wait = |look: &mut Fetch| loop {
            if let Some(brought) = look.finished() {
                break brought;
            }
            assert!(look.is_running(), "a look ends with what it came to");
            std::thread::yield_now();
        };
        let brought = wait(&mut fetch);
        assert_eq!(brought.said, Some(Notice::HabitatImported("My Bog".to_owned())), "it came");
        assert_eq!(brought.seen, Seen::from([(3, 1)]), "and is remembered");
        assert_eq!(brought.customs.map(|customs| customs.len()), Some(1), "the new list with it");
        assert!(!fetch.is_running() && fetch.finished().is_none(), "reported once");

        fetch.start(theirs, arrivals, Vec::new(), brought.seen);
        let again = wait(&mut fetch);
        assert!(again.said.is_none() && again.customs.is_none(), "nothing new: nothing changes");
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

    #[test]
    fn a_habitat_goes_only_once_the_store_has_ended_the_subscription() {
        let dir = std::env::temp_dir().join(format!("revolution-parting-{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        let mine = Library::new(dir.join("mine"));
        mine.save_habitat("Reef", "", &HabitatId::TheMire.build()).unwrap();
        mine.save_habitat("Cove", "", &HabitatId::TheWall.build()).unwrap();
        let farewell = |item, name: &str| Farewell { item, name: name.to_owned(), left: PATIENCE };
        let mut waiting = vec![farewell(7, "Reef"), farewell(8, "Cove")];

        let nobody = News::Unsubscribed { item: 99, done: true };
        assert_eq!(heard(&mine, &mut waiting, nobody), None, "nobody waited for that one");
        assert_eq!(mine.habitats().unwrap().len(), 2, "and nothing is touched");

        let refused = News::Unsubscribed { item: 7, done: false };
        assert_eq!(
            heard(&mine, &mut waiting, refused),
            Some(Notice::HabitatStillHere("Reef".to_owned(), None)),
            "the store said no: the habitat stays"
        );
        assert_eq!(mine.habitats().unwrap().len(), 2, "on disk as well");
        assert_eq!(waiting, [farewell(8, "Cove")], "and it waits no longer");

        let done = News::Unsubscribed { item: 8, done: true };
        assert_eq!(
            heard(&mine, &mut waiting, done),
            Some(Notice::HabitatUnsubscribed("Cove".to_owned())),
            "the store said yes: now it is removed"
        );
        let left: Vec<String> =
            mine.habitats().unwrap().into_iter().map(|saved| saved.name).collect();
        assert_eq!(left, ["Reef"], "only that one");
        assert!(waiting.is_empty(), "nothing waits any more");
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn a_store_that_does_not_answer_in_time_keeps_the_habitat() {
        let mut waiting = vec![Farewell { item: 7, name: "Reef".to_owned(), left: PATIENCE }];
        assert_eq!(overdue(&mut waiting, PATIENCE / 2.0), None, "there is time yet");
        assert_eq!(waiting.len(), 1, "it still waits");
        assert_eq!(
            overdue(&mut waiting, PATIENCE),
            Some(Notice::HabitatStillHere("Reef".to_owned(), None)),
            "no answer: nothing is deleted, and that is said"
        );
        assert!(waiting.is_empty(), "and a late answer finds nobody waiting");
    }

    #[test]
    fn a_goodbye_that_is_waited_for_is_not_asked_for_twice() {
        let mut waiting = Vec::new();
        assert!(part(&mut waiting, 7, "Bog".to_owned()), "the first request waits");
        assert!(!part(&mut waiting, 7, "Bog".to_owned()), "the same again does not");
        assert!(part(&mut waiting, 8, "Reef".to_owned()), "another habitat does");
        assert_eq!(waiting.len(), 2, "one wait for each habitat");
    }
}
