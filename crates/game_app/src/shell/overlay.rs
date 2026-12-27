//! The overlay: what happened to a habitat, with a picture - saved, taken in, shared,
//! removed, refused. It takes the place of a line of text.

use domain_i18n::Msg;

use super::fault::Fault;
use super::{Notice, Screen, Shell};

/// The moving picture of an overlay: twelve pictures in a row, played once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Film {
    Save,
    Import,
    Export,
    Delete,
    Refused,
    Known,
}

/// How what happened is to be taken: it gives the overlay the colour of its rim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// It worked.
    Good,
    /// Nothing went wrong, and nothing is done yet - or nothing had to be done.
    Note,
    /// Something is gone, as asked.
    Gone,
    /// It did not work.
    Bad,
}

/// What an overlay shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Overlay {
    pub(crate) film: Film,
    /// The picture of the film it stands still at, counted from 0; `None` plays it.
    pub(crate) still: Option<usize>,
    pub(crate) outcome: Outcome,
    pub(crate) title: String,
    /// One sentence more, where there is something to add.
    pub(crate) more: Option<String>,
    /// Whether it stays until it is closed or something else happens: bad news, and
    /// what is still under way. Anything else goes by itself.
    pub(crate) stays: bool,
}

/// How many pictures a film has.
pub(crate) const PICTURES: usize = 12;

/// The picture a habitat on its way to the store stands still at: it has left, and
/// has not arrived.
const UNDER_WAY: usize = 7;

impl Shell {
    /// What the overlay shows right now, if what the shell has to say is about a
    /// habitat. The running experiment has no overlay: its panel says it.
    pub(crate) fn overlay(&self) -> Option<Overlay> {
        if self.screen == Screen::Lab {
            return None;
        }
        let notice = self.notice.as_ref()?;
        let plain = |said: Msg| Some(self.label(said));
        let failed =
            |said: Msg, why: &Fault| Some(said.with(self.locale, &[&why.text(self.locale)]));
        let last = Some(PICTURES.saturating_sub(1));
        let (film, still, outcome, more) = match notice {
            Notice::HabitatSaved(_) => {
                (Film::Save, None, Outcome::Good, plain(Msg::HabitatFindMore))
            }
            Notice::HabitatNotSaved(_, Fault::Full) => {
                (Film::Refused, None, Outcome::Bad, plain(Msg::HabitatNotSavedMore))
            }
            Notice::HabitatNotSaved(_, why) => {
                (Film::Refused, None, Outcome::Bad, failed(Msg::SaveFailed, why))
            }
            Notice::HabitatImported(_) => {
                let open = self.screen == Screen::Creator;
                let more = if open { Msg::HabitatOpenMore } else { Msg::HabitatFindMore };
                (Film::Import, None, Outcome::Good, plain(more))
            }
            Notice::HabitatRenamed { wanted, .. } => {
                let more = Msg::HabitatRenamedMore.with(self.locale, &[wanted]);
                (Film::Import, None, Outcome::Good, Some(more))
            }
            Notice::HabitatKnown(_) => {
                (Film::Known, None, Outcome::Note, plain(Msg::HabitatKnownMore))
            }
            Notice::HabitatShared(_, stale) => {
                let more = if *stale { Msg::HabitatSharedAsSaved } else { Msg::HabitatSharedMore };
                (Film::Export, None, Outcome::Good, plain(more))
            }
            Notice::HabitatPublishing(_) => (Film::Export, Some(UNDER_WAY), Outcome::Note, None),
            Notice::HabitatPublished(_) => {
                (Film::Export, last, Outcome::Good, plain(Msg::HabitatPublishedMore))
            }
            Notice::HabitatTermsOpen(_) => {
                (Film::Known, None, Outcome::Note, plain(Msg::HabitatTermsMore))
            }
            Notice::HabitatRenewed(_) => (Film::Import, None, Outcome::Good, None),
            Notice::HabitatRefused(_) => (Film::Refused, None, Outcome::Bad, None),
            Notice::HabitatDeleted(_) => {
                (Film::Delete, None, Outcome::Gone, plain(Msg::HabitatDeletedMore))
            }
            Notice::HabitatUnsubscribed(_) => {
                (Film::Delete, None, Outcome::Gone, plain(Msg::HabitatUnsubscribedMore))
            }
            Notice::HabitatParting(_) => {
                (Film::Delete, Some(UNDER_WAY), Outcome::Note, plain(Msg::HabitatPartingMore))
            }
            Notice::HabitatStillHere(_, None) => {
                (Film::Refused, None, Outcome::Bad, plain(Msg::HabitatStillHereMore))
            }
            Notice::HabitatStillHere(_, Some(_)) => {
                (Film::Refused, None, Outcome::Bad, plain(Msg::HabitatNotDeletedMore))
            }
            Notice::HabitatNotOne => {
                (Film::Refused, None, Outcome::Bad, plain(Msg::HabitatNotOneMore))
            }
            Notice::HabitatUnusable(None) => {
                (Film::Refused, None, Outcome::Bad, plain(Msg::HabitatUnusableMore))
            }
            Notice::HabitatUnusable(Some(why)) => {
                (Film::Refused, None, Outcome::Bad, failed(Msg::LoadFailed, why))
            }
            _ => return None,
        };
        let waits = matches!(
            notice,
            Notice::HabitatPublishing(_) | Notice::HabitatTermsOpen(_) | Notice::HabitatParting(_)
        );
        // The drawing that was saved to make room for a dropped habitat is named too.
        let more = match (more, self.kept()) {
            (Some(more), Some(kept)) => {
                Some(format!("{more} {}", Msg::DrawingKept.with(self.locale, &[kept])))
            }
            (more, _) => more,
        };
        // A film that was shown where the file was dropped is not played again.
        let still = if self.arrived.is_some() { last } else { still };
        Some(Overlay {
            film,
            still,
            outcome,
            title: notice.text(self.locale),
            more,
            stays: waits || outcome == Outcome::Bad,
        })
    }

    /// Puts away what the overlay says.
    pub(super) fn close_notice(&mut self) {
        self.notice = None;
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;

    fn shell(notice: Notice) -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::HabitatList;
        shell.notice = Some(notice);
        shell
    }

    fn bog() -> String {
        "Bog".to_owned()
    }

    #[test]
    fn good_news_goes_by_itself_and_bad_news_stays() {
        let saved = shell(Notice::HabitatSaved(bog())).overlay();
        let saved = saved.as_ref();
        assert_eq!(saved.map(|shown| shown.film), Some(Film::Save), "saving has its picture");
        assert_eq!(saved.map(|shown| shown.outcome), Some(Outcome::Good), "and is good news");
        assert_eq!(saved.map(|shown| shown.stays), Some(false), "which goes by itself");
        assert_eq!(
            saved.and_then(|shown| shown.more.as_deref()),
            Some("You find it under \"Your habitats\"."),
            "it says where the habitat is"
        );
        let refused = shell(Notice::HabitatNotOne).overlay();
        assert_eq!(refused.as_ref().map(|shown| shown.stays), Some(true), "a refusal stays");
        assert_eq!(
            refused.map(|shown| shown.title),
            Some("This file is not a habitat".to_owned()),
            "and names what was wrong"
        );
    }

    #[test]
    fn a_full_disk_is_named_and_any_other_cause_too() {
        let full = shell(Notice::HabitatNotSaved(bog(), Fault::Full)).overlay();
        assert_eq!(
            full.and_then(|shown| shown.more),
            Some("The disk is full. Your drawing is still here.".to_owned()),
            "the full disk has its own sentence"
        );
        let denied = shell(Notice::HabitatNotSaved(bog(), Fault::Denied)).overlay();
        assert_eq!(
            denied.and_then(|shown| shown.more),
            Some("Saving failed: the game may not use the file or its folder".to_owned()),
            "another cause is said as it is"
        );
    }

    #[test]
    fn a_habitat_taken_in_says_where_it_is_and_why_it_is_called_otherwise() {
        let listed = shell(Notice::HabitatImported(bog())).overlay();
        assert_eq!(
            listed.and_then(|shown| shown.more),
            Some("You find it under \"Your habitats\".".to_owned()),
            "on the list it is among the others"
        );
        let mut open = shell(Notice::HabitatImported(bog()));
        open.screen = Screen::Creator;
        assert_eq!(
            open.overlay().and_then(|shown| shown.more),
            Some("It is open in the creator.".to_owned()),
            "in the creator it is on the canvas"
        );
        let renamed = Notice::HabitatRenamed { name: "Bog 2".to_owned(), wanted: bog() };
        let renamed = shell(renamed).overlay();
        assert_eq!(
            renamed.as_ref().map(|shown| shown.title.as_str()),
            Some("Habitat \"Bog 2\" is one of yours now"),
            "the title has the name it got"
        );
        assert_eq!(
            renamed.and_then(|shown| shown.more),
            Some("You had a \"Bog\" already, so it got a new name.".to_owned()),
            "and the sentence the one it could not have"
        );
    }

    #[test]
    fn on_its_way_to_the_store_the_film_stands_still_until_the_store_answers() {
        let sending = shell(Notice::HabitatPublishing(bog())).overlay();
        let sending = sending.as_ref();
        assert_eq!(sending.and_then(|shown| shown.still), Some(7), "the eighth picture");
        assert_eq!(sending.map(|shown| shown.stays), Some(true), "until Steam answers");
        let there = shell(Notice::HabitatPublished(bog())).overlay();
        assert_eq!(there.as_ref().and_then(|shown| shown.still), Some(11), "the last picture");
        assert_eq!(there.map(|shown| shown.stays), Some(false), "then it goes");
        let terms = shell(Notice::HabitatTermsOpen(bog())).overlay();
        assert_eq!(
            terms.as_ref().map(|shown| (shown.film, shown.outcome, shown.stays)),
            Some((Film::Known, Outcome::Note, true)),
            "with the terms open something is left to do"
        );
    }

    #[test]
    fn a_shared_habitat_says_when_the_drawing_has_moved_on() {
        let stale = shell(Notice::HabitatShared(bog(), true)).overlay();
        assert_eq!(
            stale.and_then(|shown| shown.more),
            Some("It is shared as you last saved it, without your latest changes.".to_owned()),
            "what went out is what was saved"
        );
        let fresh = shell(Notice::HabitatShared(bog(), false)).overlay();
        assert_eq!(
            fresh.and_then(|shown| shown.more),
            Some("The folder with the file and its picture is open.".to_owned()),
            "otherwise it says where it is"
        );
    }

    #[test]
    fn deleting_says_what_is_left_and_what_kept_it_here() {
        let gone = shell(Notice::HabitatUnsubscribed(bog())).overlay();
        let gone = gone.as_ref();
        assert_eq!(gone.map(|shown| shown.outcome), Some(Outcome::Gone), "gone, as asked");
        assert_eq!(
            gone.and_then(|shown| shown.more.as_deref()),
            Some("You are no longer subscribed to it in the Workshop."),
            "and the subscription with it"
        );
        let kept = shell(Notice::HabitatStillHere(bog(), None)).overlay();
        assert_eq!(
            kept.as_ref().map(|shown| shown.title.as_str()),
            Some("\"Bog\" is still here"),
            "without an answer of the store nothing is removed"
        );
        let stuck = shell(Notice::HabitatStillHere(bog(), Some(Fault::Denied))).overlay();
        assert_eq!(
            stuck.and_then(|shown| shown.more),
            Some("The game could not remove its file.".to_owned()),
            "nor when the file cannot be removed"
        );
    }

    #[test]
    fn what_is_not_about_a_habitat_has_no_overlay_and_the_lab_has_none_at_all() {
        assert_eq!(shell(Notice::NameRequired).overlay(), None, "a line of text is enough");
        let mut lab = shell(Notice::HabitatSaved(bog()));
        lab.screen = Screen::Lab;
        assert_eq!(lab.overlay(), None, "the running experiment says it in its panel");
    }

    #[test]
    fn every_overlay_has_its_texts_in_every_language() {
        let notices = [
            Notice::HabitatSaved(bog()),
            Notice::HabitatNotSaved(bog(), Fault::Full),
            Notice::HabitatNotSaved(bog(), Fault::Other),
            Notice::HabitatImported(bog()),
            Notice::HabitatRenamed { name: bog(), wanted: bog() },
            Notice::HabitatKnown(bog()),
            Notice::HabitatShared(bog(), true),
            Notice::HabitatShared(bog(), false),
            Notice::HabitatPublishing(bog()),
            Notice::HabitatPublished(bog()),
            Notice::HabitatTermsOpen(bog()),
            Notice::HabitatRenewed(bog()),
            Notice::HabitatRefused(bog()),
            Notice::HabitatDeleted(bog()),
            Notice::HabitatUnsubscribed(bog()),
            Notice::HabitatStillHere(bog(), None),
            Notice::HabitatStillHere(bog(), Some(Fault::Other)),
            Notice::HabitatNotOne,
            Notice::HabitatUnusable(None),
            Notice::HabitatUnusable(Some(Fault::Denied)),
        ];
        for notice in notices {
            for locale in Locale::ALL {
                let mut shell = shell(notice.clone());
                shell.locale = locale;
                let shown = shell.overlay();
                let code = locale.code();
                assert!(shown.is_some(), "{notice:?} has an overlay");
                let Some(shown) = shown else { continue };
                assert!(!shown.title.is_empty(), "{notice:?} has a title in {code}");
                assert!(!shown.title.contains("{0}"), "{notice:?}: the name is filled in, {code}");
                let more = shown.more.unwrap_or_default();
                assert!(!more.contains("{0}"), "{notice:?}: nothing is left open in {code}");
            }
        }
    }

    #[test]
    fn a_subscription_that_is_being_ended_is_said_until_the_store_answers() {
        let parting = shell(Notice::HabitatParting(bog())).overlay();
        let parting = parting.as_ref();
        assert_eq!(
            parting.map(|shown| shown.title.as_str()),
            Some("Ending your subscription to \"Bog\""),
            "what is under way"
        );
        assert_eq!(
            parting.and_then(|shown| shown.more.as_deref()),
            Some("It is deleted as soon as Steam has answered."),
            "and why the habitat is still there"
        );
        assert_eq!(parting.map(|shown| shown.stays), Some(true), "it stays until the answer");
        assert_eq!(parting.map(|shown| shown.outcome), Some(Outcome::Note), "nothing is done yet");
        assert!(parting.is_some_and(|shown| shown.still.is_some()), "its film stands still");
    }
}
