//! Achievements: milestones a player can reach by running experiments.
//!
//! Most achievements are a pure function of one [`Chronicle`], so unlocking is
//! deterministic and testable without the game running: [`earned`]. [`Progress`] is the
//! same rule read one generation at a time, so that a long experiment does not have to be
//! read again from its first generation after each new one.
//!
//! A few belong to the player rather than to one experiment ([`earned_by_player`]): they
//! are a pure function of a small [`Player`] record. Ideas that need more (gene
//! frequencies, predation) are in `docs/concept/09-achievements.md`.
//!
//! Every achievement has to be reachable: `witness.rs` holds the shortest history that
//! earns each one, and does not compile for an achievement without one.

mod id;
#[cfg(test)]
mod witness;

use std::collections::BTreeSet;

use domain_chronicle::{Chronicle, GenerationRecord};
use domain_habitat::{HabitatId, Level};
pub use id::AchievementId;

/// Cumulative deaths needed for [`AchievementId::Hecatomb`] and its larger siblings.
const HECATOMB_DEATHS: u64 = 100_000;
const MEGADEATH_DEATHS: u64 = 1_000_000;
const GREAT_DYING_DEATHS: u64 = 10_000_000;
/// Consecutive perfect generations needed for [`AchievementId::Stasis`].
const STASIS_GENERATIONS: u32 = 10;
/// Survival rate (percent) below which a generation counts as a bottleneck.
const BOTTLENECK_PERCENT: u32 = 5;
/// The latest generation of a total adaptation that still counts as [`AchievementId::Punctuated`].
const PUNCTUATED_GENERATIONS: u32 = 25;
/// The most motor genes a genome can have: what [`AchievementId::CValueParadox`] asks for.
pub const LONGEST_GENOME: u32 = 16;
/// The fewest deaths in tar pits in one generation for [`AchievementId::TarPit`].
const TAR_PIT_DEATHS: u32 = 20;
/// Experiments with a total adaptation needed for the two achievements that count them.
const RADIATION_EXPERIMENTS: usize = 10;
const EXPLOSION_EXPERIMENTS: usize = 100;
/// Seconds of simulating without a pause for [`AchievementId::LongTermExperiment`].
pub const LONG_TERM_SECONDS: u32 = 3_600;

fn is_bottleneck(population: u32, survivors: u32) -> bool {
    survivors > 0
        && u64::from(survivors).saturating_mul(100)
            < u64::from(population).saturating_mul(u64::from(BOTTLENECK_PERCENT))
}

/// How far an experiment is on the way from a crash back to total adaptation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Crash {
    #[default]
    None,
    /// A bottleneck or an extinction happened.
    Crashed,
    /// And a full population got home after it.
    Recovered,
}

/// What an experiment has shown so far, as far as the achievements care: a chronicle
/// read one generation at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    generations: u32,
    deaths: u64,
    extinctions: u32,
    bottleneck: bool,
    crash: Crash,
    /// The generation of the first total adaptation.
    adapted_in: Option<u32>,
    stasis: u32,
    longest_stasis: u32,
    /// The longest genome among the first survivors of the experiment.
    first_genome: Option<u32>,
    longest_genome: u32,
    tar_pit: bool,
    half_home: bool,
}

impl Progress {
    /// What the whole of `chronicle` has shown.
    #[must_use]
    pub fn of(chronicle: &Chronicle) -> Self {
        chronicle.records().iter().fold(Self::default(), |mut progress, record| {
            progress.observe(record);
            progress
        })
    }

    /// Takes the next generation of the chronicle into account.
    pub fn observe(&mut self, record: &GenerationRecord) {
        self.generations = self.generations.saturating_add(1);
        self.deaths = self.deaths.saturating_add(u64::from(record.deaths()));
        let adapted = record.is_total_adaptation();
        if record.is_extinction() {
            self.extinctions = self.extinctions.saturating_add(1);
        }
        if record.survivors > 0 {
            self.first_genome.get_or_insert(record.longest_genome);
        }
        let bottleneck = is_bottleneck(record.population, record.survivors);
        self.bottleneck |= bottleneck;
        if self.crash == Crash::None && (record.is_extinction() || bottleneck) {
            self.crash = Crash::Crashed;
        } else if self.crash == Crash::Crashed && adapted {
            self.crash = Crash::Recovered;
        }
        if adapted {
            self.adapted_in.get_or_insert(record.generation);
        }
        self.stasis = if adapted { self.stasis.saturating_add(1) } else { 0 };
        self.longest_stasis = self.longest_stasis.max(self.stasis);
        self.longest_genome = self.longest_genome.max(record.longest_genome);
        self.half_home |= record.population >= record.capacity
            && record.survivors.saturating_mul(2) >= record.population
            && record.population > 0;
        self.tar_pit |= record.mired >= TAR_PIT_DEATHS
            && record.mired > record.perished
            && record.mired > record.eaten;
    }

    /// Whether a full population has got every member into the refuge at least once.
    #[must_use]
    pub const fn is_adapted(&self) -> bool {
        self.adapted_in.is_some()
    }

    fn has(&self, id: AchievementId) -> bool {
        match id {
            AchievementId::Abiogenesis => self.generations >= 1,
            AchievementId::FirstRefuge => self.first_genome.is_some(),
            AchievementId::MassExtinction => self.extinctions > 0,
            AchievementId::Bottleneck => self.bottleneck,
            AchievementId::LazarusTaxon => self.crash == Crash::Recovered,
            AchievementId::TotalAdaptation => self.is_adapted(),
            AchievementId::Stasis => self.longest_stasis >= STASIS_GENERATIONS,
            AchievementId::Punctuated => {
                self.adapted_in.is_some_and(|generation| generation <= PUNCTUATED_GENERATIONS)
            }
            AchievementId::Century => self.generations >= 100,
            AchievementId::Millennium => self.generations >= 1_000,
            AchievementId::DeepTime => self.generations >= 10_000,
            AchievementId::Eon => self.generations >= 100_000,
            AchievementId::Supereon => self.generations >= 1_000_000,
            AchievementId::Hecatomb => self.deaths >= HECATOMB_DEATHS,
            AchievementId::Megadeath => self.deaths >= MEGADEATH_DEATHS,
            AchievementId::GreatDying => self.deaths >= GREAT_DYING_DEATHS,
            AchievementId::CValueParadox => {
                self.longest_genome >= LONGEST_GENOME
                    && self.first_genome.is_some_and(|first| first < LONGEST_GENOME)
            }
            AchievementId::TarPit => self.tar_pit,
            AchievementId::NicheConstruction
            | AchievementId::AdaptiveRadiation
            | AchievementId::CambrianExplosion
            | AchievementId::LongTermExperiment
            | AchievementId::TreeOfLife
            | AchievementId::Mastered(_)
            | AchievementId::Cosmopolitan
            | AchievementId::Ontogeny
            | AchievementId::Extremophile
            | AchievementId::Panspermia
            | AchievementId::InvasiveSpecies => false,
        }
    }

    /// How many generations were read.
    #[must_use]
    pub const fn generations(&self) -> u32 {
        self.generations
    }

    /// Whether at least half of a full population survived a generation.
    #[must_use]
    pub const fn half_home(&self) -> bool {
        self.half_home
    }

    /// Every achievement the experiment has earned so far.
    #[must_use]
    pub fn earned(&self) -> BTreeSet<AchievementId> {
        AchievementId::ALL.into_iter().filter(|id| self.has(*id)).collect()
    }
}

/// Every achievement the chronicle has earned so far.
#[must_use]
pub fn earned(chronicle: &Chronicle) -> BTreeSet<AchievementId> {
    Progress::of(chronicle).earned()
}

/// The built-in habitats a player has mastered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mastered(u32);

impl Mastered {
    fn bit(habitat: HabitatId) -> u32 {
        HabitatId::ALL
            .iter()
            .position(|known| *known == habitat)
            .and_then(|place| u32::try_from(place).ok())
            .and_then(|place| 1_u32.checked_shl(place))
            .unwrap_or(0)
    }

    #[must_use]
    pub fn of(habitats: impl IntoIterator<Item = HabitatId>) -> Self {
        Self(habitats.into_iter().fold(0, |bits, habitat| bits | Self::bit(habitat)))
    }

    #[must_use]
    pub fn has(self, habitat: HabitatId) -> bool {
        self.0 & Self::bit(habitat) != 0
    }

    /// Whether a habitat of this level is among them.
    #[must_use]
    pub fn has_any_of(self, level: Level) -> bool {
        HabitatId::ALL.into_iter().any(|habitat| habitat.level() == level && self.has(habitat))
    }

    /// Whether every built-in habitat is among them.
    #[must_use]
    pub fn is_complete(self) -> bool {
        HabitatId::ALL.into_iter().all(|habitat| self.has(habitat))
    }
}

/// What the game knows about the player beyond one experiment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Player {
    /// The built-in habitats in which a full population got home completely.
    pub mastered: Mastered,
    /// Whether every step of the opening is open, earned and not switched on.
    pub opened: bool,
    /// Habitats the player has built and saved.
    pub habitats: usize,
    /// Different experiments (seed and settings) that reached total adaptation.
    pub adapted: usize,
    /// How long the simulation has been running without a pause, in seconds.
    pub unpaused_seconds: u32,
    /// What the player has done with the habitats of a store that carries them from
    /// player to player. `None` when the game runs without such a store.
    pub store: Option<Trade>,
}

/// What a player has done with habitats that travel through a store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Trade {
    /// A habitat of the player is with the players of the store.
    pub shared: bool,
    /// A habitat somebody else built is mastered.
    pub foreign_mastered: bool,
}

/// Every achievement of the player's own that `player` has earned. `unlocked` is what
/// they have so far, from experiments or from here: the last one asks for all the others.
#[must_use]
pub fn earned_by_player(
    player: &Player,
    unlocked: &BTreeSet<AchievementId>,
) -> BTreeSet<AchievementId> {
    let mut earned: BTreeSet<AchievementId> = [
        (AchievementId::NicheConstruction, player.habitats > 0),
        (AchievementId::AdaptiveRadiation, player.adapted >= RADIATION_EXPERIMENTS),
        (AchievementId::CambrianExplosion, player.adapted >= EXPLOSION_EXPERIMENTS),
        (AchievementId::LongTermExperiment, player.unpaused_seconds >= LONG_TERM_SECONDS),
        (AchievementId::Cosmopolitan, player.mastered.is_complete()),
        (AchievementId::Ontogeny, player.opened),
        (AchievementId::Extremophile, player.mastered.has_any_of(Level::Deadly)),
        (AchievementId::Panspermia, player.store.is_some_and(|trade| trade.shared)),
        (AchievementId::InvasiveSpecies, player.store.is_some_and(|trade| trade.foreign_mastered)),
    ]
    .into_iter()
    .chain(
        HabitatId::ALL
            .into_iter()
            .map(|habitat| (AchievementId::Mastered(habitat), player.mastered.has(habitat))),
    )
    .filter_map(|(id, reached)| reached.then_some(id))
    .collect();
    let complete = AchievementId::ALL
        .into_iter()
        .filter(|id| *id != AchievementId::TreeOfLife)
        // Without a store its achievements do not exist: nobody is asked for them.
        .filter(|id| player.store.is_some() || !id.needs_store())
        .all(|id| unlocked.contains(&id) || earned.contains(&id));
    if complete {
        earned.insert(AchievementId::TreeOfLife);
    }
    earned
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chronicle(outcomes: &[(u32, u32)]) -> Chronicle {
        let mut chronicle = Chronicle::new();
        for (index, (population, survivors)) in outcomes.iter().enumerate() {
            chronicle.record(GenerationRecord {
                generation: u32::try_from(index).unwrap().saturating_add(1),
                population: *population,
                capacity: *population,
                survivors: *survivors,
                perished: population.saturating_sub(*survivors),
                eaten: 0,
                mired: 0,
                longest_genome: 4,
            });
        }
        chronicle
    }

    fn has(outcomes: &[(u32, u32)], id: AchievementId) -> bool {
        earned(&chronicle(outcomes)).contains(&id)
    }

    #[test]
    fn nothing_is_earned_before_the_first_generation() {
        assert!(earned(&Chronicle::new()).is_empty(), "an empty chronicle earns nothing");
    }

    #[test]
    fn all_lists_every_variant_once_with_a_unique_title() {
        let ids: BTreeSet<AchievementId> = AchievementId::ALL.into_iter().collect();
        let titles: BTreeSet<&str> =
            AchievementId::ALL.into_iter().map(AchievementId::title).collect();
        assert_eq!(ids.len(), AchievementId::ALL.len(), "no duplicate ids in ALL");
        assert_eq!(titles.len(), AchievementId::ALL.len(), "titles are unique");
    }

    #[test]
    fn first_generation_and_first_survivor() {
        assert!(has(&[(100, 0)], AchievementId::Abiogenesis), "one generation finished");
        assert!(!has(&[(100, 0)], AchievementId::FirstRefuge), "nobody reached the refuge");
        assert!(has(&[(100, 1)], AchievementId::FirstRefuge), "one Evoly reached the refuge");
    }

    #[test]
    fn extinction_and_bottleneck_are_distinct() {
        assert!(has(&[(100, 0)], AchievementId::MassExtinction), "zero survivors");
        assert!(!has(&[(100, 0)], AchievementId::Bottleneck), "extinction is not a bottleneck");
        assert!(has(&[(100, 4)], AchievementId::Bottleneck), "4 % survived");
        assert!(!has(&[(100, 5)], AchievementId::Bottleneck), "5 % is not below the threshold");
    }

    #[test]
    fn lazarus_needs_a_crash_before_the_adaptation() {
        assert!(has(&[(100, 2), (8, 8)], AchievementId::LazarusTaxon), "bottleneck then perfect");
        assert!(
            has(&[(100, 0), (100, 50), (200, 200)], AchievementId::LazarusTaxon),
            "extinction then perfect"
        );
        assert!(
            !has(&[(8, 8), (100, 2)], AchievementId::LazarusTaxon),
            "crash after the adaptation does not count"
        );
        assert!(!has(&[(100, 50), (200, 200)], AchievementId::LazarusTaxon), "no crash at all");
    }

    #[test]
    fn total_adaptation_and_its_fast_variant() {
        assert!(
            has(&[(100, 50), (200, 200)], AchievementId::TotalAdaptation),
            "perfect generation"
        );
        assert!(has(&[(100, 50), (200, 200)], AchievementId::Punctuated), "within 25 generations");
        let mut slow = vec![(100, 50); 25];
        slow.push((200, 200));
        assert!(has(&slow, AchievementId::TotalAdaptation), "perfect in generation 26");
        assert!(!has(&slow, AchievementId::Punctuated), "generation 26 is too late");
    }

    #[test]
    fn stasis_needs_ten_consecutive_perfect_generations() {
        let mut broken = vec![(10, 10); 9];
        broken.push((10, 9));
        broken.extend(vec![(10, 10); 9]);
        assert!(!has(&broken, AchievementId::Stasis), "two runs of nine do not add up");
        assert!(has(&[(10, 10); 10], AchievementId::Stasis), "ten in a row");
    }

    #[test]
    fn generation_count_milestones() {
        assert!(!has(&[(1, 1); 99], AchievementId::Century), "99 generations");
        assert!(has(&[(1, 1); 100], AchievementId::Century), "100 generations");
        assert!(!has(&[(1, 1); 100], AchievementId::Millennium), "100 is not 1000");
        assert!(has(&vec![(1, 1); 1_000], AchievementId::Millennium), "1000 generations");
        assert!(has(&vec![(1, 1); 10_000], AchievementId::DeepTime), "10000 generations");
    }

    #[test]
    fn hecatomb_counts_cumulative_deaths() {
        assert!(!has(&[(1_000, 1); 100], AchievementId::Hecatomb), "99 900 deaths");
        assert!(has(&[(1_000, 0); 100], AchievementId::Hecatomb), "100 000 deaths");
    }

    #[test]
    fn the_larger_milestones_need_larger_numbers() {
        let mut progress = Progress::default();
        let dying = GenerationRecord {
            generation: 1,
            population: 10_000,
            capacity: 10_000,
            survivors: 1,
            perished: 9_999,
            eaten: 0,
            mired: 0,
            longest_genome: 4,
        };
        let has = |seen: &Progress, id| seen.earned().contains(&id);
        for _ in 0..100 {
            progress.observe(&dying);
        }
        assert!(!has(&progress, AchievementId::Megadeath), "999 900 deaths");
        progress.observe(&dying);
        assert!(has(&progress, AchievementId::Megadeath), "more than a million deaths");
        assert!(!has(&progress, AchievementId::GreatDying), "but not ten million");
        for _ in 0..900 {
            progress.observe(&dying);
        }
        assert!(has(&progress, AchievementId::GreatDying), "1001 generations of 9999 deaths");
        let quiet = GenerationRecord { population: 1, capacity: 1, perished: 0, ..dying };
        for _ in 0..98_998 {
            progress.observe(&quiet);
        }
        assert!(!has(&progress, AchievementId::Eon), "99 999 generations");
        progress.observe(&quiet);
        assert!(has(&progress, AchievementId::Eon), "100 000 generations");
        assert!(!has(&progress, AchievementId::Supereon), "a million is ten times that");
        for _ in 0..900_000 {
            progress.observe(&quiet);
        }
        assert!(has(&progress, AchievementId::Supereon), "1 000 000 generations");
    }

    fn with(record: GenerationRecord, id: AchievementId) -> bool {
        let mut chronicle = Chronicle::new();
        chronicle.record(record);
        earned(&chronicle).contains(&id)
    }

    const PLAIN: GenerationRecord = GenerationRecord {
        generation: 1,
        population: 100,
        capacity: 100,
        survivors: 40,
        perished: 60,
        eaten: 0,
        mired: 0,
        longest_genome: 4,
    };

    #[test]
    fn the_tar_pit_needs_tar_to_be_the_main_killer_and_twenty_dead() {
        let tar = |mired: u32, perished: u32| GenerationRecord { mired, perished, ..PLAIN };
        assert!(with(tar(31, 29), AchievementId::TarPit), "more than the cull, and many");
        assert!(!with(tar(30, 30), AchievementId::TarPit), "as many as the cull is not more");
        assert!(!with(tar(19, 0), AchievementId::TarPit), "19 are too few");
        assert!(with(tar(20, 0), AchievementId::TarPit), "20 are enough");
        assert!(!with(PLAIN, AchievementId::TarPit), "no tar, no tar pit");
    }

    #[test]
    fn the_c_value_paradox_needs_a_genome_that_grew_to_the_limit() {
        let genome = |generation: u32, longest_genome: u32| GenerationRecord {
            generation,
            longest_genome,
            ..PLAIN
        };
        let grown = chronicle_of(&[genome(1, 4), genome(2, 9), genome(3, 16)]);
        assert!(earned(&grown).contains(&AchievementId::CValueParadox), "from 4 to 16");
        let short = chronicle_of(&[genome(1, 4), genome(2, 15)]);
        assert!(!earned(&short).contains(&AchievementId::CValueParadox), "15 is not the limit");
        let born_long = chronicle_of(&[genome(1, 16), genome(2, 16)]);
        assert!(
            !earned(&born_long).contains(&AchievementId::CValueParadox),
            "founders that already had 16 did not grow"
        );
        let nobody = GenerationRecord { survivors: 0, perished: 100, longest_genome: 0, ..PLAIN };
        let late = chronicle_of(&[nobody, genome(2, 5), genome(3, 16)]);
        assert!(
            earned(&late).contains(&AchievementId::CValueParadox),
            "a generation without survivors says nothing about where it started"
        );
    }

    fn chronicle_of(records: &[GenerationRecord]) -> Chronicle {
        let mut chronicle = Chronicle::new();
        for record in records {
            chronicle.record(*record);
        }
        chronicle
    }

    #[test]
    fn reading_generation_by_generation_earns_the_same_as_reading_the_chronicle() {
        let outcomes = [(100, 0), (100, 3), (100, 50), (100, 100), (100, 100), (100, 99)];
        let whole = chronicle(&outcomes);
        let mut progress = Progress::default();
        for (index, record) in whole.records().iter().enumerate() {
            progress.observe(record);
            let so_far = chronicle_of(&whole.records()[..=index]);
            assert_eq!(progress.earned(), earned(&so_far), "after generation {}", index + 1);
        }
        assert!(progress.is_adapted(), "a full population got home");
        assert!(!Progress::default().is_adapted(), "nothing has happened yet");
    }

    #[test]
    fn no_chronicle_earns_what_belongs_to_the_player() {
        let everything = chronicle(&[(100, 0), (100, 3), (100, 100)]);
        let earned = earned(&everything);
        for id in AchievementId::ALL {
            if id.is_of_the_player() {
                assert!(!earned.contains(&id), "{id:?} is not in any chronicle");
            }
        }
    }

    #[test]
    fn the_player_earns_by_building_by_adapting_often_and_by_patience() {
        let none = BTreeSet::new();
        let has = |player: Player, id| earned_by_player(&player, &none).contains(&id);
        let nobody = Player::default();
        assert!(earned_by_player(&nobody, &none).is_empty(), "nothing done, nothing earned");
        let builder = Player { habitats: 1, ..nobody };
        assert!(has(builder, AchievementId::NicheConstruction), "one saved habitat");
        assert!(!has(Player { adapted: 9, ..nobody }, AchievementId::AdaptiveRadiation), "nine");
        assert!(has(Player { adapted: 10, ..nobody }, AchievementId::AdaptiveRadiation), "ten");
        assert!(!has(Player { adapted: 99, ..nobody }, AchievementId::CambrianExplosion), "99");
        assert!(has(Player { adapted: 100, ..nobody }, AchievementId::CambrianExplosion), "100");
        let almost = Player { unpaused_seconds: LONG_TERM_SECONDS - 1, ..nobody };
        assert!(!has(almost, AchievementId::LongTermExperiment), "a second short of an hour");
        let patient = Player { unpaused_seconds: LONG_TERM_SECONDS, ..nobody };
        assert!(has(patient, AchievementId::LongTermExperiment), "one hour");
    }

    #[test]
    fn what_needs_a_store_exists_only_with_one() {
        let none = BTreeSet::new();
        let trade = Trade::default();
        let of = |done| Player { store: Some(done), ..Player::default() };
        assert!(earned_by_player(&Player::default(), &none).is_empty(), "no store: neither exists");
        let sharer = of(Trade { shared: true, ..trade });
        assert_eq!(
            earned_by_player(&sharer, &none),
            BTreeSet::from([AchievementId::Panspermia]),
            "a habitat with the players of the store"
        );
        let guest = of(Trade { foreign_mastered: true, ..trade });
        assert_eq!(
            earned_by_player(&guest, &none),
            BTreeSet::from([AchievementId::InvasiveSpecies]),
            "a habitat of somebody else, mastered"
        );
        // The tree asks for them where they exist, and nowhere else.
        let rest: BTreeSet<AchievementId> = AchievementId::ALL
            .into_iter()
            .filter(|id| !id.needs_store() && *id != AchievementId::TreeOfLife)
            .collect();
        let tree = AchievementId::TreeOfLife;
        assert!(earned_by_player(&Player::default(), &rest).contains(&tree), "without a store");
        assert!(!earned_by_player(&of(trade), &rest).contains(&tree), "two are missing there");
        let both = of(Trade { shared: true, foreign_mastered: true });
        assert!(earned_by_player(&both, &rest).contains(&tree), "all");
    }

    #[test]
    fn the_tree_of_life_needs_every_other_achievement() {
        let all_but = |missing: AchievementId| -> BTreeSet<AchievementId> {
            AchievementId::ALL
                .into_iter()
                .filter(|id| *id != missing && *id != AchievementId::TreeOfLife)
                .collect()
        };
        let nobody = Player::default();
        let missing_one = all_but(AchievementId::Supereon);
        assert!(
            !earned_by_player(&nobody, &missing_one).contains(&AchievementId::TreeOfLife),
            "one is still missing"
        );
        let complete = all_but(AchievementId::TreeOfLife);
        assert!(
            earned_by_player(&nobody, &complete).contains(&AchievementId::TreeOfLife),
            "all the others are there"
        );
        // The last one missing is earned in the same moment: both arrive together.
        let builder = Player { habitats: 1, ..nobody };
        let together = earned_by_player(&builder, &all_but(AchievementId::NicheConstruction));
        assert!(
            together.contains(&AchievementId::NicheConstruction)
                && together.contains(&AchievementId::TreeOfLife),
            "the last one brings the tree with it"
        );
    }

    #[test]
    fn half_of_a_full_population_at_home_is_noticed_and_a_small_one_is_not() {
        let seen = |outcomes: &[(u32, u32)]| {
            let mut records = chronicle(outcomes).records().to_vec();
            // The habitat carries a hundred, whatever was born.
            for record in &mut records {
                record.capacity = 100;
            }
            records.iter().fold(Progress::default(), |mut progress, record| {
                progress.observe(record);
                progress
            })
        };
        assert!(!seen(&[(100, 49)]).half_home(), "49 of 100 are not half");
        assert!(seen(&[(100, 50)]).half_home(), "50 of 100 are");
        assert!(!seen(&[(4, 3)]).half_home(), "3 of 4 while the habitat carries 100 do not count");
        assert!(seen(&[(100, 10), (100, 70), (100, 0)]).half_home(), "once is enough");
        assert_eq!(seen(&[(100, 1), (4, 1), (4, 2)]).generations(), 3, "generations are counted");
    }

    #[test]
    fn mastered_habitats_earn_their_achievements_and_all_of_them_one_more() {
        let nothing = BTreeSet::new();
        let one = Player { mastered: Mastered::of([HabitatId::TheWall]), ..Player::default() };
        let earned = earned_by_player(&one, &nothing);
        assert!(earned.contains(&AchievementId::Mastered(HabitatId::TheWall)), "the wall");
        assert!(!earned.contains(&AchievementId::Mastered(HabitatId::Chicane)), "nothing else");
        assert!(!earned.contains(&AchievementId::Cosmopolitan), "one is not all");
        let all = Player { mastered: Mastered::of(HabitatId::ALL), ..Player::default() };
        assert!(earned_by_player(&all, &nothing).contains(&AchievementId::Cosmopolitan), "all");
        let led = Player { opened: true, ..Player::default() };
        assert!(earned_by_player(&led, &nothing).contains(&AchievementId::Ontogeny), "the opening");
        assert!(!earned.contains(&AchievementId::Ontogeny), "not without it");
        assert!(!earned_by_player(&led, &nothing).contains(&AchievementId::Extremophile), "no");
        let hardest = [HabitatId::TheLabyrinth, HabitatId::TheWarren];
        let ultra = Player { mastered: Mastered::of(hardest), ..Player::default() };
        assert!(
            !earned_by_player(&ultra, &nothing).contains(&AchievementId::Extremophile),
            "ultra is not deadly"
        );
        let deadly =
            Player { mastered: Mastered::of([HabitatId::TheCatacombs]), ..Player::default() };
        assert!(
            earned_by_player(&deadly, &nothing).contains(&AchievementId::Extremophile),
            "a deadly habitat mastered"
        );
        assert_eq!(AchievementId::Mastered(HabitatId::TheMire).title(), "The Mire", "its name");
    }
}
