//! Founders that are not random: the Evolies of a saved experiment. Once chosen they
//! stay the founders of the experiment - after every extinction they found the
//! habitat again, so what a lineage has learnt elsewhere is not lost with one bad
//! generation.

use domain_ancestry::{Ancestry, Pedigree};
use domain_chronicle::Chronicle;
use domain_genetics::Genome;
use domain_math::count;
use domain_prng::Prng;
use serde::{Deserialize, Serialize};

use crate::{AncestryRecord, Experiment, ExperimentConfig};

/// The Evolies an experiment was founded by, and where they came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Founders {
    /// The name of the saved experiment they came from; empty where it has none.
    pub from: String,
    pub evolies: Vec<Genome>,
}

impl Founders {
    /// `evolies` as founders of an experiment under `config`: as many as its habitat
    /// carries, the others left out, from the end. Nobody is no founders.
    pub(crate) fn of(config: &ExperimentConfig, from: &str, evolies: Vec<Genome>) -> Option<Self> {
        let capacity = usize::try_from(config.reproduction.carrying_capacity).unwrap_or(usize::MAX);
        let evolies: Vec<Genome> = evolies.into_iter().take(capacity.max(1)).collect();
        (!evolies.is_empty()).then(|| Self { from: from.to_owned(), evolies })
    }

    /// The founders as they found a habitat under `config`: no more than it carries
    /// now, whatever it carried when they were chosen.
    pub(crate) fn settlers(&self, config: &ExperimentConfig) -> Vec<Genome> {
        let capacity = usize::try_from(config.reproduction.carrying_capacity).unwrap_or(usize::MAX);
        self.evolies.iter().take(capacity.max(1)).cloned().collect()
    }
}

pub(crate) fn found(config: &ExperimentConfig, prng: &mut Prng) -> Vec<Genome> {
    (0..config.founders).map(|_| Genome::random(config.loci, prng)).collect()
}

/// The notes of a founding population: every member starts its own line.
pub(crate) fn lines(config: &ExperimentConfig, founders: &[Genome]) -> Vec<Ancestry> {
    match config.ancestry {
        AncestryRecord::Off => Vec::new(),
        AncestryRecord::Note | AncestryRecord::Tree => {
            (1..=count(founders.len())).map(Ancestry::founder).collect()
        }
    }
}

/// The family tree of a founding population, when the experiment keeps one.
pub(crate) fn tree(config: &ExperimentConfig, founders: &[Genome]) -> Option<Pedigree> {
    (config.ancestry == AncestryRecord::Tree).then(|| Pedigree::founded(founders.len()))
}

impl Experiment {
    /// An experiment at its very start: nothing has been born yet.
    pub(crate) fn begun(
        config: ExperimentConfig,
        prng: Prng,
        population: Vec<Genome>,
        founding: Option<Founders>,
    ) -> Self {
        let habitat = config.habitat.build();
        let ancestry = lines(&config, &population);
        let pedigree = tree(&config, &population);
        Self {
            config,
            habitat,
            prng,
            population,
            chronicle: Chronicle::new(),
            survivors: None,
            ancestry,
            pedigree,
            parents: Vec::new(),
            born: None,
            culled: None,
            full: None,
            kept: None,
            replaying: false,
            moving: None,
            settled: 0,
            retuning: None,
            settling: None,
            founding,
            history: Vec::new(),
        }
    }

    /// An experiment whose first generation is `founders` - the population of another
    /// experiment, say - instead of random genomes. More than the habitat carries are
    /// left out, from the end. Without founders this is [`Self::new`]. After an
    /// extinction the same founders found the habitat again.
    #[must_use]
    pub fn founded_by(config: ExperimentConfig, founders: Vec<Genome>) -> Self {
        let Some(founding) = Founders::of(&config, "", founders) else {
            return Self::new(config);
        };
        let prng = Prng::from_seed(config.seed);
        Self::begun(config, prng, founding.evolies.clone(), Some(founding))
    }

    /// The Evolies this experiment was founded by, if they were not random ones. They
    /// found the habitat again after every extinction.
    #[must_use]
    pub const fn founders(&self) -> Option<&Founders> {
        self.founding.as_ref()
    }

    /// Says who founds the habitat again after an extinction, without changing who
    /// lives in it now: what a save restores. `None` - or nobody - is random founders.
    pub fn found_again_by(&mut self, founders: Option<Founders>) {
        self.founding =
            founders.and_then(|chosen| Founders::of(&self.config, &chosen.from, chosen.evolies));
    }
}
