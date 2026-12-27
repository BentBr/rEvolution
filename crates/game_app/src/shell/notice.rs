//! One-line messages for the player, and the names a habitat may not take.

use domain_habitat::{HabitatFlaw, HabitatId};
use domain_i18n::{Locale, Msg, size};

use super::entry::{is_share, written_in};
use super::fault::Fault;
use super::field::{Field, preset_name};

/// A one-line message for the player, kept until the next action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Notice {
    /// Saved under this name; the file has this many bytes.
    Saved(String, u64),
    SaveFailed(Fault),
    LoadFailed(Fault),
    NameRequired,
    /// The name belongs to a built-in habitat.
    NameReserved,
    HabitatSaved(String),
    /// The habitat of this name could not be written, or not be put out for others.
    HabitatNotSaved(String, Fault),
    /// This habitat lies in the folder for sharing, with its picture - as it was last
    /// saved: `true` when the drawing has changes since.
    HabitatShared(String, bool),
    /// A habitat from a file is among the player's own now, under this name.
    HabitatImported(String),
    /// A habitat from a file is among the player's own now as `name`: there was a
    /// `wanted` already.
    HabitatRenamed {
        name: String,
        wanted: String,
    },
    /// What was dropped on the window is no habitat file of the game.
    HabitatNotOne,
    /// A habitat file the game does not take: damaged or changed by hand - or, with a
    /// fault, one it could not read.
    HabitatUnusable(Option<Fault>),
    /// The habitat of this name is removed.
    HabitatDeleted(String),
    /// It is removed, and the store no longer brings it.
    HabitatUnsubscribed(String),
    /// The store was asked to end the subscription to this habitat, and has not
    /// answered yet: the habitat is still there.
    HabitatParting(String),
    /// It was not removed: the store did not end the subscription (no fault), or its
    /// file could not be removed.
    HabitatStillHere(String, Option<Fault>),
    /// The habitat of a file is one the player has already, under this name.
    HabitatKnown(String),
    /// The habitat of this name is on its way to the store.
    HabitatPublishing(String),
    /// It is there.
    HabitatPublished(String),
    /// It is there, but others see it only once the player has accepted the terms.
    HabitatTermsOpen(String),
    /// The store did not take it.
    HabitatRefused(String),
    /// A habitat of somebody else was changed by its maker and is now what they made.
    HabitatRenewed(String),
    Flaw(HabitatFlaw),
    /// Fast-forward stopped: every Evoly survived this generation.
    AllSurvived(u32),
    /// Fast-forward ran the generations it was asked for; this is the last one.
    FastDone(u32),
    AchievementsReset,
    /// A typed value of the setup form is no number between these two.
    OutOfRange(Field, u32, u32),
    /// A typed seed is not one to ten letters and digits.
    SeedInvalid,
    /// What was pasted is no settings code.
    CodeInvalid,
    /// The settings code asks for a habitat of this name, which is not saved here.
    CodeHabitat(String),
    /// The seed or the settings code is on the clipboard.
    Copied,
}

/// Whether `name` is the name of a built-in habitat, in any language.
pub(super) fn is_reserved(name: &str) -> bool {
    let wanted = name.trim().to_lowercase();
    HabitatId::ALL.into_iter().any(|id| {
        Locale::ALL.into_iter().any(|locale| preset_name(id).text(locale).to_lowercase() == wanted)
    })
}

pub(crate) const fn flaw_text(flaw: HabitatFlaw) -> Msg {
    match flaw {
        HabitatFlaw::ZoneOutsideBounds => Msg::FlawOutside,
        HabitatFlaw::ZoneTooSmall => Msg::FlawTooSmall,
        HabitatFlaw::ZonesOverlap => Msg::FlawOverlap,
        HabitatFlaw::ZoneWalledIn => Msg::FlawWalledIn,
        HabitatFlaw::BarrierTooThin => Msg::FlawThin,
    }
}

impl Notice {
    /// Whether it says that something did not work or was not taken: it carries a
    /// warning sign.
    pub(crate) const fn warns(&self) -> bool {
        match self {
            Self::SaveFailed(_)
            | Self::LoadFailed(_)
            | Self::NameRequired
            | Self::NameReserved
            | Self::Flaw(_)
            | Self::OutOfRange(..)
            | Self::SeedInvalid
            | Self::CodeInvalid
            | Self::HabitatRefused(_)
            | Self::HabitatNotSaved(..)
            | Self::HabitatNotOne
            | Self::HabitatUnusable(_)
            | Self::HabitatStillHere(..)
            | Self::CodeHabitat(_) => true,
            Self::Saved(..)
            | Self::HabitatSaved(_)
            | Self::HabitatShared(..)
            | Self::HabitatImported(_)
            | Self::HabitatRenamed { .. }
            | Self::HabitatDeleted(_)
            | Self::HabitatUnsubscribed(_)
            | Self::HabitatParting(_)
            | Self::HabitatKnown(_)
            | Self::HabitatPublishing(_)
            | Self::HabitatPublished(_)
            | Self::HabitatTermsOpen(_)
            | Self::HabitatRenewed(_)
            | Self::AllSurvived(_)
            | Self::FastDone(_)
            | Self::AchievementsReset
            | Self::Copied => false,
        }
    }

    /// What it says in one line. For what happens to a habitat this is the title of
    /// the overlay (`shell/overlay.rs`).
    pub(crate) fn text(&self, locale: Locale) -> String {
        match self {
            Self::Saved(name, bytes) => Msg::Saved.with(locale, &[name, &size(*bytes, locale)]),
            Self::SaveFailed(why) => Msg::SaveFailed.with(locale, &[&why.text(locale)]),
            Self::LoadFailed(why) => Msg::LoadFailed.with(locale, &[&why.text(locale)]),
            Self::NameRequired => Msg::NameRequired.text(locale).to_owned(),
            Self::NameReserved => Msg::NameReserved.text(locale).to_owned(),
            Self::HabitatSaved(name) => Msg::HabitatSaved.with(locale, &[name]),
            Self::HabitatNotSaved(name, _) => Msg::HabitatNotSaved.with(locale, &[name]),
            Self::HabitatShared(name, _) => Msg::HabitatSharedTitle.with(locale, &[name]),
            Self::HabitatImported(name) | Self::HabitatRenamed { name, .. } => {
                Msg::HabitatImported.with(locale, &[name])
            }
            Self::HabitatNotOne => Msg::HabitatNotOne.text(locale).to_owned(),
            Self::HabitatUnusable(_) => Msg::HabitatUnusable.text(locale).to_owned(),
            Self::HabitatDeleted(name) | Self::HabitatUnsubscribed(name) => {
                Msg::HabitatDeleted.with(locale, &[name])
            }
            Self::HabitatParting(name) => Msg::HabitatParting.with(locale, &[name]),
            Self::HabitatStillHere(name, _) => Msg::HabitatStillHere.with(locale, &[name]),
            Self::HabitatKnown(name) => Msg::HabitatKnown.with(locale, &[name]),
            Self::HabitatPublishing(name) => Msg::HabitatPublishing.with(locale, &[name]),
            Self::HabitatPublished(name) | Self::HabitatTermsOpen(name) => {
                Msg::HabitatPublished.with(locale, &[name])
            }
            Self::HabitatRefused(name) => Msg::HabitatRefused.with(locale, &[name]),
            Self::HabitatRenewed(name) => Msg::HabitatRenewed.with(locale, &[name]),
            Self::Flaw(flaw) => flaw_text(*flaw).text(locale).to_owned(),
            Self::AllSurvived(generation) => {
                Msg::FastReached.with(locale, &[&generation.to_string()])
            }
            Self::FastDone(generation) => Msg::FastDone.with(locale, &[&generation.to_string()]),
            Self::AchievementsReset => Msg::AchievementsResetDone.text(locale).to_owned(),
            Self::OutOfRange(field, min, max) => {
                let shown = |value: u32| {
                    if is_share(*field) { written_in(value, locale) } else { value.to_string() }
                };
                let parts = [field.label().text(locale), &shown(*min), &shown(*max)];
                Msg::FieldOutOfRange.with(locale, &parts)
            }
            Self::SeedInvalid => Msg::SeedInvalid.text(locale).to_owned(),
            Self::CodeInvalid => Msg::CodeInvalid.text(locale).to_owned(),
            Self::CodeHabitat(name) => Msg::CodeHabitat.with(locale, &[name]),
            Self::Copied => Msg::Copied.text(locale).to_owned(),
        }
    }
}
