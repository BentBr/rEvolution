//! An experiment: one population evolving through consecutive generations in
//! one habitat, from one seed.
//!
//! The loop is `begin` (birth) -> step the [`Generation`] to its end -> `conclude`
//! (cull, record, reproduce). The windowed game steps a generation tick by tick
//! between `begin` and `conclude`; the headless runner uses [`Experiment::advance`],
//! which does all three at once. Both produce the identical chronicle.

mod config;
mod history;
mod moves;
mod preserve;
mod seed;
mod sound;

pub use config::{AncestryRecord, ExperimentConfig, HabitatChoice, Motion};
use domain_ancestry::{Ancestry, Pedigree};
use domain_census::Census;
use domain_chronicle::{Chronicle, GenerationRecord};
use domain_genetics::Genome;
use domain_habitat::Habitat;
use domain_math::count;
use domain_prng::Prng;
use domain_selection::{offspring, parent_ranks};
use domain_simulation::Generation;
pub use history::{Change, Deed, Place};
use preserve::Start;
pub use seed::{SEED_LENGTH, SEED_SPAN, seed_from_text, seed_text};
use serde::{Deserialize, Serialize};
pub use sound::{Unsound, limits};

/// Simulation ticks per simulated second.
pub const TICKS_PER_SECOND: u32 = 30;
/// Distance per tick at full thrust. Must stay below the thinnest barrier (40).
pub const STRIDE: f32 = 6.0;

/// A running experiment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    config: ExperimentConfig,
    habitat: Habitat,
    prng: Prng,
    population: Vec<Genome>,
    chronicle: Chronicle,
    /// Census of the survivors of the latest generation; `None` before the first cull and after an extinction.
    #[serde(default)]
    survivors: Option<Census>,
    /// Where each member of `population` comes from, in the same order. Empty in an
    /// experiment saved before ancestry was recorded.
    #[serde(default)]
    ancestry: Vec<Ancestry>,
    /// The family tree of `population`, when the experiment keeps one.
    #[serde(default)]
    pedigree: Option<Pedigree>,
    /// The parent of every member of `population`, as its rank among the survivors
    /// before; empty for founders. Siblings do not attack each other.
    #[serde(default)]
    parents: Vec<usize>,
    /// What the generation begun last was born from.
    #[serde(default)]
    born: Option<Start>,
    /// What the generation culled last was born from.
    #[serde(default)]
    culled: Option<Start>,
    /// What the last generation everyone survived was born from - in this habitat,
    /// under these settings. It is the one preserving goes back to.
    full: Option<Start>,
    /// The generation that is preserved: born again and again while this is set.
    #[serde(default)]
    kept: Option<Start>,
    /// Whether the generation begun last was a preserved one born again.
    #[serde(default)]
    replaying: bool,
    /// The habitat the next generation is born into, if it is another one.
    #[serde(default)]
    moving: Option<HabitatChoice>,
    /// How many generations were recorded before the population came to this habitat.
    #[serde(default)]
    settled: u32,
    /// The settings the next generation is born under, if they are to change.
    retuning: Option<Box<ExperimentConfig>>,
    /// The saved experiment (by its name) whose Evolies found the habitat anew at the
    /// next birth, and those Evolies.
    settling: Option<(String, Vec<Genome>)>,
    /// What the player did to this experiment, in order.
    history: Vec<Change>,
}

fn found(config: &ExperimentConfig, prng: &mut Prng) -> Vec<Genome> {
    (0..config.founders).map(|_| Genome::random(config.loci, prng)).collect()
}

/// The notes of a founding population: every member starts its own line.
fn lines(config: &ExperimentConfig, founders: &[Genome]) -> Vec<Ancestry> {
    match config.ancestry {
        AncestryRecord::Off => Vec::new(),
        AncestryRecord::Note | AncestryRecord::Tree => {
            (1..=count(founders.len())).map(Ancestry::founder).collect()
        }
    }
}

/// The family tree of a founding population, when the experiment keeps one.
fn tree(config: &ExperimentConfig, founders: &[Genome]) -> Option<Pedigree> {
    (config.ancestry == AncestryRecord::Tree).then(|| Pedigree::founded(founders.len()))
}

impl Experiment {
    #[must_use]
    pub fn new(config: ExperimentConfig) -> Self {
        let mut prng = Prng::from_seed(config.seed);
        let population = found(&config, &mut prng);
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
            history: Vec::new(),
        }
    }

    /// An experiment whose first generation is `founders` - the population of another
    /// experiment, say - instead of random genomes. More than the habitat carries are
    /// left out, from the end. Without founders this is [`Self::new`]. After an
    /// extinction the habitat is recolonised by random founders, as always.
    #[must_use]
    pub fn founded_by(config: ExperimentConfig, founders: Vec<Genome>) -> Self {
        if founders.is_empty() {
            return Self::new(config);
        }
        let capacity = usize::try_from(config.reproduction.carrying_capacity).unwrap_or(usize::MAX);
        let population: Vec<Genome> = founders.into_iter().take(capacity.max(1)).collect();
        let prng = Prng::from_seed(config.seed);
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
            history: Vec::new(),
        }
    }

    /// The genomes waiting to be born into the next generation.
    #[must_use]
    pub fn genomes(&self) -> &[Genome] {
        &self.population
    }

    #[must_use]
    pub const fn config(&self) -> &ExperimentConfig {
        &self.config
    }

    #[must_use]
    pub const fn habitat(&self) -> &Habitat {
        &self.habitat
    }

    #[must_use]
    pub const fn chronicle(&self) -> &Chronicle {
        &self.chronicle
    }

    /// What the survivors of the latest generation look like: the range of genomes that made it.
    #[must_use]
    pub const fn survivor_census(&self) -> Option<&Census> {
        self.survivors.as_ref()
    }

    /// 1-based number of the upcoming generation within the current lineage.
    ///
    /// An extinction ends a lineage: the recolonising founders start again at generation 1.
    #[must_use]
    pub const fn lineage_generation(&self) -> u32 {
        self.chronicle.lineage_generations().saturating_add(1)
    }

    /// Where the Evoly born at `index` of the current generation comes from.
    /// `None` when the experiment does not record it, or did not when it was saved.
    #[must_use]
    pub fn ancestry(&self, index: usize) -> Option<Ancestry> {
        self.ancestry.get(index).copied()
    }

    /// The family tree of the current generation, when the experiment keeps one.
    #[must_use]
    pub const fn pedigree(&self) -> Option<&Pedigree> {
        self.pedigree.as_ref()
    }

    /// Size of the population waiting to be born into the next generation.
    #[must_use]
    pub fn population(&self) -> u32 {
        count(self.population.len())
    }

    /// 1-based number of the generation that `begin` would start, counted over all lineages.
    #[must_use]
    pub fn upcoming_generation(&self) -> u32 {
        self.chronicle.generations().saturating_add(1)
    }

    /// Births the waiting population into the nursery - or, while a generation is
    /// preserved, that generation once more.
    #[must_use]
    pub fn begin(&mut self) -> Generation {
        self.arrange();
        self.replaying = self.kept.is_some();
        if let Some(kept) = self.kept.clone() {
            self.prng = kept.prng;
            self.population = kept.population;
            self.ancestry = kept.ancestry;
            self.pedigree = kept.pedigree;
            self.parents = kept.parents;
        }
        self.born = Some(self.start());
        Generation::spawn(
            self.population.clone(),
            &self.habitat,
            self.config.lifecycle(),
            &mut self.prng,
        )
        .related(&self.parents)
    }

    /// Culls a generation, records it and breeds the next population.
    ///
    /// On extinction the habitat is *recolonised* by fresh random founders, so a
    /// long unattended run never just stops; the chronicle keeps the extinction.
    pub fn conclude(&mut self, generation: Generation) -> GenerationRecord {
        let population = count(generation.evolies().len());
        let lived = self.lineage_generation();
        let verdict = generation.conclude();
        let record = GenerationRecord {
            generation: self.upcoming_generation(),
            population,
            capacity: self.config.reproduction.carrying_capacity,
            survivors: count(verdict.survivors.len()),
            perished: verdict.perished,
            eaten: verdict.eaten,
            mired: verdict.mired,
            longest_genome: verdict
                .survivors
                .iter()
                .map(|survivor| count(survivor.genome.motor().len()))
                .max()
                .unwrap_or(0),
        };
        self.survivors = Census::of(verdict.survivors.iter().map(|survivor| &survivor.genome));
        if self.replaying && self.kept.is_some() {
            // A preserved generation born again: shown, not recorded, nothing bred.
            return record;
        }
        self.chronicle.record(record);
        self.culled = self.born.take();
        if record.is_total_adaptation() {
            self.full.clone_from(&self.culled);
        }
        let notes: Vec<Option<Ancestry>> =
            verdict.survivors.iter().map(|survivor| self.ancestry(survivor.index)).collect();
        let (born_as, parents): (Vec<usize>, Vec<Genome>) =
            verdict.survivors.into_iter().map(|survivor| (survivor.index, survivor.genome)).unzip();
        if parents.is_empty() {
            self.population = found(&self.config, &mut self.prng);
            self.ancestry = lines(&self.config, &self.population);
            self.pedigree = tree(&self.config, &self.population);
            self.parents = Vec::new();
        } else {
            let ranks = parent_ranks(count(parents.len()), &self.config.reproduction);
            self.population = offspring(&parents, &self.config.reproduction, &mut self.prng);
            self.ancestry = ranks
                .iter()
                .zip(&self.population)
                .filter_map(|(rank, child)| {
                    Some((*notes.get(*rank)?)?.child(parents.get(*rank)?, child))
                })
                .collect();
            if let Some(pedigree) = &mut self.pedigree {
                let named: Vec<(usize, &Genome)> = born_as.iter().copied().zip(&parents).collect();
                pedigree.succeed(&named, &ranks, lived);
            }
            self.parents = ranks;
        }
        record
    }

    /// Runs one whole generation without stopping: birth, lifespan, cull, reproduction.
    pub fn advance(&mut self) -> GenerationRecord {
        let mut generation = self.begin();
        generation.run_to_end(&self.habitat);
        self.conclude(generation)
    }
}

#[cfg(test)]
mod tests {
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;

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
    fn a_new_experiment_holds_the_founder_population() {
        let experiment = Experiment::new(small(HabitatId::OpenPlain));
        assert_eq!(experiment.population(), 30, "founders");
        assert_eq!(experiment.upcoming_generation(), 1, "generation numbering is 1-based");
        assert_eq!(experiment.chronicle().generations(), 0, "nothing recorded yet");
    }

    #[test]
    fn advance_records_a_consistent_generation() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let record = experiment.advance();
        assert_eq!(record.generation, 1, "first generation");
        assert_eq!(record.population, 30, "everyone was born");
        assert_eq!(
            record.survivors.saturating_add(record.deaths()),
            record.population,
            "survivors + deaths = population"
        );
        assert_eq!(
            experiment.chronicle().latest(),
            Some(&record),
            "the record is in the chronicle"
        );
        assert_eq!(experiment.upcoming_generation(), 2, "the next generation is queued");
    }

    #[test]
    fn stepping_manually_matches_advance() {
        let mut stepped = Experiment::new(small(HabitatId::OpenPlain));
        let mut advanced = stepped.clone();
        let mut generation = stepped.begin();
        while !generation.is_finished() {
            generation.step(stepped.habitat());
        }
        assert_eq!(
            stepped.conclude(generation),
            advanced.advance(),
            "windowed and headless paths agree"
        );
        assert_eq!(stepped, advanced, "and leave the experiment in the same state");
    }

    #[test]
    fn extinction_recolonises_with_fresh_founders() {
        // A lifespan of zero ticks: nobody can reach the refuge.
        let config = ExperimentConfig { lifespan_seconds: 0, ..small(HabitatId::OpenPlain) };
        let mut experiment = Experiment::new(config);
        let record = experiment.advance();
        assert!(record.is_extinction(), "nobody survives a zero-length lifespan");
        assert_eq!(experiment.population(), 30, "fresh founders recolonise the habitat");
        assert_eq!(experiment.chronicle().extinctions(), 1, "the chronicle remembers");
        assert_eq!(experiment.lineage_generation(), 1, "the new lineage starts at generation 1");
        assert_eq!(experiment.upcoming_generation(), 2, "the overall count keeps running");
        assert_eq!(experiment.survivor_census(), None, "nobody survived to be counted");
    }

    #[test]
    fn the_survivor_census_describes_who_made_it() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        assert_eq!(experiment.survivor_census(), None, "no cull yet");
        // Founders are random: advance until a generation gets somebody home.
        let record = (0..30).map(|_| experiment.advance()).find(|record| record.survivors > 0);
        let record =
            record.expect("somebody reaches the refuge on the open plain within 30 generations");
        let census = experiment.survivor_census().unwrap();
        assert_eq!(census.count, record.survivors, "one genome per survivor");
        assert_eq!(census.loci.len(), 4, "the default four loci");
    }

    #[test]
    fn an_experiment_survives_a_serde_round_trip_mid_run() {
        let mut experiment = Experiment::new(small(HabitatId::TheMire));
        experiment.advance();
        let json = serde_json::to_string(&experiment).unwrap();
        let mut restored: Experiment = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, experiment, "the restored experiment is identical");
        assert_eq!(restored.advance(), experiment.advance(), "and evolves identically from there");
    }

    #[test]
    fn every_evoly_carries_a_note_of_its_line() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let founders: Vec<_> = (0..30).filter_map(|index| experiment.ancestry(index)).collect();
        assert_eq!(founders.len(), 30, "one note per founder");
        assert_eq!(
            founders.iter().filter_map(|note| note.founder_number()).collect::<Vec<_>>(),
            (1..=30).collect::<Vec<_>>(),
            "founders are numbered in birth order"
        );
        assert_eq!(experiment.ancestry(30), None, "nobody was born there");

        let survived = (0..40).any(|_| experiment.advance().survivors > 0);
        assert!(survived, "somebody survives on the open plain within 40 generations");
        let notes: Vec<_> = (0..usize::try_from(experiment.population()).unwrap())
            .map(|index| experiment.ancestry(index))
            .collect();
        assert!(notes.iter().all(Option::is_some), "every child has a note: {notes:?}");
        let first = notes[0].unwrap();
        assert_eq!(first.generations(), 1, "children of the first surviving generation");
        assert_eq!(first.mutations(), 1, "a survivor's first child is a mutated one");
        assert_eq!(notes[1].unwrap().mutations(), 0, "its second child is its exact copy");
        assert!(
            (1..=30).contains(&first.founder_number().unwrap()),
            "it descends from one of the founders: {first:?}"
        );
        assert!(
            notes.iter().flatten().filter(|note| note.mutations() == 1).count() > 1,
            "the further children mutate as well: {notes:?}"
        );
    }

    #[test]
    fn a_line_grows_by_one_each_generation_and_restarts_after_an_extinction() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let mut expected = 0;
        for _ in 0..60 {
            let record = experiment.advance();
            expected = if record.survivors == 0 { 0 } else { expected + 1 };
            let note = experiment.ancestry(0).unwrap();
            assert_eq!(
                note.generations(),
                expected,
                "generation {}: births since the founders of this lineage",
                record.generation
            );
        }
        assert!(expected > 1, "the open plain keeps a lineage alive: {expected}");
    }

    #[test]
    fn recording_ancestry_changes_nothing_about_the_evolution() {
        let with = small(HabitatId::TheWall);
        let without = ExperimentConfig { ancestry: AncestryRecord::Off, ..with.clone() };
        let (mut noted, mut plain) = (Experiment::new(with), Experiment::new(without));
        for _ in 0..15 {
            assert_eq!(noted.advance(), plain.advance(), "the same history either way");
        }
        assert_eq!(plain.ancestry(0), None, "switched off: nothing is kept");
        assert!(noted.ancestry(0).is_some(), "switched on: a note");
    }

    #[test]
    fn an_experiment_saved_without_ancestry_goes_on_without_it() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        experiment.advance();
        let mut json: serde_json::Value = serde_json::to_value(&experiment).unwrap();
        json.as_object_mut().unwrap().remove("ancestry");
        json["config"].as_object_mut().unwrap().remove("ancestry");
        let mut old: Experiment = serde_json::from_value(json).unwrap();
        assert_eq!(old.ancestry(0), None, "the old save knows no lines");
        let mut fresh = experiment.clone();
        for _ in 0..25 {
            let record = old.advance();
            assert_eq!(record, fresh.advance(), "and evolves exactly as before");
            if record.survivors == 0 {
                assert!(
                    old.ancestry(0).is_some_and(Ancestry::is_start),
                    "new founders after an extinction are real founders"
                );
                return;
            }
            assert_eq!(old.ancestry(0), None, "a line cannot be made up afterwards");
        }
    }

    #[test]
    fn the_family_tree_holds_the_real_ancestors_of_everyone_alive() {
        let config =
            ExperimentConfig { ancestry: AncestryRecord::Tree, ..small(HabitatId::OpenPlain) };
        let mut experiment = Experiment::new(config);
        assert!(experiment.pedigree().is_some_and(Pedigree::is_empty), "founders: an empty tree");
        let mut parents = Vec::new();
        for _ in 0..60 {
            let mut generation = experiment.begin();
            generation.run_to_end(experiment.habitat());
            parents = generation.evolies().iter().map(|evoly| evoly.genome().clone()).collect();
            if experiment.conclude(generation).survivors > 0 && experiment.lineage_generation() > 4
            {
                break;
            }
        }
        let pedigree = experiment.pedigree().unwrap();
        let living = usize::try_from(experiment.population()).unwrap();
        for index in 0..living {
            let note = experiment.ancestry(index).unwrap();
            let line: Vec<_> = pedigree.line(index).collect();
            assert!(parents.contains(line[0].genome), "its parent lived in the last generation");
            assert_eq!(line[0].until, note.generations(), "Evoly {index}: up to its parent");
            assert_eq!(line.last().map(|oldest| oldest.from), Some(1), "back to a founder");
            for pair in line.windows(2) {
                assert_eq!(pair[1].until + 1, pair[0].from, "no generation is missing");
                assert_ne!(pair[1].genome, pair[0].genome, "a new entry means a changed genome");
            }
        }
        assert!(pedigree.len() < living * 5, "dead ends are dropped: {} ancestors", pedigree.len());
    }

    #[test]
    fn the_family_tree_changes_nothing_and_survives_a_save() {
        let plain = small(HabitatId::TheWall);
        let config = ExperimentConfig { ancestry: AncestryRecord::Tree, ..plain.clone() };
        let (mut tree, mut none) = (Experiment::new(config), Experiment::new(plain));
        for _ in 0..12 {
            assert_eq!(tree.advance(), none.advance(), "the same history either way");
        }
        assert_eq!(none.pedigree(), None, "no tree unless asked for");
        let json = serde_json::to_string(&tree).unwrap();
        let mut back: Experiment = serde_json::from_str(&json).unwrap();
        assert_eq!(back, tree, "round trip");
        assert_eq!(back.advance(), tree.advance(), "and it goes on the same");
        assert_eq!(back.pedigree(), tree.pedigree(), "with the same tree");
    }

    #[test]
    fn an_extinction_starts_the_family_tree_afresh() {
        let config = ExperimentConfig {
            ancestry: AncestryRecord::Tree,
            lifespan_seconds: 0,
            ..small(HabitatId::OpenPlain)
        };
        let mut experiment = Experiment::new(config);
        assert_eq!(experiment.advance().survivors, 0, "nobody gets anywhere in no time");
        assert!(experiment.pedigree().is_some_and(Pedigree::is_empty), "new founders, empty tree");
    }

    fn growing(seed: u64) -> ExperimentConfig {
        use domain_genetics::{Burst, Growth, LocusCount};
        let growth = Growth { chance: 0.2, limit: LocusCount::new(8), burst: Burst::UpTo(2) };
        let base = small(HabitatId::OpenPlain);
        ExperimentConfig {
            seed,
            loci: LocusCount::new(2),
            reproduction: Reproduction { growth, ..base.reproduction },
            ..base
        }
    }

    #[test]
    fn with_growth_genomes_get_longer_but_never_past_the_limit() {
        let mut experiment = Experiment::new(growing(1));
        let mut longest = 2;
        let mut mixed = false;
        for _ in 0..150 {
            let generation = experiment.begin();
            let lengths: Vec<usize> =
                generation.evolies().iter().map(|evoly| evoly.genome().motor().len()).collect();
            let (low, high) = (*lengths.iter().min().unwrap(), *lengths.iter().max().unwrap());
            assert!(low >= 2 && high <= 8, "between start and limit: {low} to {high}");
            longest = longest.max(high);
            mixed |= low != high;
            let mut generation = generation;
            generation.run_to_end(experiment.habitat());
            experiment.conclude(generation);
        }
        assert!(longest > 2, "some line gained genes within 150 generations");
        assert!(mixed, "and genomes of different length lived side by side");
    }

    #[test]
    fn growth_is_as_repeatable_as_everything_else() {
        let (mut first, mut second, mut other) =
            (Experiment::new(growing(5)), Experiment::new(growing(5)), Experiment::new(growing(6)));
        let mut differs = false;
        for _ in 0..40 {
            let record = first.advance();
            assert_eq!(record, second.advance(), "same seed, same history");
            differs |= record != other.advance();
        }
        assert_eq!(first, second, "down to every genome");
        assert!(differs, "another seed takes another path");
    }

    #[test]
    fn children_of_one_parent_are_born_as_siblings_and_founders_are_not() {
        let mut experiment = Experiment::new(small(HabitatId::OpenPlain));
        let first = experiment.begin();
        let founders = first.evolies();
        assert!(
            founders.iter().all(|evoly| !evoly.is_sibling_of(&founders[0])),
            "a founder has no siblings"
        );
        // Find a seed's generation with survivors: the open plain has some at once.
        let mut record = experiment.advance();
        while record.survivors == 0 {
            record = experiment.advance();
        }
        let ranks = parent_ranks(record.survivors, &experiment.config().reproduction);
        let born = experiment.begin();
        let children = born.evolies();
        assert_eq!(children.len(), ranks.len(), "one parent for every child");
        for (index, child) in children.iter().enumerate() {
            for (other, sibling) in children.iter().enumerate() {
                assert_eq!(
                    child.is_sibling_of(sibling),
                    ranks[index] == ranks[other],
                    "children {index} and {other}: siblings exactly when of the same parent"
                );
            }
        }
    }

    #[test]
    fn founders_after_an_extinction_have_no_siblings() {
        let doomed = ExperimentConfig { lifespan_seconds: 1, ..small(HabitatId::OpenPlain) };
        let mut experiment = Experiment::new(doomed);
        assert_eq!(experiment.advance().survivors, 0, "a second is not enough to get home");
        let recolonised = experiment.begin();
        let evolies = recolonised.evolies();
        assert!(
            evolies.iter().all(|evoly| !evoly.is_sibling_of(&evolies[0])),
            "random founders again"
        );
    }

    #[test]
    fn an_experiment_can_be_founded_by_the_evolies_of_another() {
        let mut raised = Experiment::new(small(HabitatId::OpenPlain));
        for _ in 0..8 {
            raised.advance();
        }
        let founders = raised.genomes().to_vec();
        assert!(!founders.is_empty(), "the open plain leaves somebody to found with");
        let config = ExperimentConfig { seed: 5, ..small(HabitatId::TheWall) };
        let moved = Experiment::founded_by(config.clone(), founders.clone());
        assert_eq!(moved.genomes(), founders.as_slice(), "generation 1 is exactly the founders");
        assert_eq!(moved.upcoming_generation(), 1, "and it is a new experiment");
        assert_eq!(moved.chronicle().generations(), 0, "with a chronicle of its own");

        // The same seed, settings and founders: the same history.
        let history = |mut experiment: Experiment| -> Vec<GenerationRecord> {
            (0..6).map(|_| experiment.advance()).collect()
        };
        assert_eq!(
            history(Experiment::founded_by(config.clone(), founders.clone())),
            history(moved),
            "founders are part of what defines a history"
        );
        assert_ne!(
            history(Experiment::founded_by(config.clone(), founders)),
            history(Experiment::new(config)),
            "and they make a difference to random ones"
        );
    }

    #[test]
    fn founders_never_exceed_what_the_habitat_carries_and_none_means_random_ones() {
        let config = small(HabitatId::OpenPlain);
        let many = Experiment::new(ExperimentConfig { founders: 60, ..config.clone() });
        let crowd: Vec<Genome> = many.genomes().iter().chain(many.genomes()).cloned().collect();
        assert_eq!(crowd.len(), 120, "twice what the habitat carries");
        let founded = Experiment::founded_by(config.clone(), crowd.clone());
        assert_eq!(founded.population(), 60, "the carrying capacity is the limit");
        assert_eq!(founded.genomes(), crowd.get(..60).unwrap_or_default(), "the first ones stay");
        assert_eq!(
            Experiment::founded_by(config.clone(), Vec::new()),
            Experiment::new(config),
            "no founders given: random ones, as in every new experiment"
        );
    }
}
