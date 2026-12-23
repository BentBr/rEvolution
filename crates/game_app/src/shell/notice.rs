//! One-line messages for the player, and the names a habitat may not take.

use domain_achievements::AchievementId;
use domain_habitat::{HabitatFlaw, HabitatId};
use domain_i18n::{Locale, Msg, size};

use super::awards;
use super::form::preset_name;

/// A one-line message for the player, kept until the next action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Notice {
    /// Saved under this name; the file has this many bytes.
    Saved(String, u64),
    SaveFailed(String),
    LoadFailed(String),
    NameRequired,
    /// The name belongs to a built-in habitat.
    NameReserved,
    HabitatSaved(String),
    Flaw(HabitatFlaw),
    /// Fast-forward stopped: every Evoly survived this generation.
    AllSurvived(u32),
    /// Fast-forward ran the generations it was asked for; this is the last one.
    FastDone(u32),
    Unlocked(AchievementId),
    AchievementsReset,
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
    pub(crate) fn text(&self, locale: Locale) -> String {
        match self {
            Self::Saved(name, bytes) => Msg::Saved.with(locale, &[name, &size(*bytes, locale)]),
            Self::SaveFailed(reason) => Msg::SaveFailed.with(locale, &[reason]),
            Self::LoadFailed(reason) => Msg::LoadFailed.with(locale, &[reason]),
            Self::NameRequired => Msg::NameRequired.text(locale).to_owned(),
            Self::NameReserved => Msg::NameReserved.text(locale).to_owned(),
            Self::HabitatSaved(name) => Msg::HabitatSaved.with(locale, &[name]),
            Self::Flaw(flaw) => flaw_text(*flaw).text(locale).to_owned(),
            Self::AllSurvived(generation) => {
                Msg::FastReached.with(locale, &[&generation.to_string()])
            }
            Self::FastDone(generation) => Msg::FastDone.with(locale, &[&generation.to_string()]),
            Self::AchievementsReset => Msg::AchievementsResetDone.text(locale).to_owned(),
            Self::Unlocked(id) => {
                Msg::AchievementUnlocked.with(locale, &[awards::texts(*id).0.text(locale)])
            }
        }
    }
}
