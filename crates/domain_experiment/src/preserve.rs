//! Preserving a generation: born again and again, the same every time.

use domain_ancestry::{Ancestry, Pedigree};
use domain_genetics::Genome;
use domain_prng::Prng;
use serde::{Deserialize, Serialize};

use crate::{Deed, Experiment};

/// What a generation is born from: enough to birth the very same one again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Start {
    pub(crate) prng: Prng,
    pub(crate) population: Vec<Genome>,
    pub(crate) ancestry: Vec<Ancestry>,
    pub(crate) pedigree: Option<Pedigree>,
    pub(crate) parents: Vec<usize>,
}

impl Experiment {
    pub(crate) fn start(&self) -> Start {
        Start {
            prng: self.prng.clone(),
            population: self.population.clone(),
            ancestry: self.ancestry.clone(),
            pedigree: self.pedigree.clone(),
            parents: self.parents.clone(),
        }
    }

    /// Preserves a generation, or gives it back to nature.
    ///
    /// Preserved is the last generation everyone survived, however many generations
    /// have mutated away from it since - as long as the habitat, the settings and the
    /// lineage are still the ones it lived with. Where there is none, it is the
    /// generation culled last - the one whose result the player has just seen - or,
    /// before the first cull, the one that is running or about to be born. From the
    /// next birth on that very generation is born again and again: the same genomes at
    /// the same places with the same chances, so its result repeats.
    /// Such a generation is shown, not recorded: the chronicle stands still and nothing
    /// is bred. Back to nature, the next cull counts again and its survivors breed.
    pub fn preserve(&mut self, on: bool) {
        if on == self.kept.is_some() {
            return;
        }
        self.kept = on
            .then(|| {
                self.full.clone().or_else(|| self.culled.clone()).or_else(|| self.born.clone())
            })
            .map(|seen| seen.unwrap_or_else(|| self.start()));
        self.note(Deed::Preserved(on));
    }

    /// Whether there is a generation everyone survived to go back to: preserving then
    /// keeps that one, not the generation culled last.
    #[must_use]
    pub const fn has_full_house(&self) -> bool {
        self.full.is_some()
    }

    /// Whether a generation is preserved.
    #[must_use]
    pub const fn is_preserved(&self) -> bool {
        self.kept.is_some()
    }
}

#[cfg(test)]
mod tests {
    use domain_chronicle::GenerationRecord;
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;
    use domain_simulation::Generation;

    use super::*;
    use crate::ExperimentConfig;

    fn small(habitat: HabitatId) -> ExperimentConfig {
        ExperimentConfig {
            habitat: habitat.into(),
            founders: 30,
            lifespan_seconds: 12,
            reproduction: Reproduction { carrying_capacity: 60, ..Reproduction::default() },
            ..ExperimentConfig::default()
        }
    }

    /// How a generation went, without its number: what a preserved one has to repeat.
    fn outcome(record: GenerationRecord) -> (u32, u32, u32, u32, u32) {
        (record.population, record.survivors, record.perished, record.eaten, record.mired)
    }

    #[test]
    fn a_preserved_generation_is_born_again_and_again_and_not_recorded() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let records: Vec<GenerationRecord> = (0..6).map(|_| experiment.advance()).collect();
        let last = *records.last().unwrap();
        assert!(!experiment.is_preserved(), "nature at first");
        experiment.preserve(true);
        assert!(experiment.is_preserved(), "preserved");
        let before = experiment.chronicle().clone();
        for round in 0..5 {
            let again = experiment.advance();
            assert_eq!(outcome(again), outcome(last), "round {round}: the same generation");
        }
        assert_eq!(experiment.chronicle(), &before, "the chronicle stands still meanwhile");
        assert_eq!(experiment.upcoming_generation(), 7, "and so does the count of generations");
    }

    #[test]
    fn a_preserved_generation_is_the_same_tick_by_tick() {
        let mut experiment = Experiment::new(small(HabitatId::TheWall));
        experiment.advance();
        experiment.preserve(true);
        let first = experiment.begin();
        let places = |generation: &Generation| -> Vec<domain_math::Vec2> {
            generation.evolies().iter().map(domain_simulation::Evoly::position).collect()
        };
        let mut one = first.clone();
        one.run_to_end(experiment.habitat());
        experiment.conclude(one.clone());
        let second = experiment.begin();
        assert_eq!(places(&second), places(&first), "born at the same places");
        let mut two = second;
        two.run_to_end(experiment.habitat());
        assert_eq!(places(&two), places(&one), "and ending at the same places");
    }

    #[test]
    fn back_to_nature_the_survivors_breed_and_the_history_goes_on() {
        let history = |switch_at: Option<u32>| -> Vec<GenerationRecord> {
            let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
            for round in 0..12 {
                if switch_at == Some(round) {
                    experiment.preserve(true);
                }
                if switch_at.is_some_and(|at| round == at + 3) {
                    experiment.preserve(false);
                }
                experiment.advance();
            }
            experiment.chronicle().records().to_vec()
        };
        let plain = history(None);
        let kept = history(Some(4));
        assert_eq!(plain.len(), 12, "twelve generations in nature");
        assert_eq!(kept.len(), 9, "three of twelve were preserved ones: shown, not recorded");
        assert_eq!(kept.get(..4), plain.get(..4), "the same history until the switch");
        assert_eq!(kept, history(Some(4)), "the switch is part of the history: it replays");
        let numbers: Vec<u32> = kept.iter().map(|record| record.generation).collect();
        assert_eq!(numbers, (1..=9).collect::<Vec<u32>>(), "numbered without a gap");
    }

    #[test]
    fn before_the_first_cull_the_generation_about_to_be_born_is_preserved() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        experiment.preserve(true);
        let first = experiment.advance();
        let second = experiment.advance();
        assert_eq!(outcome(first), outcome(second), "the founders, again");
        assert_eq!(experiment.chronicle().generations(), 0, "nothing recorded");
        experiment.preserve(true);
        experiment.preserve(false);
        assert!(!experiment.is_preserved(), "given back");
        experiment.advance();
        assert_eq!(experiment.chronicle().generations(), 1, "now it counts");
    }

    #[test]
    fn a_generation_everyone_survived_is_survived_by_everyone_for_as_long_as_it_is_kept() {
        // No temperament: nothing but the way east decides, and the open plain is learnt.
        let calm = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            traits: domain_genetics::TraitImpact::NONE,
            ..ExperimentConfig::default()
        };
        let mut experiment = Experiment::new(calm);
        let mut adapted = None;
        for _ in 0..400 {
            let record = experiment.advance();
            if record.is_total_adaptation() {
                adapted = Some(record);
                break;
            }
        }
        let adapted = adapted.expect("the open plain is adapted to within 400 generations");
        experiment.preserve(true);
        for round in 0..10 {
            let again = experiment.advance();
            assert!(again.is_total_adaptation(), "round {round}: everyone survives again");
            assert_eq!(outcome(again), outcome(adapted), "round {round}: the very same");
        }
        experiment.preserve(false);
        let free = experiment.advance();
        assert_eq!(free.generation, adapted.generation + 1, "back to nature: the next one counts");
    }

    /// The open plain without temperament, run until everyone survived once.
    fn adapted() -> (Experiment, GenerationRecord) {
        let calm = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            traits: domain_genetics::TraitImpact::NONE,
            ..ExperimentConfig::default()
        };
        let mut experiment = Experiment::new(calm);
        let full =
            (0..400).map(|_| experiment.advance()).find(GenerationRecord::is_total_adaptation);
        (experiment, full.expect("the open plain is adapted to within 400 generations"))
    }

    #[test]
    fn preserving_goes_back_to_the_last_generation_everyone_survived() {
        let (mut experiment, full) = adapted();
        assert!(experiment.has_full_house(), "there is one to go back to");
        // Nature goes on: mutation soon costs somebody the way home.
        let lost = (0..300).map(|_| experiment.advance()).find(|record| !record.is_flawless());
        let lost = lost.expect("mutation breaks a full house within 300 generations");
        assert!(lost.survivors < lost.population, "the generation seen last lost somebody");
        experiment.preserve(true);
        for round in 0..5 {
            let again = experiment.advance();
            assert_eq!(
                outcome(again),
                outcome(full),
                "round {round}: the full house, not the last"
            );
        }
        experiment.preserve(false);
        let free = experiment.advance();
        assert_eq!(free.generation, lost.generation + 1, "back to nature: the count goes on");
    }

    #[test]
    fn a_full_house_of_another_habitat_or_other_settings_is_not_gone_back_to() {
        let (mut moved, _) = adapted();
        moved.move_to(HabitatId::TheWall.into());
        let first = moved.advance();
        assert!(!moved.has_full_house(), "what the plain taught says nothing about the wall");
        moved.preserve(true);
        assert_eq!(outcome(moved.advance()), outcome(first), "kept is the generation seen last");
        let (mut retuned, _) = adapted();
        let mut longer = retuned.config().clone();
        longer.lifespan_seconds = 30;
        retuned.retune(&longer);
        let _born_under_them = retuned.begin();
        assert!(!retuned.has_full_house(), "other settings: forgotten at the next birth");
        let (mut settled, _) = adapted();
        let founders = Experiment::new(ExperimentConfig::default()).genomes().to_vec();
        settled.resettle("Others", founders);
        let strangers = settled.advance();
        assert!(!strangers.is_total_adaptation(), "random founders do not all get home");
        assert!(!settled.has_full_house(), "other Evolies: the full house is forgotten");
    }
}
