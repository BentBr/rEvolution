//! The lab: the running experiment plus the generation currently on screen.
//!
//! Engine-free on purpose (only the `Resource` derive touches Bevy), so playback
//! logic is unit-tested without an `App`.

use bevy::prelude::Resource;
use domain_experiment::{Experiment, ExperimentConfig};
use domain_simulation::Generation;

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
}

#[derive(Debug, Resource)]
pub(crate) struct Lab {
    experiment: Experiment,
    generation: Generation,
}

impl Lab {
    pub(crate) fn new(config: ExperimentConfig) -> Self {
        let mut experiment = Experiment::new(config);
        let generation = experiment.begin();
        Self { experiment, generation }
    }

    pub(crate) const fn experiment(&self) -> &Experiment {
        &self.experiment
    }

    pub(crate) const fn generation(&self) -> &Generation {
        &self.generation
    }

    /// 1-based number of the generation on screen.
    pub(crate) fn generation_number(&self) -> u32 {
        self.experiment.upcoming_generation()
    }

    /// Advances by one simulation tick; at the end of a lifespan, culls and births the next generation.
    pub(crate) fn tick(&mut self) {
        if self.generation.is_finished() {
            // Clone rather than juggle an Option: once per generation, and it keeps the
            // random stream in the exact order the headless path uses (conclude, then begin).
            self.experiment.conclude(self.generation.clone());
            self.generation = self.experiment.begin();
        } else {
            self.generation.step(self.experiment.habitat());
        }
    }

    /// Advances by as many ticks as the playback speed asks for.
    pub(crate) fn advance(&mut self, playback: Playback) {
        if playback.paused {
            return;
        }
        for _ in 0..playback.speed.ticks() {
            self.tick();
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatId;

    use super::*;

    fn lab() -> Lab {
        Lab::new(ExperimentConfig {
            habitat: HabitatId::OpenPlain,
            founders: 10,
            lifespan_seconds: 1,
            ..ExperimentConfig::default()
        })
    }

    #[test]
    fn starts_in_generation_one_at_tick_zero() {
        let lab = lab();
        assert_eq!(lab.generation_number(), 1, "first generation");
        assert_eq!(lab.generation().tick(), 0, "nothing simulated yet");
        assert_eq!(lab.generation().evolies().len(), 10, "founders are born");
    }

    #[test]
    fn speed_sets_ticks_per_step() {
        let mut lab = lab();
        lab.advance(Playback { speed: Speed::X5, paused: false });
        assert_eq!(lab.generation().tick(), 5, "5x speed");
        let ticks: Vec<u32> =
            [Speed::X1, Speed::X3, Speed::X5, Speed::X10, Speed::X20].map(Speed::ticks).to_vec();
        assert_eq!(ticks, vec![1, 3, 5, 10, 20], "the offered speeds");
    }

    #[test]
    fn paused_playback_does_not_advance() {
        let mut lab = lab();
        lab.advance(Playback { speed: Speed::X20, paused: true });
        assert_eq!(lab.generation().tick(), 0, "paused");
    }

    #[test]
    fn rolls_over_into_the_next_generation() {
        let mut lab = lab();
        // 1 s lifespan = 30 ticks; the 31st tick concludes generation 1.
        for _ in 0..31 {
            lab.tick();
        }
        assert_eq!(lab.generation_number(), 2, "second generation on screen");
        assert_eq!(lab.generation().tick(), 0, "fresh lifespan");
        assert_eq!(lab.experiment().chronicle().generations(), 1, "generation 1 is recorded");
    }

    #[test]
    fn windowed_playback_matches_the_headless_chronicle() {
        let mut lab = lab();
        let mut headless = Experiment::new(*lab.experiment().config());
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
}
