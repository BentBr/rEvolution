//! The language of the operating system, for a player who has not chosen one.

use domain_i18n::Locale;
use infra_persistence::Settings;

/// The first of the languages the operating system lists, most wanted first, that the
/// game is written in.
pub(crate) fn spoken(tags: impl IntoIterator<Item = String>) -> Option<Locale> {
    tags.into_iter().find_map(|tag| Locale::from_tag(&tag))
}

/// The language this player's operating system is set to, if the game has it.
pub(crate) fn of_the_system() -> Option<Locale> {
    spoken(sys_locale::get_locales())
}

/// The settings a start goes by: while the player has chosen no language, the one of
/// the `system` - English where the game does not have it.
pub(crate) fn settled(settings: Settings, system: Option<Locale>) -> Settings {
    if settings.language_from_system {
        Settings { locale: system.unwrap_or_default(), ..settings }
    } else {
        settings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|tag| (*tag).to_owned()).collect()
    }

    #[test]
    fn the_first_language_the_game_has_is_taken() {
        assert_eq!(spoken(tags(&["de-DE", "en-US"])), Some(Locale::De), "the most wanted one");
        assert_eq!(spoken(tags(&["ja-JP", "pt_BR.UTF-8"])), Some(Locale::Pt), "the next it has");
        assert_eq!(spoken(tags(&["ja-JP", "zh-Hans"])), None, "none of them");
        assert_eq!(spoken(tags(&[])), None, "a system that names no language");
    }

    #[test]
    fn the_system_decides_only_until_the_player_has_chosen() {
        let fresh = Settings::default();
        assert!(fresh.language_from_system, "a first start follows the system");
        assert_eq!(settled(fresh, Some(Locale::Sv)).locale, Locale::Sv, "its language");
        assert_eq!(settled(fresh, None).locale, Locale::En, "English where the game lacks it");
        assert!(settled(fresh, Some(Locale::Sv)).language_from_system, "and it stays that way");
        // The system changed its language: the game follows at the next start.
        let followed = Settings { locale: Locale::Sv, ..fresh };
        assert_eq!(settled(followed, Some(Locale::Fr)).locale, Locale::Fr, "the new one");
        let chosen = Settings { locale: Locale::Pl, language_from_system: false, ..fresh };
        assert_eq!(settled(chosen, Some(Locale::Sv)), chosen, "a chosen language is kept");
    }
}
