//! The contract of an achievement: it has to say how it is earned.
//!
//! [`witness`] is a `match` without a catch-all arm, so a new [`AchievementId`] does not
//! compile into the tests before somebody has written down the shortest history that
//! earns it. The tests below then hold every witness against the real rules: it earns
//! its achievement, and one generation less (or one step less of the player) does not.

use std::collections::BTreeSet;

use domain_chronicle::{Chronicle, GenerationRecord};
use domain_habitat::HabitatId;

use crate::{
    AchievementId, EXPLOSION_EXPERIMENTS, GREAT_DYING_DEATHS, HECATOMB_DEATHS, LONG_TERM_SECONDS,
    LONGEST_GENOME, MEGADEATH_DEATHS, Mastered, Player, RADIATION_EXPERIMENTS, STASIS_GENERATIONS,
    Trade, earned, earned_by_player,
};

/// The shortest way to an achievement.
pub(crate) enum Witness {
    /// These generations, in this order: (population, survivors, mired, longest genome).
    Generations(Vec<(u32, u32, u32, u32)>),
    /// The same generation this many times: (population, survivors).
    Repeated(u32, (u32, u32)),
    /// This record of the player.
    Player(Player),
    /// Every other achievement unlocked.
    AllOthers,
}

const GENOME: u32 = 4;
/// A full population of which nobody, everybody or one in fifty gets home.
const LOST: (u32, u32, u32, u32) = (100, 0, 0, 0);
const HOME: (u32, u32, u32, u32) = (100, 100, 0, GENOME);
const HALF: (u32, u32, u32, u32) = (100, 50, 0, GENOME);

/// How `id` is earned. No catch-all arm: every achievement signs this.
pub(crate) fn witness(id: AchievementId) -> Witness {
    let player = |habitats, adapted, unpaused_seconds| {
        Witness::Player(Player { habitats, adapted, unpaused_seconds, ..Player::default() })
    };
    let deaths = |wanted: u64| {
        // A thousand die in each generation, and somebody lives: no other rule is met.
        let generations = u32::try_from(wanted.div_ceil(1_000)).unwrap_or(u32::MAX);
        Witness::Repeated(generations, (2_000, 1_000))
    };
    match id {
        // One generation is enough for both, whoever survives it - here nobody.
        AchievementId::Abiogenesis | AchievementId::MassExtinction => {
            Witness::Generations(vec![LOST])
        }
        AchievementId::FirstRefuge => Witness::Generations(vec![HALF]),
        AchievementId::Bottleneck => Witness::Generations(vec![(100, 4, 0, GENOME)]),
        AchievementId::LazarusTaxon => Witness::Generations(vec![LOST, HOME]),
        AchievementId::TotalAdaptation => Witness::Generations(vec![HOME]),
        AchievementId::Stasis => Witness::Repeated(STASIS_GENERATIONS, (100, 100)),
        // The 25th generation is the last that counts as fast.
        AchievementId::Punctuated => {
            let mut history = vec![HALF; 24];
            history.push(HOME);
            Witness::Generations(history)
        }
        AchievementId::Century => Witness::Repeated(100, (100, 50)),
        AchievementId::Millennium => Witness::Repeated(1_000, (100, 50)),
        AchievementId::DeepTime => Witness::Repeated(10_000, (100, 50)),
        AchievementId::Eon => Witness::Repeated(100_000, (100, 50)),
        AchievementId::Supereon => Witness::Repeated(1_000_000, (100, 50)),
        AchievementId::Hecatomb => deaths(HECATOMB_DEATHS),
        AchievementId::Megadeath => deaths(MEGADEATH_DEATHS),
        AchievementId::GreatDying => deaths(GREAT_DYING_DEATHS),
        // The first survivors carry fewer genes than the limit, later ones the limit.
        AchievementId::CValueParadox => {
            Witness::Generations(vec![HALF, (100, 50, 0, LONGEST_GENOME)])
        }
        // Twenty dead in the tar, fewer dead of anything else.
        AchievementId::TarPit => Witness::Generations(vec![(100, 61, 20, GENOME)]),
        AchievementId::NicheConstruction => player(1, 0, 0),
        AchievementId::AdaptiveRadiation => player(0, RADIATION_EXPERIMENTS, 0),
        AchievementId::CambrianExplosion => player(0, EXPLOSION_EXPERIMENTS, 0),
        AchievementId::LongTermExperiment => player(0, 0, LONG_TERM_SECONDS),
        AchievementId::TreeOfLife => Witness::AllOthers,
        AchievementId::Mastered(habitat) => {
            Witness::Player(Player { mastered: Mastered::of([habitat]), ..Player::default() })
        }
        AchievementId::Cosmopolitan => {
            Witness::Player(Player { mastered: Mastered::of(HabitatId::ALL), ..Player::default() })
        }
        AchievementId::Ontogeny => Witness::Player(Player { opened: true, ..Player::default() }),
        AchievementId::Panspermia => {
            let trade = Trade { shared: true, foreign_mastered: false };
            Witness::Player(Player { store: Some(trade), ..Player::default() })
        }
        AchievementId::InvasiveSpecies => {
            let trade = Trade { shared: false, foreign_mastered: true };
            Witness::Player(Player { store: Some(trade), ..Player::default() })
        }
        AchievementId::Extremophile => Witness::Player(Player {
            mastered: Mastered::of([HabitatId::TheCatacombs]),
            ..Player::default()
        }),
    }
}

fn chronicle(generations: impl Iterator<Item = (u32, u32, u32, u32)>) -> Chronicle {
    let mut chronicle = Chronicle::new();
    for (index, (population, survivors, mired, longest_genome)) in generations.enumerate() {
        chronicle.record(GenerationRecord {
            generation: u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1),
            population,
            capacity: population,
            survivors,
            perished: population.saturating_sub(survivors).saturating_sub(mired),
            eaten: 0,
            mired,
            longest_genome,
        });
    }
    chronicle
}

fn others(left_out: AchievementId) -> BTreeSet<AchievementId> {
    AchievementId::ALL
        .into_iter()
        .filter(|id| *id != AchievementId::TreeOfLife && *id != left_out)
        .collect()
}

/// Whether the witness of `id` earns it, and whether the same witness cut short by
/// its last step does.
fn holds(id: AchievementId) -> (bool, bool) {
    let nothing = BTreeSet::new();
    let by_history = |history: Vec<(u32, u32, u32, u32)>| {
        let short = history.len().saturating_sub(1);
        let whole = earned(&chronicle(history.iter().copied())).contains(&id);
        let cut = earned(&chronicle(history.into_iter().take(short))).contains(&id);
        (whole, cut)
    };
    match witness(id) {
        Witness::Generations(history) => by_history(history),
        Witness::Repeated(times, (population, survivors)) => {
            let one = (population, survivors, 0, GENOME);
            let run = |count: u32| earned(&chronicle((0..count).map(|_| one))).contains(&id);
            (run(times), run(times.saturating_sub(1)))
        }
        Witness::Player(player) => {
            // One habitat fewer, one experiment fewer, one second less, the opening not
            // done, nothing shared and nothing foreign mastered.
            let less = Player {
                habitats: player.habitats.saturating_sub(1),
                adapted: player.adapted.saturating_sub(1),
                unpaused_seconds: player.unpaused_seconds.saturating_sub(1),
                mastered: Mastered::of(
                    HabitatId::ALL.into_iter().filter(|known| player.mastered.has(*known)).skip(1),
                ),
                opened: false,
                store: player.store.map(|_| Trade::default()),
            };
            (
                earned_by_player(&player, &nothing).contains(&id),
                earned_by_player(&less, &nothing).contains(&id),
            )
        }
        Witness::AllOthers => {
            let player = Player::default();
            (
                earned_by_player(&player, &others(id)).contains(&id),
                earned_by_player(&player, &others(AchievementId::Abiogenesis)).contains(&id),
            )
        }
    }
}

#[test]
fn every_achievement_can_be_earned_and_its_witness_is_the_shortest_way() {
    for id in AchievementId::ALL {
        let (earned, earned_early) = holds(id);
        assert!(earned, "{}: its witness does not earn it", id.title());
        assert!(!earned_early, "{}: one step less earns it as well", id.title());
    }
}

#[test]
fn a_witness_is_of_the_kind_its_achievement_is() {
    for id in AchievementId::ALL {
        let of_the_player = matches!(witness(id), Witness::Player(_) | Witness::AllOthers);
        assert_eq!(
            of_the_player,
            id.is_of_the_player(),
            "{}: earned by an experiment or by the player - both lists have to agree",
            id.title()
        );
    }
}
