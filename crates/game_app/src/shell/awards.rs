//! The achievements screen: what was unlocked, and how much is still hidden.

use domain_achievements::AchievementId;
use domain_i18n::Msg;

use super::{Row, Shell};

/// Title and description of an achievement.
pub(super) const fn texts(id: AchievementId) -> (Msg, Msg) {
    match id {
        AchievementId::Abiogenesis => (Msg::AbiogenesisTitle, Msg::AbiogenesisText),
        AchievementId::FirstRefuge => (Msg::FirstRefugeTitle, Msg::FirstRefugeText),
        AchievementId::MassExtinction => (Msg::MassExtinctionTitle, Msg::MassExtinctionText),
        AchievementId::Bottleneck => (Msg::BottleneckTitle, Msg::BottleneckText),
        AchievementId::LazarusTaxon => (Msg::LazarusTaxonTitle, Msg::LazarusTaxonText),
        AchievementId::TotalAdaptation => (Msg::TotalAdaptationTitle, Msg::TotalAdaptationText),
        AchievementId::Stasis => (Msg::StasisTitle, Msg::StasisText),
        AchievementId::Punctuated => (Msg::PunctuatedTitle, Msg::PunctuatedText),
        AchievementId::Century => (Msg::CenturyTitle, Msg::CenturyText),
        AchievementId::Millennium => (Msg::MillenniumTitle, Msg::MillenniumText),
        AchievementId::DeepTime => (Msg::DeepTimeTitle, Msg::DeepTimeText),
        AchievementId::Hecatomb => (Msg::HecatombTitle, Msg::HecatombText),
    }
}

impl Shell {
    /// One line per achievement, in a fixed order: unlocked ones by name, the rest hidden.
    pub(super) fn achievement_rows(&self) -> Vec<Row> {
        let count = [self.achievements.len().to_string(), AchievementId::ALL.len().to_string()];
        let mut rows = vec![
            Row::Title(self.label(Msg::Achievements)),
            Row::Text(Msg::AchievementsCount.with(self.locale, &[&count[0], &count[1]])),
        ];
        rows.extend(AchievementId::ALL.into_iter().map(|id| {
            if self.achievements.contains(&id) {
                let (title, text) = texts(id);
                Row::Text(
                    Msg::AchievementEntry
                        .with(self.locale, &[title.text(self.locale), text.text(self.locale)]),
                )
            } else {
                Row::Text(self.label(Msg::AchievementHidden))
            }
        }));
        rows.push(self.back());
        rows
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::super::Screen;
    use super::*;

    fn shell(unlocked: &[AchievementId]) -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Achievements;
        shell.achievements = unlocked.iter().copied().collect();
        shell
    }

    fn lines(shell: &Shell) -> Vec<String> {
        shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| if let Row::Text(text) = row { Some(text) } else { None })
            .collect()
    }

    #[test]
    fn nothing_unlocked_shows_every_achievement_hidden() {
        let lines = lines(&shell(&[]));
        assert_eq!(lines.first().map(String::as_str), Some("0 of 12 unlocked"), "the count");
        assert_eq!(lines.len(), 13, "the count and one line per achievement");
        assert!(
            lines.iter().skip(1).all(|line| line == "??? - not unlocked yet"),
            "no name or condition leaks: {lines:?}"
        );
    }

    #[test]
    fn unlocked_achievements_are_named_in_their_fixed_place() {
        let lines = lines(&shell(&[AchievementId::Century, AchievementId::Abiogenesis]));
        assert_eq!(lines.first().map(String::as_str), Some("2 of 12 unlocked"), "the count");
        assert_eq!(
            lines.get(1).map(String::as_str),
            Some("Abiogenesis - Finish the first generation"),
            "the first achievement, unlocked"
        );
        assert_eq!(
            lines.get(2).map(String::as_str),
            Some("??? - not unlocked yet"),
            "the second stays hidden"
        );
        assert_eq!(
            lines.get(9).map(String::as_str),
            Some("Century - Simulate 100 generations"),
            "the ninth, unlocked"
        );
    }

    #[test]
    fn the_screen_follows_the_language_and_leads_back() {
        let mut german = shell(&[AchievementId::Bottleneck]);
        german.locale = Locale::De;
        let lines = lines(&german);
        assert!(
            lines.contains(
                &"Flaschenhals - Weniger als 5% überleben, aber mindestens eines".to_owned()
            ),
            "German title and text: {lines:?}"
        );
        assert!(
            matches!(german.panel().rows.last(), Some(Row::Button(label, _)) if label == "Zurück"),
            "the last row leads back"
        );
    }

    #[test]
    fn every_achievement_has_its_own_title_and_text() {
        let mut seen = BTreeSet::new();
        for id in AchievementId::ALL {
            let (title, text) = texts(id);
            for locale in Locale::ALL {
                assert!(seen.insert(title.text(locale).to_owned() + locale.code()), "{id:?} title");
                assert!(seen.insert(text.text(locale).to_owned() + locale.code()), "{id:?} text");
            }
            assert_eq!(title.text(Locale::En), id.title(), "the English title matches the domain");
        }
    }
}
