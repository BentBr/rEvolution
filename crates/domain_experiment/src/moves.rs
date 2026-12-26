//! What the player does to a running experiment: move its population to another
//! habitat, or settle the habitat anew after an extinction.

use domain_chronicle::GenerationRecord;
use domain_genetics::Genome;

use crate::{Change, Deed, Experiment, ExperimentConfig, HabitatChoice, lines, tree};

impl Experiment {
    /// Moves the population: from the next birth on it lives in `habitat`. The
    /// generation that is running finishes where it is, and what the Evolies are
    /// comes with them - the chronicle goes on.
    pub fn move_to(&mut self, habitat: HabitatChoice) {
        self.moving = (habitat != self.config.habitat).then_some(habitat);
    }

    /// The habitat the next generation is born into, if the population is moving.
    #[must_use]
    pub const fn moving(&self) -> Option<&HabitatChoice> {
        self.moving.as_ref()
    }

    /// Whether a generation reached total adaptation in the habitat the population
    /// lives in now - not in one it came from.
    #[must_use]
    pub fn adapted_here(&self) -> bool {
        self.chronicle
            .records()
            .iter()
            .rev()
            .take_while(|record| record.generation > self.settled)
            .any(GenerationRecord::is_total_adaptation)
    }

    /// Changes the settings: from the next birth on the experiment runs under
    /// `wanted`. What an experiment is cannot change - its seed, its habitat (that is
    /// [`Self::move_to`]), how many found it with how many motor genes, and what it
    /// remembers about descent stay as they are.
    pub fn retune(&mut self, wanted: &ExperimentConfig) {
        let wanted = self.tuned(wanted);
        self.retuning = (wanted != self.config).then(|| Box::new(wanted));
    }

    /// The settings the next generation is born under, if they are to change.
    #[must_use]
    pub fn retuning(&self) -> Option<&ExperimentConfig> {
        self.retuning.as_deref()
    }

    /// `wanted` with everything that cannot change taken from the experiment.
    fn tuned(&self, wanted: &ExperimentConfig) -> ExperimentConfig {
        ExperimentConfig {
            seed: self.config.seed,
            habitat: self.config.habitat.clone(),
            founders: self.config.founders,
            loci: self.config.loci,
            ancestry: self.config.ancestry,
            ..wanted.clone()
        }
    }

    /// At the next birth the Evolies of the saved experiment `from` found the habitat
    /// anew, instead of the population that waits to be born - after an extinction
    /// instead of the random founders, or whenever the player wants other Evolies.
    /// They are founders: no ancestors, no siblings. As many as the carrying capacity
    /// holds, the others are left out, from the end; without founders nothing changes.
    /// No random number is drawn. A preserved generation stays: they wait until it is
    /// given back to nature.
    pub fn resettle(&mut self, from: &str, founders: Vec<Genome>) {
        if !founders.is_empty() {
            self.settling = Some((from.to_owned(), founders));
        }
    }

    /// What the player did to this experiment, in order.
    #[must_use]
    pub fn history(&self) -> &[Change] {
        &self.history
    }

    /// Notes a deed for the generation born next.
    pub(crate) fn note(&mut self, deed: Deed) {
        self.history.push(Change { generation: self.upcoming_generation(), deed });
    }

    /// Does, right before a birth, what the player asked for since the last one.
    pub(crate) fn arrange(&mut self) {
        // Another habitat, other settings, other Evolies: what everyone survived before
        // says nothing about what comes now.
        let settles = self.kept.is_none() && self.settling.is_some();
        if self.moving.is_some() || self.retuning.is_some() || settles {
            self.full = None;
        }
        if let Some(next) = self.moving.take() {
            self.note(Deed::Moved { from: (&self.config.habitat).into(), to: (&next).into() });
            self.habitat = next.build();
            self.config.habitat = next;
            self.settled = self.chronicle.generations();
        }
        if let Some(wanted) = self.retuning.take() {
            let after = self.tuned(&wanted);
            let before = std::mem::replace(&mut self.config, after.clone());
            self.note(Deed::Retuned { before: Box::new(before), after: Box::new(after) });
        }
        if self.kept.is_none()
            && let Some((from, founders)) = self.settling.take()
        {
            let capacity =
                usize::try_from(self.config.reproduction.carrying_capacity).unwrap_or(usize::MAX);
            self.population = founders.into_iter().take(capacity.max(1)).collect();
            self.ancestry = lines(&self.config, &self.population);
            self.pedigree = tree(&self.config, &self.population);
            self.parents = Vec::new();
            self.note(Deed::Refounded { from });
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;
    use crate::{AncestryRecord, ExperimentConfig, Place};

    fn small(habitat: HabitatId) -> ExperimentConfig {
        ExperimentConfig {
            habitat: habitat.into(),
            founders: 30,
            lifespan_seconds: 12,
            reproduction: Reproduction { carrying_capacity: 60, ..Reproduction::default() },
            ..ExperimentConfig::default()
        }
    }

    #[test]
    fn a_population_moves_to_another_habitat_at_the_next_birth() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let mut running = experiment.begin();
        experiment.move_to(HabitatId::TheWall.into());
        assert_eq!(experiment.moving(), Some(&HabitatId::TheWall.into()), "on its way");
        assert_eq!(experiment.habitat(), &HabitatId::OpenPlain.build(), "the running one stays");
        running.run_to_end(experiment.habitat());
        experiment.conclude(running);
        assert_eq!(experiment.config().habitat, HabitatId::OpenPlain.into(), "until a birth");
        let waiting = experiment.genomes().to_vec();
        let born = experiment.begin();
        assert_eq!(experiment.config().habitat, HabitatId::TheWall.into(), "moved");
        assert_eq!(experiment.habitat(), &HabitatId::TheWall.build(), "the wall is there");
        assert_eq!(experiment.moving(), None, "arrived");
        let genomes: Vec<Genome> =
            born.evolies().iter().map(|evoly| evoly.genome().clone()).collect();
        assert_eq!(genomes, waiting, "who they are comes with them");
        assert_eq!(experiment.chronicle().generations(), 1, "the chronicle goes on");
    }

    #[test]
    fn moving_to_where_it_lives_is_no_move() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        experiment.move_to(HabitatId::TheWall.into());
        experiment.move_to(HabitatId::OpenPlain.into());
        assert_eq!(experiment.moving(), None, "taken back");
        let plain = {
            let mut other = Experiment::new(small(HabitatId::OpenPlain));
            (0..4).map(|_| other.advance()).collect::<Vec<_>>()
        };
        let stayed: Vec<GenerationRecord> = (0..4).map(|_| experiment.advance()).collect();
        assert_eq!(stayed, plain, "the same history as without the thought of moving");
    }

    #[test]
    fn total_adaptation_counts_for_the_habitat_it_was_reached_in() {
        let mut experiment = Experiment::new(ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            traits: domain_genetics::TraitImpact::NONE,
            ..ExperimentConfig::default()
        });
        assert!(!experiment.adapted_here(), "nothing has happened yet");
        let adapted = (0..200).any(|_| experiment.advance().is_total_adaptation());
        assert!(adapted, "the open plain is learnt within 200 generations");
        assert!(experiment.adapted_here(), "adapted to the open plain");
        experiment.move_to(HabitatId::TheMaze.into());
        assert!(experiment.adapted_here(), "still there: the move waits for a birth");
        let first = experiment.advance();
        assert!(!first.is_total_adaptation(), "the maze is another matter: {first:?}");
        assert!(!experiment.adapted_here(), "what was reached on the plain does not count here");
    }

    #[test]
    fn after_an_extinction_the_habitat_is_settled_by_the_founders_given() {
        let learnt = {
            let mut other = Experiment::new(small(HabitatId::OpenPlain));
            for _ in 0..5 {
                other.advance();
            }
            other.genomes().to_vec()
        };
        let config = ExperimentConfig {
            lifespan_seconds: 0,
            ancestry: AncestryRecord::Tree,
            ..small(HabitatId::OpenPlain)
        };
        let mut experiment = Experiment::new(config);
        assert!(experiment.advance().is_extinction(), "nobody survives a zero-length lifespan");
        experiment.resettle("Learnt", learnt.clone());
        let born = experiment.begin();
        let evolies = born.evolies();
        let genomes: Vec<Genome> = evolies.iter().map(|evoly| evoly.genome().clone()).collect();
        assert_eq!(genomes, learnt, "the saved Evolies are born, not the random ones");
        assert_eq!(experiment.lineage_generation(), 1, "a new lineage begins");
        assert!(
            evolies.iter().all(|evoly| !evoly.is_sibling_of(&evolies[0])),
            "founders have no siblings"
        );
        let tree = experiment.pedigree().expect("the experiment keeps a tree");
        assert_eq!(tree.line(0).count(), 0, "and no ancestors");
        let noted = Change { generation: 2, deed: Deed::Refounded { from: "Learnt".to_owned() } };
        assert_eq!(experiment.history(), [noted], "and the history says who they are");
    }

    #[test]
    fn more_founders_than_the_habitat_holds_are_left_out_and_none_change_nothing() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let waiting = experiment.genomes().to_vec();
        experiment.resettle("Nobody", Vec::new());
        let many: Vec<Genome> = waiting.iter().cycle().take(200).cloned().collect();
        let mut crowded = experiment.clone();
        assert_eq!(experiment.begin().evolies().len(), 30, "no founders: nothing changes");
        assert!(experiment.history().is_empty(), "and nothing is noted");
        crowded.resettle("Many", many);
        assert_eq!(crowded.begin().evolies().len(), 60, "the carrying capacity");
    }

    #[test]
    fn settling_anew_draws_no_random_number() {
        let run = |experiment: &mut Experiment| {
            (0..3).map(|_| experiment.advance()).collect::<Vec<GenerationRecord>>()
        };
        let mut untouched = Experiment::new(small(HabitatId::OpenPlain));
        let mut settled = Experiment::new(small(HabitatId::OpenPlain));
        // The very population that waits anyway: only a drawn number could tell them apart.
        settled.resettle("Itself", settled.genomes().to_vec());
        assert_eq!(run(&mut settled), run(&mut untouched), "the same history");
    }

    #[test]
    fn settings_change_at_the_next_birth_and_what_an_experiment_is_stays() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let before = experiment.config().clone();
        let running = experiment.begin();
        let wanted = ExperimentConfig {
            seed: 99,
            habitat: HabitatId::TheMaze.into(),
            founders: 7,
            lifespan_seconds: 3,
            reproduction: Reproduction { carrying_capacity: 40, ..before.reproduction },
            ..before
        };
        experiment.retune(&wanted);
        assert_eq!(experiment.config(), &before, "nothing changes under a running generation");
        experiment.conclude(running);
        let after = ExperimentConfig {
            lifespan_seconds: 3,
            reproduction: Reproduction { carrying_capacity: 40, ..before.reproduction },
            ..before.clone()
        };
        assert_eq!(experiment.retuning(), Some(&after), "seed, habitat and founders stay");
        let born = experiment.begin();
        assert_eq!(experiment.config(), &after, "from this birth on");
        assert_eq!(born.lifecycle(), after.lifecycle(), "the generation lives by the new settings");
        let noted = Deed::Retuned { before: Box::new(before.clone()), after: Box::new(after) };
        assert_eq!(experiment.history(), [Change { generation: 2, deed: noted }], "noted");

        let mut same = Experiment::new(before.clone());
        same.retune(&ExperimentConfig { seed: 5, ..before });
        assert_eq!(same.retuning(), None, "nothing that can change was changed");
    }

    #[test]
    fn the_history_keeps_every_deed_with_its_generation() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        experiment.advance();
        experiment.move_to(HabitatId::TheWall.into());
        experiment.advance();
        experiment.preserve(true);
        experiment.preserve(true);
        experiment.advance();
        experiment.preserve(false);
        let deeds: Vec<(u32, Deed)> = experiment
            .history()
            .iter()
            .map(|change| (change.generation, change.deed.clone()))
            .collect();
        let moved = Deed::Moved {
            from: Place::Preset(HabitatId::OpenPlain),
            to: Place::Preset(HabitatId::TheWall),
        };
        assert_eq!(
            deeds,
            [(2, moved), (3, Deed::Preserved(true)), (3, Deed::Preserved(false))],
            "the move, the switch on - once - and off; a preserved generation is not counted"
        );
    }
}
