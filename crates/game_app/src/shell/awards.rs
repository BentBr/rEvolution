//! The achievements screen: what was unlocked, and how much is still hidden.

use domain_achievements::AchievementId;
use domain_i18n::Msg;

use super::field::preset_name;
use super::panel::{Card, Picture};
use super::{Row, Screen, Shell, UiAction};

/// Title and description of an achievement.
pub(crate) const fn texts(id: AchievementId) -> (Msg, Msg) {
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
        AchievementId::Eon => (Msg::EonTitle, Msg::EonText),
        AchievementId::Supereon => (Msg::SupereonTitle, Msg::SupereonText),
        AchievementId::Megadeath => (Msg::MegadeathTitle, Msg::MegadeathText),
        AchievementId::GreatDying => (Msg::GreatDyingTitle, Msg::GreatDyingText),
        AchievementId::CValueParadox => (Msg::CValueParadoxTitle, Msg::CValueParadoxText),
        AchievementId::TarPit => (Msg::TarPitTitle, Msg::TarPitText),
        AchievementId::NicheConstruction => {
            (Msg::NicheConstructionTitle, Msg::NicheConstructionText)
        }
        AchievementId::AdaptiveRadiation => {
            (Msg::AdaptiveRadiationTitle, Msg::AdaptiveRadiationText)
        }
        AchievementId::CambrianExplosion => {
            (Msg::CambrianExplosionTitle, Msg::CambrianExplosionText)
        }
        AchievementId::LongTermExperiment => {
            (Msg::LongTermExperimentTitle, Msg::LongTermExperimentText)
        }
        AchievementId::TreeOfLife => (Msg::TreeOfLifeTitle, Msg::TreeOfLifeText),
        AchievementId::Mastered(habitat) => (preset_name(habitat), Msg::MasteredText),
        AchievementId::Cosmopolitan => (Msg::CosmopolitanTitle, Msg::CosmopolitanText),
        AchievementId::Ontogeny => (Msg::OntogenyTitle, Msg::OntogenyText),
        AchievementId::Extremophile => (Msg::ExtremophileTitle, Msg::ExtremophileText),
        AchievementId::Panspermia => (Msg::PanspermiaTitle, Msg::PanspermiaText),
        AchievementId::InvasiveSpecies => (Msg::InvasiveSpeciesTitle, Msg::InvasiveSpeciesText),
    }
}

/// Every achievement in the two groups of the page: one per built-in habitat, and
/// the milestones. Each group keeps the fixed order of `AchievementId::ALL`.
pub(crate) fn grouped() -> (Vec<AchievementId>, Vec<AchievementId>) {
    AchievementId::ALL.into_iter().partition(|id| matches!(id, AchievementId::Mastered(_)))
}

impl Shell {
    /// Whether this achievement exists in this start of the game: some need a store.
    pub(crate) const fn lists(&self, id: AchievementId) -> bool {
        self.at_a_store() || !id.needs_store()
    }

    /// How many achievements are unlocked, of how many there are in this start.
    pub(crate) fn achieved(&self) -> (usize, usize) {
        let part = self.achievements.keys().filter(|id| self.lists(**id)).count();
        (part, AchievementId::ALL.into_iter().filter(|id| self.lists(*id)).count())
    }

    /// One card per achievement, in a fixed order: unlocked ones with their badge, what
    /// they took and when; the rest by name only, behind a padlock.
    pub(super) fn achievement_rows(&self) -> Vec<Row> {
        let (part, whole) = self.achieved();
        let mut rows = vec![
            Row::Title(self.label(Msg::Achievements)),
            Row::Progress { part, whole },
            Row::Text(
                Msg::AchievementsCount.with(self.locale, &[&part.to_string(), &whole.to_string()]),
            ),
        ];
        let (habitats, milestones) = grouped();
        for (heading, group) in
            [(Msg::AchievementsHabitats, habitats), (Msg::AchievementsMilestones, milestones)]
        {
            rows.push(Row::Group(self.label(heading)));
            let listed = group.into_iter().filter(|id| self.lists(*id));
            rows.extend(listed.map(|id| self.achievement_card(id)));
        }
        if !self.achievements.is_empty() {
            rows.push(
                self.button(Msg::AchievementsReset, UiAction::Open(Screen::AchievementsReset)),
            );
        }
        rows.push(self.back());
        rows
    }

    /// The card of one achievement: its badge, what it took and when - or a padlock.
    fn achievement_card(&self, id: AchievementId) -> Row {
        {
            let (title, text) = texts(id);
            let unlocked = self.achievements.get(&id);
            let lines = match unlocked {
                Some(Some(moment)) => {
                    vec![self.label(text), moment.localized(self.locale)]
                }
                // Unlocked before moments were recorded.
                Some(None) => vec![self.label(text)],
                // The name is no secret; how to earn it stays one.
                None => vec![self.label(Msg::AchievementLocked)],
            };
            Row::Card(Card {
                picture: Picture::Badge(unlocked.map(|_| id)),
                title: self.label(title),
                lines,
                action: None,
                chosen: false,
                standing: None,
                remove: None,
                fresh: false,
                dates: Vec::new(),
            })
        }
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
    use crate::shell::Carrier;

    fn shell(unlocked: &[AchievementId]) -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Achievements;
        shell.achievements = unlocked.iter().map(|id| (*id, None)).collect();
        shell
    }

    fn lines(shell: &Shell) -> Vec<String> {
        shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| match row {
                Row::Text(text) => Some(text),
                // A card reads "name - what it took | when".
                Row::Card(card) => Some(format!("{} - {}", card.title, card.lines.join(" | "))),
                _ => None,
            })
            .collect()
    }

    fn badges(shell: &Shell) -> Vec<Picture> {
        shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| if let Row::Card(card) = row { Some(card.picture) } else { None })
            .collect()
    }

    #[test]
    fn nothing_unlocked_shows_every_name_but_no_condition() {
        let lines = lines(&shell(&[]));
        assert_eq!(lines.first().map(String::as_str), Some("0 of 38 unlocked"), "the count");
        assert_eq!(lines.len(), 39, "the count and one line per achievement");
        let (habitats, milestones) = grouped();
        assert_eq!((habitats.len(), milestones.len()), (12, 28), "twelve habitats, the rest");
        let milestones = milestones.into_iter().filter(|id| !id.needs_store());
        for (line, id) in lines.iter().skip(1).zip(habitats.into_iter().chain(milestones)) {
            let (title, condition) = texts(id);
            assert_eq!(
                line,
                &format!("{} - Not unlocked yet", title.text(Locale::En)),
                "{id:?}: its name, and that it is still locked"
            );
            assert!(
                !line.contains(condition.text(Locale::En)),
                "{id:?}: how to earn it does not leak: {line}"
            );
        }
        assert_eq!(badges(&shell(&[])), vec![Picture::Badge(None); 38], "a padlock each");
        assert!(
            shell(&[]).panel().rows.contains(&Row::Progress { part: 0, whole: 38 }),
            "the bar is empty"
        );
    }

    #[test]
    fn what_needs_a_store_is_listed_and_counted_only_at_one() {
        let store_only = [AchievementId::Panspermia, AchievementId::InvasiveSpecies];
        // Unlocked at a store, then started without it: they are not there.
        let mut shown = shell(&[AchievementId::Abiogenesis, AchievementId::Panspermia]);
        assert_eq!(shown.achieved(), (1, 38), "neither listed nor counted");
        let alone = lines(&shown);
        assert_eq!(alone.first().map(String::as_str), Some("1 of 38 unlocked"), "the count");
        assert!(!alone.iter().any(|line| line.starts_with("Panspermia")), "not on the page");
        for id in store_only {
            assert!(!shown.lists(id), "{id:?} does not exist without a store");
        }

        shown.carrier = Carrier::Store;
        assert_eq!(shown.achieved(), (2, 40), "at a store both exist");
        let at_store = lines(&shown);
        assert_eq!(at_store.first().map(String::as_str), Some("2 of 40 unlocked"), "the count");
        let shared = "Panspermia - Share a habitat in the Steam Workshop".to_owned();
        assert!(at_store.contains(&shared), "unlocked, with what it took: {at_store:?}");
        let other = "Invasive Species - Not unlocked yet".to_owned();
        assert!(at_store.contains(&other), "and the other by name");
    }

    #[test]
    fn unlocked_achievements_are_named_in_their_fixed_place() {
        let lines = lines(&shell(&[AchievementId::Century, AchievementId::Abiogenesis]));
        assert_eq!(lines.first().map(String::as_str), Some("2 of 38 unlocked"), "the count");
        assert_eq!(
            lines.get(13).map(String::as_str),
            Some("Abiogenesis - Finish the first generation"),
            "the first achievement, unlocked"
        );
        assert_eq!(
            lines.get(14).map(String::as_str),
            Some("First Refuge - Not unlocked yet"),
            "the second is named but not explained"
        );
        assert_eq!(
            lines.get(21).map(String::as_str),
            Some("Century - Simulate 100 generations"),
            "the ninth, unlocked"
        );
        let shown = shell(&[AchievementId::Century, AchievementId::Abiogenesis]);
        let badges = badges(&shown);
        assert_eq!(badges[0], Picture::Badge(None), "the habitats come first: none mastered");
        assert_eq!(badges[12], Picture::Badge(Some(AchievementId::Abiogenesis)), "its own badge");
        assert_eq!(badges[13], Picture::Badge(None), "a padlock for a locked one");
        assert_eq!(badges[20], Picture::Badge(Some(AchievementId::Century)), "the ninth milestone");
        assert!(shown.panel().rows.contains(&Row::Progress { part: 2, whole: 38 }), "the bar");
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
            // The achievements of the habitats are told apart by the habitat, which is
            // their title: what they ask for is the same, and nobody else asks for it.
            let shared = matches!(id, AchievementId::Mastered(_));
            assert_eq!(text == Msg::MasteredText, shared, "{id:?}: only a habitat is mastered");
            for locale in Locale::ALL {
                assert!(seen.insert(title.text(locale).to_owned() + locale.code()), "{id:?} title");
                let fresh = seen.insert(text.text(locale).to_owned() + locale.code());
                assert!(fresh || shared, "{id:?} text");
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
            lines(&shell).get(13).map(String::as_str),
            Some("Abiogenesis - Finish the first generation | 23/12/2026 18:04"),
            "English: day/month/year"
        );
        shell.locale = Locale::De;
        assert_eq!(
            lines(&shell).get(13).map(String::as_str),
            Some("Abiogenese - Die erste Generation abschließen | 23.12.2026 18:04"),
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
