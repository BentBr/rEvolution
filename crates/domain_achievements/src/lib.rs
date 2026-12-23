//! Achievements: milestones a player can reach by running experiments.
//!
//! Every achievement here is a pure function of the [`Chronicle`], so unlocking
//! is deterministic and testable without the game running. Ideas that need more
//! than the chronicle (gene frequencies, predation) are listed in
//! `docs/concept/09-achievements.md` and land with their milestones.

use std::collections::BTreeSet;

use domain_chronicle::Chronicle;
use serde::{Deserialize, Serialize};

/// Cumulative deaths needed for [`AchievementId::Hecatomb`].
const HECATOMB_DEATHS: u64 = 100_000;
/// Consecutive perfect generations needed for [`AchievementId::Stasis`].
const STASIS_GENERATIONS: u32 = 10;
/// Survival rate (percent) below which a generation counts as a bottleneck.
const BOTTLENECK_PERCENT: u32 = 5;

/// Identifies one achievement. The serialized name is the save-file key: never rename a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AchievementId {
    /// Finish the first generation.
    Abiogenesis,
    /// An Evoly reaches the refuge for the first time.
    FirstRefuge,
    /// A generation ends with no survivor at all.
    MassExtinction,
    /// Fewer than 5 % survive, but the lineage goes on.
    Bottleneck,
    /// Recover from a bottleneck or extinction to total adaptation.
    LazarusTaxon,
    /// Every Evoly of a generation reaches the refuge.
    TotalAdaptation,
    /// Ten perfect generations in a row.
    Stasis,
    /// Total adaptation within 25 generations.
    Punctuated,
    /// Simulate 100 generations.
    Century,
    /// Simulate 1 000 generations.
    Millennium,
    /// Simulate 10 000 generations.
    DeepTime,
    /// 100 000 Evolies died along the way.
    Hecatomb,
}

impl AchievementId {
    pub const ALL: [Self; 12] = [
        Self::Abiogenesis,
        Self::FirstRefuge,
        Self::MassExtinction,
        Self::Bottleneck,
        Self::LazarusTaxon,
        Self::TotalAdaptation,
        Self::Stasis,
        Self::Punctuated,
        Self::Century,
        Self::Millennium,
        Self::DeepTime,
        Self::Hecatomb,
    ];

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Abiogenesis => "Abiogenesis",
            Self::FirstRefuge => "First Refuge",
            Self::MassExtinction => "Mass Extinction",
            Self::Bottleneck => "Bottleneck",
            Self::LazarusTaxon => "Lazarus Taxon",
            Self::TotalAdaptation => "Total Adaptation",
            Self::Stasis => "Stasis",
            Self::Punctuated => "Punctuated Equilibrium",
            Self::Century => "Century",
            Self::Millennium => "Millennium",
            Self::DeepTime => "Deep Time",
            Self::Hecatomb => "Hecatomb",
        }
    }
}

fn is_bottleneck(population: u32, survivors: u32) -> bool {
    survivors > 0
        && u64::from(survivors).saturating_mul(100)
            < u64::from(population).saturating_mul(u64::from(BOTTLENECK_PERCENT))
}

/// Whether the chronicle shows a crash (bottleneck or extinction) followed later by total adaptation.
fn recovered_from_a_crash(chronicle: &Chronicle) -> bool {
    let mut crashed = false;
    for record in chronicle.records() {
        if record.is_extinction() || is_bottleneck(record.population, record.survivors) {
            crashed = true;
        } else if crashed && record.is_total_adaptation() {
            return true;
        }
    }
    false
}

fn longest_stasis(chronicle: &Chronicle) -> u32 {
    let mut longest = 0_u32;
    let mut current = 0_u32;
    for record in chronicle.records() {
        current = if record.is_total_adaptation() { current.saturating_add(1) } else { 0 };
        longest = longest.max(current);
    }
    longest
}

fn is_earned(id: AchievementId, chronicle: &Chronicle) -> bool {
    let records = chronicle.records();
    match id {
        AchievementId::Abiogenesis => chronicle.generations() >= 1,
        AchievementId::FirstRefuge => records.iter().any(|record| record.survivors > 0),
        AchievementId::MassExtinction => chronicle.extinctions() > 0,
        AchievementId::Bottleneck => {
            records.iter().any(|record| is_bottleneck(record.population, record.survivors))
        }
        AchievementId::LazarusTaxon => recovered_from_a_crash(chronicle),
        AchievementId::TotalAdaptation => chronicle.total_adaptation().is_some(),
        AchievementId::Stasis => longest_stasis(chronicle) >= STASIS_GENERATIONS,
        AchievementId::Punctuated => {
            chronicle.total_adaptation().is_some_and(|adaptation| adaptation.generation <= 25)
        }
        AchievementId::Century => chronicle.generations() >= 100,
        AchievementId::Millennium => chronicle.generations() >= 1_000,
        AchievementId::DeepTime => chronicle.generations() >= 10_000,
        AchievementId::Hecatomb => chronicle.total_deaths() >= HECATOMB_DEATHS,
    }
}

/// Every achievement the chronicle has earned so far.
#[must_use]
pub fn earned(chronicle: &Chronicle) -> BTreeSet<AchievementId> {
    AchievementId::ALL.into_iter().filter(|id| is_earned(*id, chronicle)).collect()
}

#[cfg(test)]
mod tests {
    use domain_chronicle::GenerationRecord;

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
}
