//! The opening: the game starts with one button and one habitat and opens up step by
//! step, as the player gets further.
//!
//! Nothing here is stored on its own. What is open is a pure function of what the
//! player has done ([`Feats`]), like the achievements: [`Step::of`] says how far the
//! player is, [`Step::opens`] what that step shows, [`is_open`] which habitats can be
//! chosen. The plan is `docs/concept/15-the-game.md`.

use std::collections::BTreeSet;

use domain_habitat::{HabitatId, Level};

/// The seed of every player's first experiment, so that the game can explain what
/// happens in it: the same scenes for everybody.
pub const FIRST_SEED: &str = "TIDEPOOL74";

/// How many generations an experiment has to reach for the step [`Step::Time`].
pub const PATIENCE: u32 = 10;

/// Something a player has done once, in any experiment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Deed {
    /// A generation was finished.
    Generation,
    /// An Evoly reached the refuge.
    Refuge,
    /// An experiment reached [`PATIENCE`] generations.
    Patience,
    /// At least half of a full population survived a generation.
    HalfHome,
}

impl Deed {
    pub const ALL: [Self; 4] = [Self::Generation, Self::Refuge, Self::Patience, Self::HalfHome];
}

/// What a player has done so far, as far as the opening cares.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Feats {
    pub deeds: BTreeSet<Deed>,
    /// The built-in habitats in which a full population survived completely.
    pub mastered: BTreeSet<HabitatId>,
    /// The player does not want to be led: everything is open.
    pub everything: bool,
}

impl Feats {
    fn has_mastered(&self, level: Level) -> bool {
        self.mastered.iter().any(|habitat| habitat.level() == level)
    }
}

/// How far the opening has got. Every step keeps what the steps before it opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// The first start: one habitat, one button.
    Start,
    /// The first generation ended: achievements exist.
    Achievements,
    /// Somebody reached the refuge: an Evoly can be looked into.
    Genes,
    /// Ten generations: evolution needs time, so time can be skipped.
    Time,
    /// Half of a full population survived: experiments can be kept and repeated.
    Saves,
    /// The Open Plain is mastered: there are other habitats.
    Habitats,
    /// A moderate habitat is mastered: population, mutation, lifespan.
    Mutation,
    /// A medium habitat is mastered: genomes that grow, Evolies that travel on.
    Lineage,
    /// A hard habitat is mastered: the temperament, and habitats of one's own.
    Traits,
}

impl Step {
    pub const ALL: [Self; 9] = [
        Self::Start,
        Self::Achievements,
        Self::Genes,
        Self::Time,
        Self::Saves,
        Self::Habitats,
        Self::Mutation,
        Self::Lineage,
        Self::Traits,
    ];
    /// The step with which everything is open.
    pub const LAST: Self = Self::Traits;

    /// Whether `feats` hold what this step asks for - by itself, whatever the steps
    /// before it ask for.
    fn is_met_by(self, feats: &Feats) -> bool {
        match self {
            Self::Start => true,
            Self::Achievements => feats.deeds.contains(&Deed::Generation),
            Self::Genes => feats.deeds.contains(&Deed::Refuge),
            Self::Time => feats.deeds.contains(&Deed::Patience),
            Self::Saves => feats.deeds.contains(&Deed::HalfHome),
            Self::Habitats => feats.mastered.contains(&HabitatId::OpenPlain),
            Self::Mutation => feats.has_mastered(Level::Moderate),
            Self::Lineage => feats.has_mastered(Level::Medium),
            Self::Traits => feats.has_mastered(Level::Hard),
        }
    }

    /// The step the player has earned: the last of an unbroken row of steps whose
    /// conditions are met. The switch "everything open" does not count here.
    #[must_use]
    pub fn earned(feats: &Feats) -> Self {
        Self::ALL.into_iter().take_while(|step| step.is_met_by(feats)).last().unwrap_or(Self::Start)
    }

    /// The step the game shows: the earned one, or the last for a player who
    /// switched the opening off.
    #[must_use]
    pub fn of(feats: &Feats) -> Self {
        if feats.everything { Self::LAST } else { Self::earned(feats) }
    }

    /// The number the concept gives the step, from 0.
    #[must_use]
    pub fn number(self) -> usize {
        Self::ALL.iter().position(|step| *step == self).unwrap_or(0)
    }

    /// Whether `feature` is shown at this step.
    #[must_use]
    pub fn opens(self, feature: Feature) -> bool {
        self >= feature.step()
    }
}

/// A part of the game that is not there from the first start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    /// The achievements page and its entry in the main menu.
    Achievements,
    /// A click on an Evoly shows its genes.
    Inspector,
    /// The speeds above 5x.
    FastSpeeds,
    /// Skipping a number of generations.
    SkipGenerations,
    /// Saving and loading experiments.
    SaveLoad,
    /// The seed and its die.
    Seed,
    /// The choice of a habitat.
    HabitatChoice,
    /// Fast-forward until everybody survives.
    UntilAdapted,
    /// The settings of the population.
    Population,
    /// The settings of mutation.
    Mutation,
    /// Lifespan and the record of descent.
    Life,
    /// The settings of the genome.
    Genome,
    /// The settings of movement.
    Motion,
    /// Founding an experiment with the Evolies of a saved one.
    FoundersFromSave,
    /// Changing the habitat or the settings of a running experiment.
    ChangeHabitat,
    /// How much each trait of the temperament counts. Until then every trait counts
    /// nothing.
    Traits,
    /// The habitat creator.
    Creator,
    /// The settings code.
    SettingsCode,
}

impl Feature {
    pub const ALL: [Self; 18] = [
        Self::Achievements,
        Self::Inspector,
        Self::FastSpeeds,
        Self::SkipGenerations,
        Self::SaveLoad,
        Self::Seed,
        Self::HabitatChoice,
        Self::UntilAdapted,
        Self::Population,
        Self::Mutation,
        Self::Life,
        Self::Genome,
        Self::Motion,
        Self::FoundersFromSave,
        Self::ChangeHabitat,
        Self::Traits,
        Self::Creator,
        Self::SettingsCode,
    ];

    /// The step that opens it.
    #[must_use]
    pub const fn step(self) -> Step {
        match self {
            Self::Achievements => Step::Achievements,
            Self::Inspector => Step::Genes,
            Self::FastSpeeds | Self::SkipGenerations => Step::Time,
            Self::SaveLoad | Self::Seed => Step::Saves,
            Self::HabitatChoice | Self::UntilAdapted => Step::Habitats,
            Self::Population | Self::Mutation | Self::Life => Step::Mutation,
            Self::Genome | Self::Motion | Self::FoundersFromSave | Self::ChangeHabitat => {
                Step::Lineage
            }
            Self::Traits | Self::Creator | Self::SettingsCode => Step::Traits,
        }
    }
}

/// Whether `habitat` can be chosen. Before the step [`Step::Habitats`] there is only
/// the Open Plain; from then on the easy habitats, and every level of which the
/// level below has a mastered habitat.
#[must_use]
pub fn is_open(habitat: HabitatId, feats: &Feats) -> bool {
    if feats.everything || habitat == HabitatId::OpenPlain {
        return true;
    }
    if !Step::of(feats).opens(Feature::HabitatChoice) {
        return false;
    }
    habitat.level().below().is_none_or(|below| feats.has_mastered(below))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mastered(habitats: &[HabitatId]) -> Feats {
        Feats {
            deeds: Deed::ALL.into_iter().collect(),
            mastered: habitats.iter().copied().collect(),
            everything: false,
        }
    }

    #[test]
    fn a_new_player_is_at_the_start_and_sees_none_of_the_features() {
        let feats = Feats::default();
        assert_eq!(Step::of(&feats), Step::Start, "nothing done yet");
        for feature in Feature::ALL {
            assert!(!Step::Start.opens(feature), "{feature:?} is not there at the start");
        }
        let open: Vec<HabitatId> =
            HabitatId::ALL.into_iter().filter(|habitat| is_open(*habitat, &feats)).collect();
        assert_eq!(open, [HabitatId::OpenPlain], "one habitat");
    }

    #[test]
    fn every_step_follows_from_one_more_feat() {
        let mut feats = Feats::default();
        let mut reached = vec![Step::of(&feats)];
        for deed in Deed::ALL {
            feats.deeds.insert(deed);
            reached.push(Step::of(&feats));
        }
        for habitat in
            [HabitatId::OpenPlain, HabitatId::TheWall, HabitatId::Chicane, HabitatId::TheMaze]
        {
            feats.mastered.insert(habitat);
            reached.push(Step::of(&feats));
        }
        assert_eq!(reached, Step::ALL, "one step per feat, in the order of the plan");
        assert_eq!(Step::LAST.number(), 8, "the last step is number 8");
    }

    #[test]
    fn a_step_needs_every_step_before_it() {
        let lucky = Feats { deeds: [Deed::HalfHome, Deed::Refuge].into(), ..Feats::default() };
        assert_eq!(Step::of(&lucky), Step::Start, "no generation finished: still the start");
        let mut impatient = mastered(&[HabitatId::OpenPlain]);
        impatient.deeds.remove(&Deed::Patience);
        assert_eq!(Step::of(&impatient), Step::Genes, "ten generations come before the rest");
        let skipped = mastered(&[HabitatId::OpenPlain, HabitatId::Chicane]);
        assert_eq!(Step::of(&skipped), Step::Habitats, "a medium habitat without a moderate one");
        let other_easy = mastered(&[HabitatId::TheMire]);
        assert_eq!(Step::of(&other_easy), Step::Saves, "the Open Plain itself is asked for");
    }

    #[test]
    fn a_step_keeps_what_the_steps_before_it_opened() {
        for (index, step) in Step::ALL.into_iter().enumerate() {
            for feature in Feature::ALL {
                assert_eq!(
                    step.opens(feature),
                    feature.step().number() <= index,
                    "{step:?} and {feature:?}"
                );
            }
        }
        assert!(
            Feature::ALL.into_iter().all(|feature| Step::LAST.opens(feature)),
            "the last step opens everything"
        );
        for step in Step::ALL.into_iter().skip(1) {
            assert!(
                Feature::ALL.into_iter().any(|feature| feature.step() == step),
                "{step:?} opens something"
            );
        }
    }

    #[test]
    fn a_level_opens_when_a_habitat_of_the_level_below_is_mastered() {
        let open = |feats: &Feats| -> Vec<HabitatId> {
            HabitatId::ALL.into_iter().filter(|habitat| is_open(*habitat, feats)).collect()
        };
        let beginner = mastered(&[]);
        assert_eq!(open(&beginner), [HabitatId::OpenPlain], "before the Open Plain is mastered");
        let first = mastered(&[HabitatId::OpenPlain]);
        assert_eq!(
            open(&first),
            [HabitatId::OpenPlain, HabitatId::TheMire, HabitatId::TheWall],
            "the easy ones and the moderate one"
        );
        let second = mastered(&[HabitatId::OpenPlain, HabitatId::TheWall]);
        assert!(is_open(HabitatId::Chicane, &second), "medium after moderate");
        assert!(is_open(HabitatId::TheIsland, &second), "all of the level");
        assert!(!is_open(HabitatId::TheMaze, &second), "hard waits for a medium one");
        let third = mastered(&[HabitatId::OpenPlain, HabitatId::TheWall, HabitatId::TheIsland]);
        assert!(is_open(HabitatId::TheMaze, &third), "any habitat of the level below is enough");
    }

    #[test]
    fn the_deadly_level_opens_with_an_ultra_habitat_mastered() {
        let below = [HabitatId::OpenPlain, HabitatId::TheWall, HabitatId::Chicane];
        let hard = [HabitatId::TheMaze, HabitatId::TheGauntlet];
        let very_hard = mastered(&[below.as_slice(), hard.as_slice()].concat());
        assert!(is_open(HabitatId::TheWarren, &very_hard), "ultra after very hard");
        assert!(!is_open(HabitatId::TheCatacombs, &very_hard), "deadly waits for an ultra one");
        let ultra = [below.as_slice(), hard.as_slice(), &[HabitatId::TheLabyrinth]].concat();
        assert!(is_open(HabitatId::TheCatacombs, &mastered(&ultra)), "any ultra habitat opens it");
    }

    #[test]
    fn a_player_who_does_not_want_to_be_led_has_everything_but_has_not_earned_it() {
        let feats = Feats { everything: true, ..Feats::default() };
        assert_eq!(Step::of(&feats), Step::LAST, "everything is shown");
        assert!(
            HabitatId::ALL.into_iter().all(|habitat| is_open(habitat, &feats)),
            "every habitat"
        );
        assert_eq!(Step::earned(&feats), Step::Start, "but nothing is earned by the switch");
    }
}
