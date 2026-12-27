//! What the game says when a step opens: one tour per step, each of its stops a callout
//! over the paused experiment. A tour is told once and the career remembers it.

use domain_i18n::Msg;
use domain_opening::Step;

use super::{Effect, Screen, Shell};

/// What a callout points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Nursery,
    Refuge,
    /// The bar that shows how much of the lifespan has passed.
    Lifespan,
    /// The counter of the Evolies in the refuge.
    Counter,
    /// The whole habitat with its Evolies.
    Habitat,
    Sidebar,
    /// The buttons below the habitat.
    Controls,
    /// Nothing on this screen: the callout stands in the middle.
    Nothing,
}

/// One callout of a tour: what it points at, its title and its text.
type Stop = (Target, Msg, Msg);

/// The callouts that explain `step`, in order. Every step has at least one.
pub(crate) const fn stops(step: Step) -> &'static [Stop] {
    match step {
        Step::Start => &[
            (Target::Nursery, Msg::CalloutNurseryTitle, Msg::CalloutNurseryText),
            (Target::Refuge, Msg::CalloutRefugeTitle, Msg::CalloutRefugeText),
            (Target::Lifespan, Msg::CalloutLifespanTitle, Msg::CalloutLifespanText),
            (Target::Counter, Msg::CalloutCullTitle, Msg::CalloutCullText),
        ],
        Step::Achievements => {
            &[(Target::Nothing, Msg::CalloutAchievementsTitle, Msg::CalloutAchievementsText)]
        }
        Step::Genes => &[
            (Target::Habitat, Msg::CalloutInspectTitle, Msg::CalloutInspectText),
            (Target::Sidebar, Msg::CalloutGenesTitle, Msg::CalloutGenesText),
        ],
        Step::Time => &[(Target::Controls, Msg::CalloutTimeTitle, Msg::CalloutTimeText)],
        Step::Saves => &[(Target::Nothing, Msg::CalloutSeedTitle, Msg::CalloutSeedText)],
        // The Open Plain is mastered, and with it the button "Next habitat" is there for
        // the first time, at the foot of the sidebar.
        Step::Habitats => &[
            (Target::Nothing, Msg::CalloutHabitatsTitle, Msg::CalloutHabitatsText),
            (Target::Sidebar, Msg::CalloutNextHabitatTitle, Msg::CalloutNextHabitatText),
        ],
        Step::Mutation => &[(Target::Nothing, Msg::CalloutMutationTitle, Msg::CalloutMutationText)],
        Step::Lineage => &[(Target::Nothing, Msg::CalloutLineageTitle, Msg::CalloutLineageText)],
        Step::Traits => &[(Target::Nothing, Msg::CalloutTraitsTitle, Msg::CalloutTraitsText)],
    }
}

/// The tour being told: the step it explains and the stop it is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tour {
    pub(crate) step: Step,
    pub(crate) stop: usize,
}

/// A callout as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Callout {
    pub(crate) target: Target,
    pub(crate) title: String,
    pub(crate) text: String,
    /// "2 of 4", in a tour with several stops.
    pub(crate) count: Option<String>,
    /// What the button says: there is more, or this was all.
    pub(crate) button: String,
}

/// The number a step is remembered by.
fn mark(step: Step) -> u8 {
    u8::try_from(step.number()).unwrap_or(u8::MAX)
}

impl Shell {
    /// The first open step the game has not explained yet. A player who switched the
    /// opening off is told nothing.
    pub(crate) fn untold(&self) -> Option<Step> {
        if self.feats().everything {
            return None;
        }
        let reached = self.step();
        Step::ALL
            .into_iter()
            .take_while(|step| *step <= reached)
            .find(|step| !self.career.explained.contains(&mark(*step)))
    }

    /// The step whose tour may begin at this generation.
    pub(crate) fn tour_due(&self, generation: u32) -> Option<Step> {
        let waits =
            self.screen != Screen::Lab || self.tour.is_some() || self.told_at == Some(generation);
        if waits { None } else { self.untold() }
    }

    /// Begins the tour that is due, if one is: only in a running experiment, and one
    /// tour per generation, so that the player sees something between two of them.
    pub(crate) fn begin_tour(&mut self, generation: u32) -> bool {
        let Some(step) = self.tour_due(generation) else { return false };
        self.tour = Some(Tour { step, stop: 0 });
        self.told_at = Some(generation);
        true
    }

    /// The callout on screen, in the player's language.
    pub(crate) fn callout(&self) -> Option<Callout> {
        let tour = self.tour?;
        let all = stops(tour.step);
        let (target, title, text) = *all.get(tour.stop)?;
        let seconds = self
            .running
            .as_ref()
            .map_or_else(
                || self.form.config(&self.customs).lifespan_seconds,
                |config| config.lifespan_seconds,
            )
            .to_string();
        let place = tour.stop.saturating_add(1);
        Some(Callout {
            target,
            title: self.label(title),
            text: text.with(self.locale, &[&seconds]),
            count: (all.len() > 1).then(|| {
                Msg::CalloutCount.with(self.locale, &[&place.to_string(), &all.len().to_string()])
            }),
            button: self.label(if place < all.len() { Msg::CalloutNext } else { Msg::CalloutDone }),
        })
    }

    /// The button of the callout: the next stop, or the end of the tour - then the
    /// career notes that this step is explained.
    pub(super) fn next_stop(&mut self) -> Vec<Effect> {
        let Some(tour) = self.tour else { return Vec::new() };
        let next = tour.stop.saturating_add(1);
        if next < stops(tour.step).len() {
            self.tour = Some(Tour { stop: next, ..tour });
            return Vec::new();
        }
        self.tour = None;
        self.career.explained.insert(mark(tour.step));
        vec![Effect::SaveCareer]
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain_achievements::AchievementId;
    use domain_experiment::{ExperimentConfig, HabitatChoice};
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;

    use super::super::UiAction;
    use super::*;

    fn lab() -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Lab;
        shell
    }

    #[test]
    fn every_step_is_explained_and_no_text_is_used_twice() {
        let mut seen = BTreeSet::new();
        for step in Step::ALL {
            assert!(!stops(step).is_empty(), "{step:?} says nothing");
            for (_, title, text) in stops(step) {
                assert!(seen.insert(title.name()), "{title:?} twice");
                assert!(seen.insert(text.name()), "{text:?} twice");
            }
        }
        assert_eq!(seen.len(), 28, "fourteen callouts in all");
    }

    #[test]
    fn the_first_experiment_begins_with_a_tour_of_four_stops() {
        let mut shell = lab();
        assert_eq!(shell.callout(), None, "nothing before the tour begins");
        assert!(shell.begin_tour(1), "a new player is told how the game works");
        assert!(!shell.begin_tour(1), "it does not begin twice");
        let first = shell.callout().expect("a callout");
        assert_eq!(first.target, Target::Nursery, "it starts where the Evolies do");
        assert_eq!(first.title, "The nursery", "its title");
        assert_eq!(
            (first.count.as_deref(), first.button.as_str()),
            (Some("1 of 4"), "Next"),
            "1/4"
        );

        assert!(shell.apply(UiAction::CalloutNext).is_empty(), "nothing to store yet");
        assert!(shell.apply(UiAction::CalloutNext).is_empty(), "nor now");
        let third = shell.callout().expect("the third");
        assert!(
            third.text.contains("20 seconds"),
            "the lifespan of this experiment: {}",
            third.text
        );
        shell.apply(UiAction::CalloutNext);
        let last = shell.callout().expect("the last");
        assert_eq!((last.target, last.button.as_str()), (Target::Counter, "Got it"), "the end");
        assert_eq!(last.count.as_deref(), Some("4 of 4"), "counted");

        assert_eq!(shell.apply(UiAction::CalloutNext), vec![Effect::SaveCareer], "remembered");
        assert_eq!(shell.callout(), None, "the tour is over");
        assert_eq!(shell.career.explained, BTreeSet::from([0]), "step 0 is explained");
        assert!(!shell.begin_tour(2), "and never told again");
        assert!(shell.apply(UiAction::CalloutNext).is_empty(), "no callout, nothing to press");
    }

    #[test]
    fn a_step_is_explained_once_it_opens_and_one_tour_at_a_generation() {
        let mut shell = lab();
        shell.career.explained.insert(0);
        assert_eq!(shell.untold(), None, "step 1 is not open yet");
        shell.achievements.insert(AchievementId::Abiogenesis, None);
        shell.achievements.insert(AchievementId::FirstRefuge, None);
        assert_eq!(shell.untold(), Some(Step::Achievements), "the lowest open step first");

        assert!(shell.begin_tour(2), "at the start of generation 2");
        let only = shell.callout().expect("a callout");
        assert_eq!((only.target, only.count), (Target::Nothing, None), "one stop, not counted");
        assert_eq!(only.button, "Got it", "one stop is the last one");
        shell.apply(UiAction::CalloutNext);
        assert_eq!(shell.untold(), Some(Step::Genes), "the next one is waiting");
        assert!(!shell.begin_tour(2), "but not in the same generation");
        assert!(shell.begin_tour(3), "in the next");
        assert_eq!(shell.callout().map(|callout| callout.target), Some(Target::Habitat), "genes");
    }

    #[test]
    fn the_first_mastered_habitat_explains_the_button_that_leads_on() {
        let mut shell = lab();
        shell.running = Some(ExperimentConfig {
            habitat: HabitatChoice::Preset(HabitatId::OpenPlain),
            ..ExperimentConfig::default()
        });
        shell.achievements.insert(AchievementId::Abiogenesis, None);
        shell.achievements.insert(AchievementId::FirstRefuge, None);
        shell.career.patience = true;
        shell.career.half_home = true;
        shell.career.explained.extend([0, 1, 2, 3, 4]);
        assert_eq!(shell.untold(), None, "nothing new before the Open Plain is mastered");
        assert_eq!(shell.next_habitat(), None, "and no button that leads on");

        shell.career.mastered.insert(HabitatId::OpenPlain);
        assert!(shell.next_habitat().is_some(), "mastered: the button is there");
        assert!(shell.begin_tour(7), "and the game says what it is for");
        let first = shell.callout().expect("other habitats exist");
        assert_eq!(first.count.as_deref(), Some("1 of 2"), "two callouts now");
        shell.apply(UiAction::CalloutNext);
        let second = shell.callout().expect("the button");
        assert_eq!(second.target, Target::Sidebar, "it stands at the foot of the sidebar");
        assert_eq!(second.title, "On to the next habitat", "its title");
        assert!(second.text.contains("\"Next habitat\""), "it names the button: {}", second.text);
        assert_eq!(shell.apply(UiAction::CalloutNext), vec![Effect::SaveCareer], "told once");
        assert!(shell.career.explained.contains(&5), "the career remembers");
        assert!(!shell.begin_tour(8), "and it is not told again");
    }

    #[test]
    fn nothing_is_told_outside_an_experiment_or_with_everything_open() {
        let mut menu = Shell::new(Locale::En, &ExperimentConfig::default());
        assert!(!menu.begin_tour(1), "the main menu is not explained");
        let mut open = lab();
        open.settings.everything_open = true;
        assert_eq!(open.untold(), None, "who opens everything is told nothing");
        assert!(!open.begin_tour(1), "no tour");
        let mut asked = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        asked.screen = Screen::Lab;
        assert!(!asked.begin_tour(1), "nor with --unlocked");
    }

    #[test]
    fn every_callout_has_its_words_in_every_language() {
        for locale in Locale::ALL {
            let mut shell = lab();
            shell.locale = locale;
            assert!(shell.begin_tour(1), "the tour begins");
            let callout = shell.callout().expect("a callout");
            assert!(!callout.title.is_empty() && !callout.text.contains('{'), "{locale:?}");
            assert!(callout.count.is_some_and(|count| count.contains('1')), "{locale:?} counts");
        }
    }
}
