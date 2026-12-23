//! The achievements screen: what was unlocked, and how much is still hidden.

use domain_achievements::AchievementId;
use domain_i18n::Msg;

use super::{Row, Screen, Shell, UiAction};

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
            let (title, text) = texts(id);
            let (title, text) = (title.text(self.locale), text.text(self.locale));
            Row::Text(match self.achievements.get(&id) {
                Some(Some(moment)) => Msg::AchievementEntryDated
                    .with(self.locale, &[title, text, &moment.localized(self.locale)]),
                // Unlocked before moments were recorded.
                Some(None) => Msg::AchievementEntry.with(self.locale, &[title, text]),
                // The name is no secret; how to earn it stays one.
                None => Msg::AchievementHidden.with(self.locale, &[title]),
            })
        }));
        if !self.achievements.is_empty() {
            rows.push(
                self.button(Msg::AchievementsReset, UiAction::Open(Screen::AchievementsReset)),
            );
        }
        rows.push(self.back());
        rows
    }

    /// The question before every unlocked achievement is removed.
    pub(super) fn achievement_reset_rows(&self) -> Vec<Row> {
        vec![
            Row::Title(self.label(Msg::AchievementsReset)),
            Row::Text(self.label(Msg::AchievementsResetConfirm)),
            self.button(Msg::AchievementsResetYes, UiAction::ResetAchievements),
            self.back(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;

    fn shell(unlocked: &[AchievementId]) -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Achievements;
        shell.achievements = unlocked.iter().map(|id| (*id, None)).collect();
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
    fn nothing_unlocked_shows_every_name_but_no_condition() {
        let lines = lines(&shell(&[]));
        assert_eq!(lines.first().map(String::as_str), Some("0 of 12 unlocked"), "the count");
        assert_eq!(lines.len(), 13, "the count and one line per achievement");
        for (line, id) in lines.iter().skip(1).zip(AchievementId::ALL) {
            let (title, condition) = texts(id);
            assert_eq!(
                line,
                &format!("{} - not unlocked yet", title.text(Locale::En)),
                "{id:?}: its name, and that it is still locked"
            );
            assert!(
                !line.contains(condition.text(Locale::En)),
                "{id:?}: how to earn it does not leak: {line}"
            );
        }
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
            Some("First Refuge - not unlocked yet"),
            "the second is named but not explained"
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

    #[test]
    fn an_unlocked_achievement_shows_when_in_the_way_the_language_writes_dates() {
        let mut shell = shell(&[]);
        let moment = domain_i18n::DateTime::new(2026, 12, 23, 18, 4, 11);
        shell.achievements.insert(AchievementId::Abiogenesis, moment);
        assert_eq!(
            lines(&shell).get(1).map(String::as_str),
            Some("Abiogenesis - Finish the first generation (23/12/2026 18:04)"),
            "English: day/month/year"
        );
        shell.locale = Locale::De;
        assert_eq!(
            lines(&shell).get(1).map(String::as_str),
            Some("Abiogenese - Die erste Generation abschließen (23.12.2026 18:04)"),
            "German: day.month.year"
        );
    }

    #[test]
    fn reset_is_offered_only_when_there_is_something_to_reset_and_asks_first() {
        let labels = |shell: &Shell| -> Vec<String> {
            shell
                .panel()
                .rows
                .into_iter()
                .filter_map(|row| if let Row::Button(label, _) = row { Some(label) } else { None })
                .collect()
        };
        assert_eq!(labels(&shell(&[])), ["Back"], "nothing unlocked, nothing to reset");
        let mut some = shell(&[AchievementId::Century]);
        assert_eq!(labels(&some), ["Reset achievements", "Back"], "the button appears");
        assert!(
            some.panel().rows.contains(&Row::Button(
                "Reset achievements".to_owned(),
                UiAction::Open(Screen::AchievementsReset)
            )),
            "it opens the question, it does not reset by itself"
        );
        some.screen = Screen::AchievementsReset;
        assert_eq!(labels(&some), ["Yes, reset", "Back"], "yes or back");
        assert!(
            lines(&some).iter().any(|line| line.contains("cannot be undone")),
            "the question says what is at stake: {:?}",
            lines(&some)
        );
    }
}
