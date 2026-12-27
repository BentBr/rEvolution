//! How far the game has opened for this player, and what that leaves out.
//!
//! Nothing is stored for it: the step follows from the achievements and the career
//! (`domain_opening`). What is not open is not shown, and an action that would need it
//! does nothing.

use std::collections::BTreeSet;

use domain_achievements::{AchievementId, Mastered};
use domain_experiment::{ExperimentConfig, HabitatChoice, seed_from_text};
use domain_genetics::TraitImpact;
use domain_habitat::HabitatId;
use domain_opening::{Deed, FIRST_SEED, Feats, Feature, Step, is_open};

use super::field::Field;
use super::{Screen, Shell};

/// The part of the game a line of the setup belongs to.
pub(crate) const fn feature_of(field: Field) -> Feature {
    match field {
        Field::Habitat => Feature::HabitatChoice,
        Field::Seed => Feature::Seed,
        Field::Founders | Field::Capacity | Field::Brood => Feature::Population,
        Field::Lifespan | Field::Ancestry => Feature::Life,
        Field::MutationRate | Field::MutationStep => Feature::Mutation,
        Field::TopSpeed | Field::RefugeSlow => Feature::Motion,
        Field::Loci
        | Field::LociLimit
        | Field::GrowthChance
        | Field::GrowthBurst
        | Field::DeletionChance => Feature::Genome,
        Field::ImpactVitality
        | Field::ImpactErraticism
        | Field::ImpactCommunity
        | Field::ImpactAggression => Feature::Traits,
    }
}

/// The part of the game a screen belongs to, if it is not there from the start.
const fn feature_behind(screen: Screen) -> Option<Feature> {
    match screen {
        Screen::Load | Screen::SaveDialog | Screen::Lose(_) => Some(Feature::SaveLoad),
        Screen::Achievements | Screen::AchievementsReset => Some(Feature::Achievements),
        Screen::HabitatPicker => Some(Feature::HabitatChoice),
        Screen::FoundersPicker | Screen::Refound => Some(Feature::FoundersFromSave),
        Screen::HabitatChange | Screen::Staged(_) => Some(Feature::ChangeHabitat),
        Screen::Creator
        | Screen::HabitatList
        | Screen::HabitatNameDialog
        | Screen::Unsaved(_)
        | Screen::DeleteHabitat => Some(Feature::Creator),
        _ => None,
    }
}

impl Shell {
    /// What the player has done, as far as the opening cares.
    pub(crate) fn feats(&self) -> Feats {
        let has = |id| self.achievements.contains_key(&id);
        let deeds: BTreeSet<Deed> = [
            (Deed::Generation, has(AchievementId::Abiogenesis)),
            (Deed::Refuge, has(AchievementId::FirstRefuge)),
            (Deed::Patience, self.career.patience),
            (Deed::HalfHome, self.career.half_home),
        ]
        .into_iter()
        .filter_map(|(deed, done)| done.then_some(deed))
        .collect();
        Feats {
            deeds,
            mastered: self.career.mastered.clone(),
            everything: self.settings.everything_open || self.asked.everything,
        }
    }

    /// The step of the opening the game shows.
    pub(crate) fn step(&self) -> Step {
        Step::of(&self.feats())
    }

    /// Whether `feature` is there for this player.
    pub(crate) fn shows(&self, feature: Feature) -> bool {
        self.step().opens(feature)
    }

    /// Whether `screen` can be opened by this player.
    pub(crate) fn reaches(&self, screen: Screen) -> bool {
        feature_behind(screen).is_none_or(|feature| self.shows(feature))
    }

    /// Whether the habitat at `index` - the built-in ones, then the saved ones - can be
    /// chosen for an experiment.
    pub(crate) fn habitat_open(&self, index: usize) -> bool {
        HabitatId::ALL.get(index).map_or_else(
            || self.shows(Feature::HabitatChoice),
            |habitat| is_open(*habitat, &self.feats()),
        )
    }

    /// What the achievements have to know about the player's way through the game:
    /// the habitats mastered, and whether every step of the opening was earned.
    pub(crate) fn standing(&self) -> (Mastered, bool) {
        let mastered = Mastered::of(self.career.mastered.iter().copied());
        (mastered, Step::earned(&self.feats()) == Step::LAST)
    }

    /// The experiment `config` as far as the game has opened: what the player cannot
    /// choose yet is what the opening chose. The temperament counts nothing before its
    /// step, the seed is the one the game explains, the habitat is an open one.
    pub(crate) fn staged(&self, mut config: ExperimentConfig) -> ExperimentConfig {
        if !self.shows(Feature::Traits) {
            config.traits = TraitImpact::NONE;
            config.reproduction.erraticism = 0.0;
        }
        if !self.shows(Feature::Seed)
            && !self.asked.seed
            && let Some(seed) = seed_from_text(FIRST_SEED)
        {
            config.seed = seed;
        }
        let open = match &config.habitat {
            HabitatChoice::Preset(habitat) => is_open(*habitat, &self.feats()),
            HabitatChoice::Custom { .. } => self.shows(Feature::HabitatChoice),
        };
        if !open {
            config.habitat = HabitatId::OpenPlain.into();
        }
        config
    }

    /// Brings the form to a habitat that is open, if the chosen one is not.
    pub(super) fn settle_habitat(&mut self) {
        if !self.habitat_open(self.form.habitat_index()) {
            self.form.pick_habitat(0, self.customs.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_i18n::{Locale, Msg};

    use super::super::{Effect, Row, UiAction};
    use super::*;

    fn new_player() -> Shell {
        Shell::new(Locale::En, &ExperimentConfig::default())
    }

    fn after(deeds: &[AchievementId], mastered: &[HabitatId]) -> Shell {
        let mut shell = new_player();
        shell.achievements = deeds.iter().map(|id| (*id, None)).collect();
        shell.career.patience = true;
        shell.career.half_home = true;
        shell.career.mastered = mastered.iter().copied().collect();
        shell
    }

    const BOTH: [AchievementId; 2] = [AchievementId::Abiogenesis, AchievementId::FirstRefuge];

    fn buttons(shell: &Shell) -> Vec<UiAction> {
        shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| match row {
                Row::Button(_, action) => Some(action),
                _ => None,
            })
            .collect()
    }

    fn groups(shell: &Shell) -> Vec<String> {
        shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| match row {
                Row::Group(name) => Some(name),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_new_player_finds_a_new_experiment_the_settings_and_the_way_out() {
        let shell = new_player();
        assert_eq!(shell.step(), Step::Start, "nothing done yet");
        assert_eq!(
            buttons(&shell),
            [UiAction::Open(Screen::Setup), UiAction::Open(Screen::Settings), UiAction::Quit],
            "three entries"
        );
        let mut setup = new_player();
        setup.apply(UiAction::Open(Screen::Setup));
        assert_eq!(groups(&setup), Vec::<String>::new(), "no settings yet");
        assert_eq!(buttons(&setup), [UiAction::Start, UiAction::Cancel], "start, or go back");
        let steppers =
            setup.panel().rows.into_iter().filter(|row| matches!(row, Row::Stepper { .. }));
        assert_eq!(steppers.count(), 0, "nothing to set, not even the habitat");
    }

    #[test]
    fn the_first_experiment_is_the_one_the_game_explains() {
        let mut shell = new_player();
        shell.apply(UiAction::Open(Screen::Setup));
        let effects = shell.apply(UiAction::Start);
        let [Effect::Start(config)] = effects.as_slice() else {
            panic!("the experiment starts: {effects:?}");
        };
        assert_eq!(Some(config.seed), seed_from_text(FIRST_SEED), "always the same seed");
        assert_eq!(config.habitat, HabitatId::OpenPlain.into(), "in the Open Plain");
        assert_eq!(config.traits, TraitImpact::NONE, "the temperament counts nothing yet");
        assert!(config.reproduction.erraticism.abs() < f32::EPSILON, "nor for mutation");
    }

    #[test]
    fn what_is_not_open_cannot_be_reached_another_way() {
        let mut shell = new_player();
        for closed in [Screen::Load, Screen::Creator, Screen::Achievements, Screen::HabitatPicker] {
            shell.apply(UiAction::Open(closed));
            assert_eq!(shell.screen, Screen::MainMenu, "{closed:?} stays closed");
        }
        shell.apply(UiAction::Open(Screen::Setup));
        shell.apply(UiAction::PickHabitat(3));
        assert_eq!(shell.form.habitat_index(), 0, "a locked habitat is not chosen");
    }

    #[test]
    fn the_menu_and_the_setup_grow_with_every_step() {
        let first = after(&[AchievementId::Abiogenesis], &[]);
        assert!(
            buttons(&first).contains(&UiAction::Open(Screen::Achievements)),
            "the first achievement brings its page"
        );
        let mut saver = after(&BOTH, &[]);
        assert_eq!(saver.step(), Step::Saves, "half of a full population got home");
        assert!(buttons(&saver).contains(&UiAction::Open(Screen::Load)), "saves can be loaded");
        saver.apply(UiAction::Open(Screen::Setup));
        assert_eq!(groups(&saver), [Msg::GroupPopulation.text(Locale::En)], "the seed appears");
        let mut chooser = after(&BOTH, &[HabitatId::OpenPlain]);
        chooser.apply(UiAction::Open(Screen::Setup));
        chooser.apply(UiAction::PickHabitat(2));
        assert_eq!(chooser.form.habitat_index(), 2, "The Wall is open now");
        chooser.apply(UiAction::PickHabitat(3));
        assert_eq!(chooser.form.habitat_index(), 2, "the Chicane is not");
        let mut breeder = after(&BOTH, &[HabitatId::OpenPlain, HabitatId::TheWall]);
        breeder.apply(UiAction::Open(Screen::Setup));
        let names = |msgs: &[Msg]| -> Vec<String> {
            msgs.iter().map(|msg| msg.text(Locale::En).to_owned()).collect()
        };
        assert_eq!(
            groups(&breeder),
            names(&[Msg::GroupPopulation, Msg::GroupLife, Msg::GroupMutation]),
            "population, life and mutation"
        );
        let all =
            [HabitatId::OpenPlain, HabitatId::TheWall, HabitatId::Chicane, HabitatId::TheMaze];
        let mut master = after(&BOTH, &all);
        assert_eq!(master.step(), Step::LAST, "every step");
        assert!(buttons(&master).contains(&UiAction::Open(Screen::Creator)), "the creator");
        master.apply(UiAction::Open(Screen::Setup));
        assert_eq!(groups(&master).len(), 6, "every group of settings");
        assert!(master.standing().1, "and the opening is behind the player");
    }

    #[test]
    fn stepping_through_the_habitats_passes_over_the_locked_ones() {
        let mut shell = after(&BOTH, &[HabitatId::OpenPlain]);
        shell.apply(UiAction::Open(Screen::Setup));
        let mut seen = Vec::new();
        let start = shell.form.habitat_index();
        for _ in 0..4 {
            shell.apply(UiAction::Adjust(Field::Habitat, super::super::Step::Up));
            seen.push(shell.form.habitat_index());
        }
        assert_eq!(start, 2, "the form starts at The Wall, which is open");
        assert_eq!(seen, [0, 1, 2, 0], "past the locked ones: the Plain, the Mire, the Wall");
    }

    #[test]
    fn the_switch_opens_everything_without_earning_it() {
        let mut shell = new_player();
        shell.apply(UiAction::OpenEverything);
        assert_eq!(shell.step(), Step::LAST, "everything is there");
        assert!(shell.settings.everything_open, "and it is remembered");
        assert_eq!(shell.standing(), (Mastered::default(), false), "but nothing is earned");
        assert!(shell.habitat_open(5), "every habitat");
        shell.apply(UiAction::OpenEverything);
        assert_eq!(shell.step(), Step::Start, "and back");
    }

    #[test]
    fn a_seed_from_the_command_line_is_kept_and_a_locked_habitat_is_not() {
        let asked =
            ExperimentConfig { seed: 7, habitat: HabitatId::Chicane.into(), ..Default::default() };
        let mut shell = Shell::new(Locale::En, &asked);
        shell.asked.seed = true;
        let staged = shell.staged(asked);
        assert_eq!(staged.seed, 7, "the seed that was asked for");
        assert_eq!(staged.habitat, HabitatId::OpenPlain.into(), "the only habitat open");
    }
}
