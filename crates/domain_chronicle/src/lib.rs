//! The chronicle: what happened in every generation, and the long-run
//! measurements derived from it (how long adaptation took, what it cost).

use domain_math::ratio;
use serde::{Deserialize, Serialize};

/// The bookkeeping of one finished generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationRecord {
    /// 1-based generation number.
    pub generation: u32,
    /// Evolies born into this generation.
    pub population: u32,
    /// Carrying capacity in force: the largest population the habitat supports.
    pub capacity: u32,
    /// Evolies in the refuge at the cull.
    pub survivors: u32,
    /// Evolies outside the refuge at the cull.
    pub perished: u32,
    /// Evolies eaten during the lifespan.
    pub eaten: u32,
    /// Evolies that died in a tar pit during the lifespan.
    pub mired: u32,
    /// The most motor genes any survivor carries; 0 when nobody survived.
    pub longest_genome: u32,
}

impl GenerationRecord {
    #[must_use]
    pub const fn deaths(&self) -> u32 {
        self.perished.saturating_add(self.eaten).saturating_add(self.mired)
    }

    /// Share of the population that survived, `0.0..=1.0`.
    #[must_use]
    pub const fn survival_rate(&self) -> f32 {
        ratio(self.survivors, self.population)
    }

    /// Nobody survived: the lineage died out this generation.
    #[must_use]
    pub const fn is_extinction(&self) -> bool {
        self.survivors == 0
    }

    /// Nobody died this generation, whatever the population size.
    #[must_use]
    pub const fn is_flawless(&self) -> bool {
        self.population > 0 && self.survivors == self.population
    }

    /// A flawless generation at full carrying capacity: the goal state of an experiment.
    ///
    /// Capacity matters: four clones of one lucky survivor all getting home is
    /// flawless, but it is not an adapted population.
    #[must_use]
    pub const fn is_total_adaptation(&self) -> bool {
        self.is_flawless() && self.population >= self.capacity
    }
}

/// The moment a full-capacity population first got every member into the refuge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adaptation {
    /// The generation in which nobody died.
    pub generation: u32,
    /// All deaths in the generations before it: the price of adapting.
    pub deaths: u64,
}

/// What the records add up to. Kept while recording, so that a question about a
/// million generations does not read a million records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Totals {
    deaths: u64,
    extinctions: u32,
    adaptation: Option<Adaptation>,
    best: Option<GenerationRecord>,
    lineage: u32,
    stasis: u32,
}

impl Totals {
    fn with(mut self, record: &GenerationRecord) -> Self {
        if self.adaptation.is_none() && record.is_total_adaptation() {
            self.adaptation =
                Some(Adaptation { generation: record.generation, deaths: self.deaths });
        }
        self.deaths = self.deaths.saturating_add(u64::from(record.deaths()));
        if record.is_extinction() {
            self.extinctions = self.extinctions.saturating_add(1);
            self.lineage = 0;
        } else {
            self.lineage = self.lineage.saturating_add(1);
        }
        self.stasis = if record.is_total_adaptation() { self.stasis.saturating_add(1) } else { 0 };
        // The earliest one on a tie: only strictly more survivors replace the best.
        if self.best.is_none_or(|best| record.survivors > best.survivors) {
            self.best = Some(*record);
        }
        self
    }
}

/// A chronicle as it is stored: the records alone. Everything else follows from them.
#[derive(Serialize, Deserialize)]
struct Stored {
    records: Vec<GenerationRecord>,
}

impl From<Stored> for Chronicle {
    fn from(stored: Stored) -> Self {
        let totals = stored.records.iter().fold(Totals::default(), Totals::with);
        Self { records: stored.records, totals }
    }
}

impl From<Chronicle> for Stored {
    fn from(chronicle: Chronicle) -> Self {
        Self { records: chronicle.records }
    }
}

/// Every generation of one experiment, in order.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "Stored", into = "Stored")]
pub struct Chronicle {
    records: Vec<GenerationRecord>,
    totals: Totals,
}

impl Chronicle {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, record: GenerationRecord) {
        self.totals = self.totals.with(&record);
        self.records.push(record);
    }

    #[must_use]
    pub fn records(&self) -> &[GenerationRecord] {
        &self.records
    }

    #[must_use]
    pub fn latest(&self) -> Option<&GenerationRecord> {
        self.records.last()
    }

    /// The generation with the most survivors so far (the earliest one on a tie).
    #[must_use]
    pub const fn best(&self) -> Option<&GenerationRecord> {
        self.totals.best.as_ref()
    }

    /// Number of finished generations.
    #[must_use]
    pub fn generations(&self) -> u32 {
        u32::try_from(self.records.len()).unwrap_or(u32::MAX)
    }

    /// Every Evoly that ever died: culled, eaten or mired.
    #[must_use]
    pub const fn total_deaths(&self) -> u64 {
        self.totals.deaths
    }

    /// How many generations ended with no survivor at all.
    #[must_use]
    pub const fn extinctions(&self) -> u32 {
        self.totals.extinctions
    }

    /// Finished generations of the current lineage: those since the last extinction.
    ///
    /// After an extinction the habitat is recolonised and the lineage count starts over.
    #[must_use]
    pub const fn lineage_generations(&self) -> u32 {
        self.totals.lineage
    }

    /// The first generation in which every Evoly survived, and what it cost to get there.
    #[must_use]
    pub const fn total_adaptation(&self) -> Option<Adaptation> {
        self.totals.adaptation
    }

    /// Length of the run of total-adaptation generations at the end of the chronicle.
    #[must_use]
    pub const fn current_stasis(&self) -> u32 {
        self.totals.stasis
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(generation: u32, population: u32, survivors: u32, eaten: u32) -> GenerationRecord {
        let perished = population.saturating_sub(survivors).saturating_sub(eaten);
        GenerationRecord {
            generation,
            population,
            capacity: population,
            survivors,
            perished,
            eaten,
            mired: 0,
            longest_genome: 0,
        }
    }

    fn chronicle(records: &[GenerationRecord]) -> Chronicle {
        let mut chronicle = Chronicle::new();
        for entry in records {
            chronicle.record(*entry);
        }
        chronicle
    }

    #[test]
    fn record_derivations() {
        let entry = record(1, 100, 25, 5);
        assert_eq!(entry.deaths(), 75, "perished + eaten");
        let with_tar = GenerationRecord { perished: 60, mired: 10, ..entry };
        assert_eq!(with_tar.deaths(), 75, "a death in a tar pit is a death like the others");
        assert!((entry.survival_rate() - 0.25).abs() < 1e-6, "quarter survived");
        assert!(!entry.is_extinction() && !entry.is_total_adaptation(), "ordinary generation");
        assert!(record(2, 100, 0, 0).is_extinction(), "no survivors is an extinction");
        assert!(record(3, 100, 100, 0).is_total_adaptation(), "all survived");
        assert!(!record(4, 0, 0, 0).is_total_adaptation(), "an empty generation is not adapted");
        let below_capacity = GenerationRecord { capacity: 1_000, ..record(5, 4, 4, 0) };
        assert!(below_capacity.is_flawless(), "nobody died");
        assert!(
            !below_capacity.is_total_adaptation(),
            "4 of 4 at capacity 1000 is not an adapted population"
        );
    }

    #[test]
    fn empty_chronicle_has_neutral_measurements() {
        let chronicle = Chronicle::new();
        assert_eq!(chronicle.generations(), 0, "no generations");
        assert_eq!(chronicle.total_deaths(), 0, "no deaths");
        assert_eq!(chronicle.total_adaptation(), None, "no adaptation");
        assert_eq!(chronicle.latest(), None, "no latest record");
        assert_eq!(chronicle.current_stasis(), 0, "no stasis");
    }

    #[test]
    fn best_is_the_earliest_generation_with_the_most_survivors() {
        let chronicle =
            chronicle(&[record(1, 100, 10, 0), record(2, 100, 60, 0), record(3, 100, 60, 0)]);
        assert_eq!(
            chronicle.best().map(|r| (r.generation, r.survivors)),
            Some((2, 60)),
            "first of the tied best"
        );
        assert_eq!(Chronicle::new().best(), None, "no generations, no best");
    }

    #[test]
    fn the_lineage_count_starts_over_after_an_extinction() {
        let mut log = chronicle(&[record(1, 100, 10, 0), record(2, 100, 20, 0)]);
        assert_eq!(log.lineage_generations(), 2, "no extinction yet");
        log.record(record(3, 100, 0, 0));
        assert_eq!(log.lineage_generations(), 0, "the extinction ends the lineage");
        log.record(record(4, 100, 5, 0));
        assert_eq!(log.lineage_generations(), 1, "first generation of the new lineage");
        assert_eq!(log.generations(), 4, "the overall count keeps running");
    }

    #[test]
    fn totals_accumulate() {
        let chronicle =
            chronicle(&[record(1, 100, 10, 0), record(2, 40, 0, 4), record(3, 100, 60, 0)]);
        assert_eq!(chronicle.generations(), 3, "three generations");
        assert_eq!(chronicle.total_deaths(), 90 + 40 + 40, "sum of all deaths");
        assert_eq!(chronicle.extinctions(), 1, "one extinction");
        assert_eq!(chronicle.latest().map(|r| r.generation), Some(3), "latest is the last record");
    }

    #[test]
    fn total_adaptation_reports_first_perfect_generation_and_its_price() {
        let chronicle = chronicle(&[
            record(1, 100, 10, 0),
            record(2, 40, 30, 0),
            record(3, 120, 120, 0),
            record(4, 480, 400, 0),
        ]);
        assert_eq!(
            chronicle.total_adaptation(),
            Some(Adaptation { generation: 3, deaths: 100 }),
            "generation 3 is the first without deaths; 90 + 10 died before"
        );
    }

    #[test]
    fn the_totals_are_the_same_whether_recorded_or_read_from_the_records() {
        // What a loaded chronicle says must not depend on how it came to be.
        let outcomes = [(100, 10), (100, 0), (100, 4), (100, 100), (100, 100), (100, 60)];
        let recorded = chronicle(
            &outcomes
                .iter()
                .zip(1..)
                .map(|((population, survivors), n)| record(n, *population, *survivors, 0))
                .collect::<Vec<_>>(),
        );
        let reread = Chronicle::from(Stored { records: recorded.records().to_vec() });
        assert_eq!(reread, recorded, "records and totals alike");
        let scan = recorded.records();
        let deaths: u64 = scan.iter().map(|entry| u64::from(entry.deaths())).sum();
        assert_eq!(recorded.total_deaths(), deaths, "the deaths, counted one by one");
        assert_eq!(recorded.extinctions(), 1, "one generation without a survivor");
        assert_eq!(recorded.lineage_generations(), 4, "four generations since it");
        assert_eq!(recorded.current_stasis(), 0, "the last generation lost some");
        assert_eq!(recorded.best().map(|best| best.generation), Some(4), "the first full house");
    }

    #[test]
    fn stasis_counts_only_the_trailing_perfect_run() {
        let chronicle = chronicle(&[
            record(1, 10, 10, 0),
            record(2, 10, 9, 0),
            record(3, 10, 10, 0),
            record(4, 10, 10, 0),
        ]);
        assert_eq!(chronicle.current_stasis(), 2, "the early perfect generation does not count");
    }
}
