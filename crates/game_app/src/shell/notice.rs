//! One-line messages for the player, and the names a habitat may not take.

use domain_habitat::{HabitatFlaw, HabitatId};
use domain_i18n::{Locale, Msg, size};

use super::entry::{is_share, written};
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
    /// This habitat lies in the folder for sharing, with its picture.
    HabitatShared(String),
    /// A habitat from a file is among the player's own now, under this name.
    HabitatImported(String),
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
            | Self::CodeHabitat(_) => true,
            Self::Saved(..)
            | Self::HabitatSaved(_)
            | Self::HabitatShared(_)
            | Self::HabitatImported(_)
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

    pub(crate) fn text(&self, locale: Locale) -> String {
        match self {
            Self::Saved(name, bytes) => Msg::Saved.with(locale, &[name, &size(*bytes, locale)]),
            Self::SaveFailed(why) => Msg::SaveFailed.with(locale, &[&why.text(locale)]),
            Self::LoadFailed(why) => Msg::LoadFailed.with(locale, &[&why.text(locale)]),
            Self::NameRequired => Msg::NameRequired.text(locale).to_owned(),
            Self::NameReserved => Msg::NameReserved.text(locale).to_owned(),
            Self::HabitatSaved(name) => Msg::HabitatSaved.with(locale, &[name]),
            Self::HabitatShared(name) => Msg::HabitatShared.with(locale, &[name]),
            Self::HabitatImported(name) => Msg::HabitatImported.with(locale, &[name]),
            Self::HabitatKnown(name) => Msg::HabitatKnown.with(locale, &[name]),
            Self::HabitatPublishing(name) => Msg::HabitatPublishing.with(locale, &[name]),
            Self::HabitatPublished(name) => Msg::HabitatPublished.with(locale, &[name]),
            Self::HabitatTermsOpen(name) => Msg::HabitatTermsOpen.with(locale, &[name]),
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
                    if is_share(*field) { written(value) } else { value.to_string() }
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
