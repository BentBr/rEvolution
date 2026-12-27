//! Steam: achievements and the Workshop. Only in a build with the feature `steam`.
//!
//! Steam answers later, on its own: every answer is put into an inbox, and
//! [`Storefront::news`] - called every frame - lets Steam work and empties it.

use std::fmt;
use std::sync::{Arc, Mutex};

use steamworks::{Client, FileType, ItemState, PublishedFileId, PublishedFileVisibility};

use crate::{Arrival, News, Offer, Storefront};

/// What Steam has answered and the game has not yet heard.
enum Answer {
    /// Steam has made room for the offer, as this item: now its content goes up.
    Made(Offer, u64),
    /// The offer is settled.
    Settled(News),
}

type Inbox = Arc<Mutex<Vec<Answer>>>;

fn post(inbox: &Inbox, answer: Answer) {
    // A poisoned inbox means a callback died: its answer is lost, the game goes on.
    if let Ok(mut answers) = inbox.lock() {
        answers.push(answer);
    }
}

/// Takes every answer out of the inbox.
fn emptied(inbox: &Inbox) -> Vec<Answer> {
    inbox.lock().map_or_else(|_| Vec::new(), |mut answers| std::mem::take(&mut *answers))
}

/// The running Steam client the game was started from.
pub(crate) struct Steam {
    client: Client,
    inbox: Inbox,
}

impl fmt::Debug for Steam {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Steam")
    }
}

impl Steam {
    /// Steam, if the game was started from it (or beside a `steam_appid.txt` while
    /// Steam runs). `None` otherwise: the game then runs without a store.
    pub(crate) fn start() -> Option<Self> {
        let client = Client::init().ok()?;
        Some(Self { client, inbox: Inbox::default() })
    }

    /// Sends the content of `offer` up as the Workshop item `item`.
    fn upload(&self, offer: Offer, item: u64) {
        let inbox = Arc::clone(&self.inbox);
        let app = self.client.utils().app_id();
        let name = offer.name;
        // The handle only reports progress; the answer comes through the inbox.
        drop(
            self.client
                .ugc()
                .start_item_update(app, PublishedFileId(item))
                .title(&name)
                .description(&offer.description)
                .content_path(&offer.folder)
                .preview_path(&offer.picture)
                .visibility(PublishedFileVisibility::Public)
                .submit(None, move |result| {
                    let news = match result {
                        Ok((id, terms_open)) => News::Published { name, item: id.0, terms_open },
                        Err(_) => News::Refused { name },
                    };
                    post(&inbox, Answer::Settled(news));
                }),
        );
    }
}

impl Storefront for Steam {
    fn unlock(&mut self, achievement: &str) {
        let stats = self.client.user_stats();
        let wanted = stats.achievement(achievement);
        // Only news is sent on: Steam asks not to be told the same thing over and over.
        if wanted.get() == Ok(false) && wanted.set().is_ok() {
            // Not stored now, it is stored with the next one, or when Steam closes.
            let _ = stats.store_stats();
        }
    }

    fn shares_habitats(&self) -> bool {
        true
    }

    fn publish(&mut self, offer: Offer) {
        if let Some(item) = offer.item {
            self.upload(offer, item);
            return;
        }
        let inbox = Arc::clone(&self.inbox);
        let app = self.client.utils().app_id();
        self.client.ugc().create_item(app, FileType::Community, move |result| {
            let answer = match result {
                Ok((id, _)) => Answer::Made(offer, id.0),
                Err(_) => Answer::Settled(News::Refused { name: offer.name }),
            };
            post(&inbox, answer);
        });
    }

    fn news(&mut self) -> Vec<News> {
        self.client.run_callbacks();
        let mut news = Vec::new();
        for answer in emptied(&self.inbox) {
            match answer {
                Answer::Made(offer, item) => self.upload(offer, item),
                Answer::Settled(settled) => news.push(settled),
            }
        }
        news
    }

    fn subscribed(&self) -> Vec<u64> {
        self.client.ugc().subscribed_items(false).into_iter().map(|item| item.0).collect()
    }

    fn unsubscribe(&mut self, item: u64) {
        let inbox = Arc::clone(&self.inbox);
        self.client.ugc().unsubscribe_item(PublishedFileId(item), move |result| {
            let news = News::Unsubscribed { item, done: result.is_ok() };
            post(&inbox, Answer::Settled(news));
        });
    }

    fn arrivals(&mut self) -> Vec<Arrival> {
        let workshop = self.client.ugc();
        workshop
            .subscribed_items(false)
            .into_iter()
            .filter(|item| workshop.item_state(*item).contains(ItemState::INSTALLED))
            .filter_map(|item| {
                let installed = workshop.item_install_info(item)?;
                Some(Arrival {
                    item: item.0,
                    folder: installed.folder.into(),
                    stamp: installed.timestamp.into(),
                })
            })
            .collect()
    }
}
