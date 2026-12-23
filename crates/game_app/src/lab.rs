//! The lab: the running experiment plus the generation currently on screen.
//!
//! Engine-free on purpose (only the `Resource` derive touches Bevy), so playback
//! logic is unit-tested without an `App`.

use bevy::prelude::Resource;
use domain_census::Census;
use domain_chronicle::GenerationRecord;
use domain_experiment::{Experiment, ExperimentConfig};
use domain_math::Vec2;
use domain_simulation::{Evoly, Generation};

/// Playback speed: simulation ticks per fixed step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Speed {
    #[default]
    X1,
    X3,
    X5,
    X10,
    X20,
}

impl Speed {
    pub(crate) const fn ticks(self) -> u32 {
        match self {
            Self::X1 => 1,
            Self::X3 => 3,
            Self::X5 => 5,
            Self::X10 => 10,
            Self::X20 => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Resource)]
pub(crate) struct Playback {
    pub(crate) speed: Speed,
    pub(crate) paused: bool,
    /// Fast-forward: whole generations per frame, nothing drawn but the counters.
    pub(crate) fast: bool,
    /// How many generations fast-forward still has to run; `None` runs until every
    /// Evoly survives.
    pub(crate) left: Option<u32>,
    /// The number of generations being typed, while the player is asked for one.
    pub(crate) entry: Option<u32>,
}

#[derive(Debug, Resource)]
pub(crate) struct Lab {
    /// Distinguishes one lab from the next, so the view knows when to redraw everything.
    id: u32,
    experiment: Experiment,
    generation: Generation,
    /// Census of the generation on screen. Genomes do not change within a lifespan.
    population: Option<Census>,
    selected: Option<usize>,
    /// How many generations back the inspector looks: 0 is the selected Evoly itself.
    ancestor: usize,
}

fn census_of(generation: &Generation) -> Option<Census> {
    Census::of(generation.evolies().iter().map(Evoly::genome))
}

impl Lab {
    /// A fresh experiment, its founders born.
    pub(crate) fn new(id: u32, config: ExperimentConfig) -> Self {
        Self::restore(id, Experiment::new(config), None)
    }

    /// A loaded experiment: continues the saved generation, or births the next one.
    pub(crate) fn restore(
        id: u32,
        mut experiment: Experiment,
        in_progress: Option<Generation>,
    ) -> Self {
        let generation = in_progress.unwrap_or_else(|| experiment.begin());
        let population = census_of(&generation);
        Self { id, experiment, generation, population, selected: None, ancestor: 0 }
    }

    pub(crate) const fn id(&self) -> u32 {
        self.id
    }

    pub(crate) const fn experiment(&self) -> &Experiment {
        &self.experiment
    }

    pub(crate) const fn generation(&self) -> &Generation {
        &self.generation
    }

    pub(crate) const fn population_census(&self) -> Option<&Census> {
        self.population.as_ref()
    }

    /// 1-based number of the generation on screen within its lineage (restarts after an extinction).
    pub(crate) fn generation_number(&self) -> u32 {
        self.experiment.lineage_generation()
    }

    fn enter(&mut self, generation: Generation) {
        self.population = census_of(&generation);
        self.selected = None;
        self.ancestor = 0;
        self.generation = generation;
    }

    /// Culls the generation on screen and births the next one.
    fn roll_over(&mut self) -> GenerationRecord {
        // Clone rather than juggle an Option: once per generation, and it keeps the
        // random stream in the exact order the headless path uses (conclude, then begin).
        let record = self.experiment.conclude(self.generation.clone());
        let next = self.experiment.begin();
        self.enter(next);
        record
    }

    /// Advances by one simulation tick; at the end of a lifespan, culls and births the next generation.
    pub(crate) fn tick(&mut self) {
        if self.generation.is_finished() {
            self.roll_over();
        } else {
            self.generation.step(self.experiment.habitat());
        }
    }

    /// Advances by as many ticks as the playback speed asks for.
    pub(crate) fn advance(&mut self, playback: Playback) {
        if playback.paused || playback.fast {
            return;
        }
        for _ in 0..playback.speed.ticks() {
            self.tick();
        }
    }

    /// Simulates up to `generations` whole generations. Stops early at the first
    /// generation in which the full population survived, and returns its record.
    pub(crate) fn fast_forward(&mut self, generations: u32) -> Option<GenerationRecord> {
        for _ in 0..generations {
            self.generation.run_to_end(self.experiment.habitat());
            let record = self.roll_over();
            if record.is_total_adaptation() {
                return Some(record);
            }
        }
        None
    }

    /// Simulates exactly `generations` whole generations, whoever survives, and returns
    /// the record of the last one.
    pub(crate) fn skip(&mut self, generations: u32) -> Option<GenerationRecord> {
        (0..generations).fold(None, |_, _| {
            self.generation.run_to_end(self.experiment.habitat());
            Some(self.roll_over())
        })
    }

    /// Selects the Evoly nearest to `point` within `reach`, or nothing if there is none.
    pub(crate) fn select_at(&mut self, point: Vec2, reach: f32) {
        let distance_squared = |evoly: &Evoly| {
            let (dx, dy) = (evoly.position().x - point.x, evoly.position().y - point.y);
            dx.mul_add(dx, dy * dy)
        };
        self.ancestor = 0;
        self.selected = self
            .generation
            .evolies()
            .iter()
            .enumerate()
            .map(|(index, evoly)| (index, distance_squared(evoly)))
            .filter(|(_, distance)| *distance <= reach * reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index);
    }

    /// Looks at the population again instead of one Evoly.
    pub(crate) const fn deselect(&mut self) {
        self.selected = None;
        self.ancestor = 0;
    }

    /// How many generations back the inspector looks: 0 is the selected Evoly itself.
    pub(crate) const fn ancestor(&self) -> usize {
        self.ancestor
    }

    /// Looks one ancestor further back (`older`) or one step towards the selected
    /// Evoly again. Needs a selection and a family tree; stops at both ends.
    pub(crate) fn step_ancestor(&mut self, older: bool) {
        let depth = self
            .selected
            .zip(self.experiment.pedigree())
            .map_or(0, |(index, pedigree)| pedigree.line(index).count());
        self.ancestor = if older {
            self.ancestor.saturating_add(1).min(depth)
        } else {
            self.ancestor.saturating_sub(1)
        };
    }

    /// The selected Evoly and its index in the generation on screen.
    pub(crate) fn selected(&self) -> Option<(usize, &Evoly)> {
        let index = self.selected?;
        self.generation.evolies().get(index).map(|evoly| (index, evoly))
    }
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;

    fn config() -> ExperimentConfig {
        ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 10,
            lifespan_seconds: 1,
            ..ExperimentConfig::default()
        }
    }

    fn lab() -> Lab {
        Lab::new(1, config())
    }

    #[test]
    fn starts_in_generation_one_at_tick_zero() {
        let lab = lab();
        assert_eq!(lab.generation_number(), 1, "first generation");
        assert_eq!(lab.generation().tick(), 0, "nothing simulated yet");
        assert_eq!(lab.generation().evolies().len(), 10, "founders are born");
        assert_eq!(lab.population_census().map(|census| census.count), Some(10), "and counted");
    }

    #[test]
    fn speed_sets_ticks_per_step() {
        let mut lab = lab();
        lab.advance(Playback { speed: Speed::X5, ..Playback::default() });
        assert_eq!(lab.generation().tick(), 5, "5x speed");
        let ticks: Vec<u32> =
            [Speed::X1, Speed::X3, Speed::X5, Speed::X10, Speed::X20].map(Speed::ticks).to_vec();
        assert_eq!(ticks, vec![1, 3, 5, 10, 20], "the offered speeds");
    }

    #[test]
    fn paused_or_fast_playback_does_not_tick() {
        let mut lab = lab();
        lab.advance(Playback { speed: Speed::X20, paused: true, ..Playback::default() });
        assert_eq!(lab.generation().tick(), 0, "paused");
        lab.advance(Playback { speed: Speed::X20, fast: true, ..Playback::default() });
        assert_eq!(lab.generation().tick(), 0, "fast-forward is driven per frame, not per tick");
    }

    #[test]
    fn rolls_over_into_the_next_generation() {
        let mut lab = lab();
        // 1 s lifespan = 30 ticks; the 31st tick concludes generation 1.
        for _ in 0..31 {
            lab.tick();
        }
        assert_eq!(lab.experiment().chronicle().generations(), 1, "generation 1 is recorded");
        assert_eq!(lab.generation().tick(), 0, "fresh lifespan");
    }

    #[test]
    fn windowed_playback_matches_the_headless_chronicle() {
        let mut lab = lab();
        let mut headless = Experiment::new(config());
        for _ in 0..(31 * 3) {
            lab.tick();
        }
        for _ in 0..3 {
            headless.advance();
        }
        assert_eq!(
            lab.experiment().chronicle(),
            headless.chronicle(),
            "both paths evolve identically"
        );
    }

    #[test]
    fn fast_forward_matches_ticking_and_headless() {
        let mut fast = lab();
        let mut ticked = lab();
        let mut headless = Experiment::new(config());
        // Start mid-lifespan: fast-forward has to finish the generation on screen first.
        for _ in 0..7 {
            fast.tick();
        }
        fast.fast_forward(4);
        for _ in 0..(31 * 4) {
            ticked.tick();
        }
        for _ in 0..4 {
            headless.advance();
        }
        assert_eq!(
            fast.experiment().chronicle(),
            ticked.experiment().chronicle(),
            "same as watching"
        );
        assert_eq!(fast.experiment().chronicle(), headless.chronicle(), "same as the command line");
        assert_eq!(fast.generation().tick(), 0, "a fresh generation is on screen afterwards");
    }

    #[test]
    fn fast_forward_stops_when_the_whole_population_survives() {
        // Founders already at capacity on the open plain: total adaptation comes quickly.
        let reproduction = Reproduction { carrying_capacity: 20, ..Reproduction::default() };
        let config =
            ExperimentConfig { founders: 20, lifespan_seconds: 20, reproduction, ..config() };
        let mut lab = Lab::new(1, config);
        let record =
            lab.fast_forward(500).expect("the open plain is adapted to within 500 generations");
        assert_eq!(record.survivors, record.population, "everybody survived");
        assert_eq!(record.population, 20, "and the population was at capacity");
        assert_eq!(lab.experiment().chronicle().latest(), Some(&record), "it stopped right there");
    }

    #[test]
    fn restoring_continues_exactly_where_it_was_saved() {
        let mut original = lab();
        for _ in 0..40 {
            original.tick();
        }
        let mut restored =
            Lab::restore(2, original.experiment().clone(), Some(original.generation().clone()));
        assert_eq!(restored.generation().tick(), original.generation().tick(), "same tick");
        for _ in 0..60 {
            original.tick();
            restored.tick();
        }
        assert_eq!(
            restored.experiment(),
            original.experiment(),
            "identical evolution after the reload"
        );
        assert_eq!(restored.id(), 2, "but it is a new lab for the view");
    }

    #[test]
    fn restoring_without_a_generation_births_the_next_one() {
        let mut experiment = Experiment::new(config());
        experiment.advance();
        let lab = Lab::restore(1, experiment, None);
        assert_eq!(lab.generation().tick(), 0, "a fresh generation");
        assert_eq!(lab.experiment().chronicle().generations(), 1, "after the saved one");
    }

    #[test]
    fn selecting_picks_the_nearest_evoly_within_reach() {
        let mut lab = lab();
        let target = lab.generation().evolies()[3].position();
        lab.select_at(Vec2::new(target.x + 1.0, target.y), 5.0);
        let (index, evoly) = lab.selected().expect("an Evoly right next to the click");
        assert_eq!(
            evoly.position(),
            lab.generation().evolies()[index].position(),
            "index and Evoly agree"
        );
        let offset = (evoly.position().x - target.x).abs() + (evoly.position().y - target.y).abs();
        assert!(offset <= 2.0, "the nearest one, not just any: {offset}");
        lab.select_at(Vec2::new(1500.0, 20.0), 5.0);
        assert!(lab.selected().is_none(), "a click on empty ground clears the selection");
    }

    #[test]
    fn the_selection_does_not_outlive_its_generation() {
        let mut lab = lab();
        let target = lab.generation().evolies()[0].position();
        lab.select_at(target, 5.0);
        assert!(lab.selected().is_some(), "selected");
        for _ in 0..31 {
            lab.tick();
        }
        assert!(lab.selected().is_none(), "the next generation's Evoly 0 is somebody else");
    }

    #[test]
    fn skipping_runs_the_exact_number_of_generations_even_when_all_survive() {
        let reproduction = Reproduction { carrying_capacity: 20, ..Reproduction::default() };
        let config =
            ExperimentConfig { founders: 20, lifespan_seconds: 20, reproduction, ..config() };
        let mut lab = Lab::new(1, config);
        let reached = lab.fast_forward(500).expect("the open plain is adapted to").generation;
        let last = lab.skip(25).expect("a record of the last generation");
        assert_eq!(last.generation, reached + 25, "all 25 ran, although everyone survives");
        assert_eq!(lab.generation().tick(), 0, "left at a generation boundary");
        assert!(lab.skip(0).is_none(), "nothing to run, nothing to report");
    }
}
