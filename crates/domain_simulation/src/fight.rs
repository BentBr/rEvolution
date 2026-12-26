//! Attacks between Evolies that touch.
//!
//! Nothing here is drawn at random. An aggressive Evoly that touches another gets
//! closer to attacking with every tick of contact, the faster the more aggressive
//! and the less community-minded it is. Vitality decides the attack: the attacker's
//! against the victim's, plus what the community-minded around the victim add - as
//! far as the victim holds with them. The loser of an attack that succeeds is dead.
//!
//! Siblings - those born of the same parent - spare each other: touching one does
//! not bring an attack closer, and no attack goes against one.
//!
//! The refuge is safe: who is sheltered neither attacks nor is attacked nor helps.
//! So is the first second of a lifespan, when everybody is born on top of each other.

use domain_math::Vec2;

use crate::{Evoly, Lifecycle};

/// How close two Evolies are when they touch, in habitat units.
const CONTACT: f32 = 10.0;
/// How far the help of the community-minded reaches.
const HELP: f32 = 30.0;
/// How much closer to attacking one tick of contact brings a fully aggressive Evoly.
const URGE_PER_TICK: f32 = 0.1;
/// The ticks at the start of a lifespan in which nobody attacks.
const GRACE: u32 = 30;
/// Ticks after an attack in which neither side attacks or is attacked again.
const WARY: u32 = 15;
/// Ticks an attacker stands dazed when it was repelled.
const DAZED: u32 = 10;
/// The energy a kill gives.
const MEAL: f32 = 0.4;
/// The energy a repelled attack costs the attacker, and each helper.
const REPELLED_COST: f32 = 0.15;
const HELP_COST: f32 = 0.05;
/// How much of a helper's strength reaches the one it helps.
const HELP_SHARE: f32 = 0.5;

/// Whether anybody can ever be attacked under `lifecycle`.
pub(crate) fn is_on(lifecycle: Lifecycle) -> bool {
    lifecycle.traits.aggression > 0.0
}

fn within(a: Vec2, b: Vec2, reach: f32) -> bool {
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    dx.mul_add(dx, dy * dy) <= reach * reach
}

/// Whether `evoly` takes part in fights at all: alive and outside the refuge.
const fn takes_part(evoly: &Evoly) -> bool {
    !evoly.is_dead() && !evoly.is_sheltered()
}

/// How strong `evoly` is: its vitality, as far as vitality counts.
fn strength(evoly: &Evoly, lifecycle: Lifecycle) -> f32 {
    evoly.genome().temperament().vitality.get() * lifecycle.traits.vitality
}

/// How much `evoly` holds with others, as far as community counts.
fn bond(evoly: &Evoly, lifecycle: Lifecycle) -> f32 {
    evoly.genome().temperament().community.get() * lifecycle.traits.community
}

/// Everybody who touches somebody gets closer to attacking; who is ready attacks
/// the first one it touches. Pairs are visited from west to east, on equal footing
/// in birth order, so the outcome never depends on anything but the positions.
pub(crate) fn settle(evolies: &mut [Evoly], tick: u32, lifecycle: Lifecycle) {
    if !is_on(lifecycle) || tick < GRACE {
        return;
    }
    let mut order: Vec<usize> =
        (0..evolies.len()).filter(|index| evolies.get(*index).is_some_and(takes_part)).collect();
    order.sort_by(|a, b| {
        let x = |index: &usize| evolies.get(*index).map_or(0.0, |evoly| evoly.position().x);
        x(a).total_cmp(&x(b))
    });
    let mut touched = vec![false; evolies.len()];
    for (place, &first) in order.iter().enumerate() {
        for &second in order.iter().skip(place.saturating_add(1)) {
            let (Some(a), Some(b)) = (evolies.get(first), evolies.get(second)) else { continue };
            if b.position().x - a.position().x > CONTACT {
                break;
            }
            if !takes_part(a)
                || !takes_part(b)
                || a.is_sibling_of(b)
                || !within(a.position(), b.position(), CONTACT)
            {
                continue;
            }
            for (attacker, victim) in [(first, second), (second, first)] {
                if stirred(evolies, &mut touched, attacker, lifecycle) {
                    attack(evolies, (attacker, victim), tick, lifecycle);
                }
            }
        }
    }
}

/// Brings `index` one tick of contact closer to attacking - once per tick, however
/// many it touches - and says whether it attacks now.
fn stirred(
    evolies: &mut [Evoly],
    touched: &mut [bool],
    index: usize,
    lifecycle: Lifecycle,
) -> bool {
    let Some(evoly) = evolies.get_mut(index) else { return false };
    if evoly.wary > 0 || !takes_part(evoly) || !evoly.can_move(lifecycle) {
        return false;
    }
    if let Some(seen) = touched.get_mut(index)
        && !*seen
    {
        *seen = true;
        let aggression = evoly.genome().temperament().aggression.get();
        // The community-minded hold back.
        let spared = 1.0 - bond(evoly, lifecycle);
        let stir = lifecycle.traits.aggression * aggression * spared;
        evoly.urge = stir.mul_add(URGE_PER_TICK, evoly.urge);
    }
    evoly.urge >= 1.0
}

/// The attack of one Evoly on another that it touches.
fn attack(
    evolies: &mut [Evoly],
    (attacker, victim): (usize, usize),
    tick: u32,
    lifecycle: Lifecycle,
) {
    let (Some(hunter), Some(prey)) = (evolies.get(attacker), evolies.get(victim)) else { return };
    if !takes_part(prey) || prey.wary > 0 {
        return;
    }
    let power = strength(hunter, lifecycle) * hunter.energy.mul_add(0.5, 0.5);
    let at = prey.position();
    let helpers: Vec<usize> = (0..evolies.len())
        .filter(|index| *index != attacker && *index != victim)
        .filter(|index| {
            evolies.get(*index).is_some_and(|other| {
                takes_part(other)
                    && bond(other, lifecycle) > 0.0
                    && within(other.position(), at, HELP)
            })
        })
        .collect();
    let help: f32 = helpers
        .iter()
        .filter_map(|index| evolies.get(*index))
        .map(|helper| bond(helper, lifecycle) * strength(helper, lifecycle) * HELP_SHARE)
        .sum();
    let defence = bond(prey, lifecycle).mul_add(help, strength(prey, lifecycle));
    let won = power > defence;
    // Help that was not needed costs nothing: only a repelled attack was a fight.
    if !won && bond(prey, lifecycle) > 0.0 {
        for index in helpers {
            if let Some(helper) = evolies.get_mut(index) {
                helper.energy = (helper.energy - HELP_COST).max(0.0);
            }
        }
    }
    if let Some(attacked) = evolies.get_mut(victim) {
        attacked.wary = WARY;
        if won {
            attacked.fall(tick);
        }
    }
    if let Some(striker) = evolies.get_mut(attacker) {
        striker.urge = 0.0;
        striker.wary = WARY;
        if won {
            striker.energy = (striker.energy + MEAL).min(1.0);
            striker.kills = striker.kills.saturating_add(1);
        } else {
            striker.energy = (striker.energy - REPELLED_COST).max(0.0);
            striker.dazed = DAZED;
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::{Allele, Genome, MotorGene, Temperament, TraitImpact};
    use domain_habitat::HabitatId;

    use super::*;

    const FULL: Lifecycle = Lifecycle {
        lifespan_ticks: 300,
        stride: 6.0,
        tar_ticks: 60,
        refuge_pace: 1.0,
        traits: TraitImpact::FULL,
    };

    /// An Evoly that stands still at `x`, in the middle of the open plain.
    fn standing(x: f32, (vitality, aggression, community): (f32, f32, f32)) -> Evoly {
        let rest = MotorGene {
            west: Allele::MIN,
            east: Allele::MIN,
            north: Allele::MIN,
            south: Allele::MIN,
            span: Allele::MAX,
        };
        let temperament = Temperament {
            vitality: Allele::new(vitality),
            aggression: Allele::new(aggression),
            community: Allele::new(community),
            erraticism: Allele::MAX,
        };
        Evoly::born(Genome::new(vec![rest], temperament), Vec2::new(x, 450.0))
    }

    /// Lets `evolies` stand for `ticks` ticks from the end of the grace on.
    fn stand(mut evolies: Vec<Evoly>, lifecycle: Lifecycle, ticks: u32) -> Vec<Evoly> {
        let habitat = HabitatId::OpenPlain.build();
        for tick in GRACE..GRACE.saturating_add(ticks) {
            for evoly in &mut evolies {
                evoly.live_one_tick(tick, lifecycle, &habitat);
            }
            settle(&mut evolies, tick, lifecycle);
        }
        evolies
    }

    const BRUTE: (f32, f32, f32) = (1.0, 1.0, 0.0);
    const WEAKLING: (f32, f32, f32) = (0.2, 0.0, 0.0);

    #[test]
    fn a_strong_aggressive_evoly_kills_a_weaker_one_it_touches() {
        let after = stand(vec![standing(500.0, BRUTE), standing(505.0, WEAKLING)], FULL, 9);
        assert!(!after[1].is_dead(), "nine ticks of contact are not enough yet");
        let after_2 = stand(vec![standing(500.0, BRUTE), standing(505.0, WEAKLING)], FULL, 10);
        assert_eq!(after_2[1].slain_tick(), Some(GRACE + 9), "with the tenth it strikes");
        assert_eq!((after_2[0].kills(), after_2[1].kills()), (1, 0), "the kill is the brute's");
        assert!(!after_2[0].is_dead(), "and the brute lives");
        let apart = stand(vec![standing(500.0, BRUTE), standing(511.0, WEAKLING)], FULL, 60);
        assert!(!apart[1].is_dead(), "out of reach nothing happens");
    }

    #[test]
    fn the_less_aggressive_take_longer_and_the_peaceful_never_attack() {
        let mild = (1.0, 0.25, 0.0);
        let after = stand(vec![standing(500.0, mild), standing(505.0, WEAKLING)], FULL, 39);
        assert!(!after[1].is_dead(), "a quarter of the aggression: not after 39 ticks");
        let after_2 = stand(vec![standing(500.0, mild), standing(505.0, WEAKLING)], FULL, 41);
        assert!(after_2[1].is_slain(), "but after four times as long");
        let peaceful = (1.0, 0.0, 0.0);
        let after_3 = stand(vec![standing(500.0, peaceful), standing(505.0, WEAKLING)], FULL, 250);
        assert!(!after_3[1].is_dead(), "no aggression, no attack - however strong");
    }

    #[test]
    fn an_attack_on_someone_as_strong_is_repelled_and_costs_the_attacker() {
        let twin = (0.6, 1.0, 0.0);
        let after = stand(vec![standing(500.0, twin), standing(505.0, (0.6, 0.0, 0.0))], FULL, 10);
        assert!(!after[1].is_dead(), "equal strength: the victim stands");
        assert!((after[0].energy() - (1.0 - REPELLED_COST)).abs() < 1e-6, "the attacker pays");
        assert_eq!(after[0].dazed, DAZED, "and is dazed");
        assert_eq!(after[0].kills(), 0, "no kill");
    }

    #[test]
    fn the_community_minded_spare_others_and_defend_each_other() {
        let social_brute = (1.0, 1.0, 1.0);
        let after =
            stand(vec![standing(500.0, social_brute), standing(505.0, WEAKLING)], FULL, 250);
        assert!(!after[1].is_dead(), "full community: it never works itself up");
        // A weak but social victim with two social friends within reach of help.
        let friend = (0.9, 0.0, 1.0);
        let social_weakling = (0.2, 0.0, 1.0);
        let herd = vec![
            standing(500.0, BRUTE),
            standing(505.0, social_weakling),
            standing(520.0, friend),
            standing(530.0, friend),
        ];
        let after_2 = stand(herd, FULL, 10);
        assert!(!after_2[1].is_dead(), "0.2 + 2 x 0.45 beats the brute's 1.0");
        assert!((after_2[2].energy() - (1.0 - HELP_COST)).abs() < 1e-6, "helping costs the helper");
        assert_eq!(after_2[0].dazed, DAZED, "the brute is repelled");
        // The same friends do nothing for a victim that does not hold with them.
        let loner = vec![
            standing(500.0, BRUTE),
            standing(505.0, WEAKLING),
            standing(520.0, friend),
            standing(530.0, friend),
        ];
        let after_3 = stand(loner, FULL, 10);
        assert!(after_3[1].is_slain(), "a loner is on its own");
        assert!((after_3[2].energy() - 1.0).abs() < f32::EPSILON, "and nobody paid for it");
        // Too far away, friends do not help either.
        let far =
            vec![standing(500.0, BRUTE), standing(505.0, social_weakling), standing(540.0, friend)];
        assert!(stand(far, FULL, 10)[1].is_slain(), "help reaches 30 units, not 35");
    }

    #[test]
    fn a_kill_feeds_the_killer() {
        let mut hungry = standing(500.0, BRUTE);
        hungry.energy = 0.3;
        let after = stand(vec![hungry, standing(505.0, WEAKLING)], FULL, 10);
        assert!(after[1].is_slain(), "0.65 of its strength is still enough");
        // Ten ticks of standing gave it a sixtieth back before the meal.
        let fed = 0.3 + 1.0 / 60.0 + MEAL;
        assert!((after[0].energy() - fed).abs() < 1e-5, "a meal: {}", after[0].energy());
        let mut starved = standing(500.0, BRUTE);
        starved.energy = 0.0;
        let after_2 = stand(vec![starved, standing(505.0, WEAKLING)], FULL, 60);
        assert!(!after_2[1].is_dead(), "out of energy it attacks nobody");
    }

    #[test]
    fn nobody_is_attacked_in_the_refuge_in_the_first_second_or_without_weight() {
        let habitat = HabitatId::OpenPlain.build();
        let home = habitat.refuge().center().x;
        let mut sheltered = vec![standing(home, BRUTE), standing(home + 5.0, WEAKLING)];
        for tick in GRACE..GRACE.saturating_add(100) {
            for evoly in &mut sheltered {
                evoly.live_one_tick(tick, FULL, &habitat);
            }
            settle(&mut sheltered, tick, FULL);
        }
        assert!(sheltered.iter().all(Evoly::is_sheltered), "both are in the refuge");
        assert!(!sheltered[1].is_dead(), "the refuge is safe");

        let mut newborn = vec![standing(500.0, BRUTE), standing(505.0, WEAKLING)];
        for tick in 0..GRACE {
            settle(&mut newborn, tick, FULL);
        }
        assert!(!newborn[1].is_dead() && newborn[0].urge.abs() < f32::EPSILON, "grace at birth");

        let tame =
            Lifecycle { traits: TraitImpact { aggression: 0.0, ..TraitImpact::FULL }, ..FULL };
        assert!(!is_on(tame) && is_on(FULL), "aggression without weight switches attacks off");
        let after = stand(vec![standing(500.0, BRUTE), standing(505.0, WEAKLING)], tame, 100);
        assert!(!after[1].is_dead(), "then nobody is ever attacked");
    }

    #[test]
    fn the_outcome_does_not_depend_on_the_order_of_birth() {
        let crowd = |reversed: bool| {
            let mut evolies: Vec<Evoly> = (0..40_u8)
                .map(|n| {
                    let share = f32::from(n) / 40.0;
                    standing(share.mul_add(120.0, 400.0), (share, 1.0 - share, share * 0.5))
                })
                .collect();
            if reversed {
                evolies.reverse();
            }
            let mut fates: Vec<(u32, Option<u32>)> = stand(evolies, FULL, 200)
                .iter()
                .map(|evoly| (evoly.kills(), evoly.slain_tick()))
                .collect();
            if reversed {
                fates.reverse();
            }
            fates
        };
        let fates = crowd(false);
        assert!(fates.iter().any(|(_, slain)| slain.is_some()), "somebody dies in that crowd");
        assert_eq!(crowd(true), fates, "whoever was born first");
    }

    fn born_of(mut evoly: Evoly, parent: u32) -> Evoly {
        evoly.brood = Some(parent);
        evoly
    }

    #[test]
    fn siblings_spare_each_other_and_nobody_else() {
        let pair = |first: u32, second: u32| {
            vec![born_of(standing(500.0, BRUTE), first), born_of(standing(505.0, WEAKLING), second)]
        };
        let siblings = stand(pair(3, 3), FULL, 250);
        assert!(!siblings[1].is_dead(), "born of the same parent: never attacked");
        assert!(siblings[0].urge.abs() < f32::EPSILON, "touching a sibling stirs nothing");
        let strangers = stand(pair(3, 4), FULL, 10);
        assert!(strangers[1].is_slain(), "born of different parents: attacked as before");
        let founders = stand(vec![standing(500.0, BRUTE), standing(505.0, WEAKLING)], FULL, 10);
        assert!(founders[1].is_slain(), "founders have no parent and no siblings");
    }

    #[test]
    fn a_sibling_beside_a_stranger_is_spared_while_the_stranger_is_not() {
        let after = stand(
            vec![
                born_of(standing(500.0, BRUTE), 1),
                born_of(standing(504.0, WEAKLING), 1),
                born_of(standing(508.0, WEAKLING), 2),
            ],
            FULL,
            10,
        );
        assert!(!after[1].is_dead(), "the sibling lives, though it is the nearer one");
        assert!(after[2].is_slain(), "the stranger is the one attacked");
    }
}
