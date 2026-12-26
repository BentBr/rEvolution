//! One Evoly during its lifespan: what it inherited and what has happened to it.

use std::sync::OnceLock;

use domain_genetics::{Genome, Schedule};
use domain_habitat::{Habitat, IMPEDIMENT_PACE};
use domain_math::{Vec2, ratio};
use serde::{Deserialize, Serialize};

use crate::Lifecycle;

/// The least a course may change from one motor gene to the next, however calm the
/// Evoly: a twentieth of a thrust's whole range.
const LEAST_TURN: f32 = 0.1;
/// The energy an Evoly of middling vitality burns in one lifespan at full thrust.
/// Others burn it by the square of what vitality does to their pace - a quarter of
/// it the least vital, two and a quarter times as much the most vital, so that
/// covering a distance costs the vital more: at full thrust the most vital lasts
/// about three quarters of a lifespan.
const BURN: f32 = 0.6;
/// The energy an Evoly that holds still gets back in one lifespan. One that moves
/// with part of its thrust gets back the rest of that share.
const REST: f32 = 0.5;

/// The genome of an Evoly laid out for playing, worked out when it first acts.
///
/// It says nothing the genome does not say: it is neither stored nor compared.
#[derive(Debug, Clone, Default)]
struct Plan(OnceLock<Schedule>);

impl PartialEq for Plan {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// One living individual: its inherited genome plus this lifespan's state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evoly {
    genome: Genome,
    pub(crate) position: Vec2,
    arrival_tick: Option<u32>,
    /// Ticks spent in tar pits so far. They add up over the whole life.
    tarred: u32,
    /// The tick at which the tar killed it, if it did.
    mired_tick: Option<u32>,
    /// What is left of its reserve, from `1.0` at birth to `0.0`: spent by moving,
    /// regained by holding still and by a kill. With none left it cannot move.
    pub(crate) energy: f32,
    /// The tick at which another Evoly killed it, if one did.
    pub(crate) slain_tick: Option<u32>,
    /// How close it is to attacking whoever it touches: at `1.0` it does.
    pub(crate) urge: f32,
    /// Ticks it still stands dazed after an attack of its own was repelled.
    pub(crate) dazed: u32,
    /// Ticks until it attacks again or is attacked again.
    pub(crate) wary: u32,
    /// How many Evolies it has killed in this lifespan.
    pub(crate) kills: u32,
    /// Which parent of the generation before it was born of; `None` for a founder.
    /// Those of the same parent are siblings and do not attack each other.
    #[serde(default)]
    pub(crate) brood: Option<u32>,
    #[serde(skip)]
    plan: Plan,
}

impl Evoly {
    pub(crate) const fn born(genome: Genome, position: Vec2) -> Self {
        Self {
            genome,
            position,
            arrival_tick: None,
            tarred: 0,
            mired_tick: None,
            energy: 1.0,
            slain_tick: None,
            urge: 0.0,
            dazed: 0,
            wary: 0,
            kills: 0,
            brood: None,
            plan: Plan(OnceLock::new()),
        }
    }

    /// Whether the two were born of the same parent. Founders have no siblings.
    #[must_use]
    pub fn is_sibling_of(&self, other: &Self) -> bool {
        self.brood.is_some() && self.brood == other.brood
    }

    #[must_use]
    pub const fn genome(&self) -> &Genome {
        &self.genome
    }

    pub(crate) fn into_genome(self) -> Genome {
        self.genome
    }

    #[must_use]
    pub const fn position(&self) -> Vec2 {
        self.position
    }

    /// The tick at which it entered the refuge and has stayed since, if sheltered now.
    #[must_use]
    pub const fn arrival_tick(&self) -> Option<u32> {
        self.arrival_tick
    }

    #[must_use]
    pub const fn is_sheltered(&self) -> bool {
        self.arrival_tick.is_some()
    }

    /// The tick at which it died in a tar pit, if it did. A dead Evoly stays where it
    /// died and cannot be sheltered.
    #[must_use]
    pub const fn mired_tick(&self) -> Option<u32> {
        self.mired_tick
    }

    #[must_use]
    pub const fn is_mired(&self) -> bool {
        self.mired_tick.is_some()
    }

    /// The tick at which another Evoly killed it, if one did. It stays where it died.
    #[must_use]
    pub const fn slain_tick(&self) -> Option<u32> {
        self.slain_tick
    }

    #[must_use]
    pub const fn is_slain(&self) -> bool {
        self.slain_tick.is_some()
    }

    /// Dead before the cull: mired or slain.
    #[must_use]
    pub const fn is_dead(&self) -> bool {
        self.is_mired() || self.is_slain()
    }

    /// What is left of its energy, `0.0..=1.0`.
    #[must_use]
    pub const fn energy(&self) -> f32 {
        self.energy
    }

    /// How many Evolies it has killed in this lifespan.
    #[must_use]
    pub const fn kills(&self) -> u32 {
        self.kills
    }

    /// What vitality does to pace and to the time in tar: half of it for the least
    /// vital Evoly, one and a half times for the most - where vitality counts fully.
    pub(crate) fn vigor(&self, lifecycle: Lifecycle) -> f32 {
        let lean = self.genome.temperament().vitality.get() - 0.5;
        lifecycle.traits.vitality.mul_add(lean, 1.0)
    }

    /// Whether it can move at all right now: not out of energy, not dazed.
    pub(crate) fn can_move(&self, lifecycle: Lifecycle) -> bool {
        self.dazed == 0 && (self.energy > 0.0 || lifecycle.traits.vitality <= 0.0)
    }

    /// What this Evoly does at `tick`: which gene it expresses and how that moves it.
    #[must_use]
    pub fn action(&self, tick: u32, lifecycle: Lifecycle, habitat: &Habitat) -> Action {
        let phase = ratio(tick, lifecycle.lifespan_ticks);
        // A calm Evoly cannot throw its course around from one gene to the next.
        let calm = 1.0 - self.genome.temperament().erraticism.get();
        let turn = lifecycle.traits.erraticism.mul_add(-calm, 1.0) * 2.0;
        let turn = if turn >= 2.0 { turn } else { turn.max(LEAST_TURN) };
        // The turn of an Evoly is the same for its whole life: its genes are laid out
        // once. Asked with another one, the genome answers itself - the same, slower.
        let plan = Some(self.plan.0.get_or_init(|| self.genome.schedule(turn)))
            .filter(|plan| plan.is_for(turn));
        let gene_index =
            plan.map_or_else(|| self.genome.gene_index_at(phase), |plan| plan.gene_index_at(phase));
        let thrust = if self.can_move(lifecycle) {
            plan.map_or_else(
                || self.genome.course_at(gene_index, turn),
                |plan| plan.course_at(gene_index),
            )
        } else {
            Vec2::ZERO
        };
        let impeded = habitat.impedes(self.position);
        // What `Habitat::pace_factor` says, without asking the habitat a second time.
        let ground = if impeded { IMPEDIMENT_PACE } else { 1.0 };
        let at_home = if habitat.shelters(self.position) { lifecycle.refuge_pace } else { 1.0 };
        let pace = lifecycle.stride * self.vigor(lifecycle) * ground * at_home;
        Action { gene_index, thrust, pace, impeded }
    }

    /// What one tick of this `thrust` takes from the energy: the effort costs, the
    /// more the more vital the Evoly is, and holding back gives some of it back.
    fn burn(&self, thrust: Vec2, lifecycle: Lifecycle) -> f32 {
        let effort = thrust.x.abs().max(thrust.y.abs()).min(1.0);
        let vigor = self.vigor(lifecycle);
        let spent = effort * vigor * vigor * BURN;
        let regained = (1.0 - effort) * REST;
        lifecycle.traits.vitality * (spent - regained) * ratio(1, lifecycle.lifespan_ticks)
    }

    pub(crate) fn live_one_tick(&mut self, tick: u32, lifecycle: Lifecycle, habitat: &Habitat) {
        if self.is_dead() {
            return;
        }
        let action = self.action(tick, lifecycle, habitat);
        self.dazed = self.dazed.saturating_sub(1);
        self.wary = self.wary.saturating_sub(1);
        // Whoever cannot move does not rest either: an exhausted Evoly stays so.
        if self.can_move(lifecycle) {
            self.energy = (self.energy - self.burn(action.thrust, lifecycle)).clamp(0.0, 1.0);
        }
        self.position = habitat.travel(self.position, action.thrust.scaled(action.pace));
        if habitat.harms(self.position) {
            self.tarred = self.tarred.saturating_add(1);
            // The vital last longer in tar, the frail die sooner.
            let bearable = ratio(lifecycle.tar_ticks, 1) * self.vigor(lifecycle);
            if ratio(self.tarred, 1) >= bearable {
                // Dead on the spot, wherever that is - also inside the refuge.
                self.mired_tick = Some(tick);
                self.arrival_tick = None;
                return;
            }
        }
        self.arrival_tick =
            if habitat.shelters(self.position) { self.arrival_tick.or(Some(tick)) } else { None };
    }

    /// Killed by another Evoly at `tick`: dead where it stands.
    pub(crate) const fn fall(&mut self, tick: u32) {
        self.slain_tick = Some(tick);
        self.arrival_tick = None;
    }
}

/// What an Evoly is doing at one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Action {
    /// Index of the motor gene being expressed.
    pub gene_index: usize,
    /// The thrust it moves with, each axis in `-1.0..=1.0`: what the gene says, as
    /// far as the Evoly's erraticism lets its course turn - nothing while it cannot
    /// move.
    pub thrust: Vec2,
    /// Distance per tick at full thrust, after vitality, impediments and the refuge.
    pub pace: f32,
    /// Whether it is standing in an impediment.
    pub impeded: bool,
}

#[cfg(test)]
mod tests {
    use domain_genetics::{Allele, LocusCount, MotorGene, Temperament, TraitImpact};
    use domain_habitat::HabitatId;
    use domain_math::Rect;

    use super::*;

    const PLAIN: Lifecycle = Lifecycle {
        lifespan_ticks: 300,
        stride: 6.0,
        tar_ticks: 60,
        refuge_pace: 1.0,
        traits: TraitImpact::NONE,
    };
    const VITAL: Lifecycle =
        Lifecycle { traits: TraitImpact { vitality: 1.0, ..TraitImpact::NONE }, ..PLAIN };

    fn gene(east: f32, west: f32) -> MotorGene {
        MotorGene {
            west: Allele::new(west),
            east: Allele::new(east),
            north: Allele::MIN,
            south: Allele::MIN,
            span: Allele::MAX,
        }
    }

    fn runner(vitality: f32) -> Evoly {
        let temperament = Temperament { vitality: Allele::new(vitality), ..Temperament::CALM };
        Evoly::born(Genome::new(vec![gene(1.0, 0.0)], temperament), Vec2::new(300.0, 450.0))
    }

    /// How far `evoly` gets in `ticks` on the open plain, and what it is then.
    fn after(mut evoly: Evoly, lifecycle: Lifecycle, ticks: u32) -> (f32, Evoly) {
        let (habitat, from) = (HabitatId::OpenPlain.build(), evoly.position().x);
        for tick in 0..ticks {
            evoly.live_one_tick(tick, lifecycle, &habitat);
        }
        (evoly.position().x - from, evoly)
    }

    #[test]
    fn vitality_makes_an_evoly_faster_where_it_counts() {
        for (vitality, strides) in [(0.0, 0.5), (0.5, 1.0), (1.0, 1.5)] {
            let (covered, _) = after(runner(vitality), VITAL, 10);
            let wanted = 60.0 * strides;
            assert!((covered - wanted).abs() < 1e-3, "vitality {vitality}: {covered} of {wanted}");
            let (plain, _) = after(runner(vitality), PLAIN, 10);
            assert!((plain - 60.0).abs() < 1e-3, "vitality {vitality} without weight: {plain}");
        }
        let half =
            Lifecycle { traits: TraitImpact { vitality: 0.5, ..TraitImpact::NONE }, ..PLAIN };
        let (covered, _) = after(runner(1.0), half, 10);
        assert!((covered - 75.0).abs() < 1e-3, "at half weight half the gain: {covered}");
    }

    #[test]
    fn moving_burns_energy_and_the_vital_burn_it_sooner() {
        for (vitality, left) in [(0.0, 0.97), (0.5, 0.88), (1.0, 0.73)] {
            let (_, evoly) = after(runner(vitality), VITAL, 60);
            assert!(
                (evoly.energy() - left).abs() < 1e-3,
                "a fifth of a lifespan at vitality {vitality}: {} of {left}",
                evoly.energy()
            );
        }
        let (_, untouched) = after(runner(1.0), PLAIN, 150);
        assert!((untouched.energy() - 1.0).abs() < f32::EPSILON, "without weight nothing is burnt");
        let idle = Evoly::born(
            Genome::new(vec![gene(0.5, 0.5)], Temperament::CALM),
            Vec2::new(300.0, 450.0),
        );
        let (moved, idle) = after(idle, VITAL, 150);
        assert!(moved.abs() < f32::EPSILON, "opposed drives cancel");
        assert!((idle.energy() - 1.0).abs() < f32::EPSILON, "never more than a full reserve");
    }

    #[test]
    fn holding_still_gives_energy_back_but_not_to_the_exhausted() {
        // Runs east for the first half of its life, then holds still.
        let sprinter = |vitality: f32| {
            let temperament = Temperament {
                vitality: Allele::new(vitality),
                erraticism: Allele::MAX,
                ..Temperament::CALM
            };
            let genome = Genome::new(vec![gene(1.0, 0.0), gene(0.5, 0.5)], temperament);
            Evoly::born(genome, Vec2::new(300.0, 450.0))
        };
        let slow = Lifecycle { stride: 1.0, ..VITAL };
        let (_, tired) = after(sprinter(0.5), slow, 150);
        assert!((tired.energy() - 0.7).abs() < 1e-3, "half a life of running: {}", tired.energy());
        let (_, rested) = after(sprinter(0.5), slow, 300);
        assert!((rested.energy() - 0.95).abs() < 1e-3, "half a life of rest: {}", rested.energy());
        // Whoever is exhausted cannot move, and so does not rest either.
        let mut exhausted = Evoly::born(
            Genome::new(vec![gene(0.5, 0.5)], Temperament::CALM),
            Vec2::new(300.0, 450.0),
        );
        exhausted.energy = 0.0;
        let (_, spent) = after(exhausted, slow, 300);
        assert!(spent.energy().abs() < f32::EPSILON, "an exhausted Evoly stays exhausted");
    }

    #[test]
    fn an_evoly_out_of_energy_stops_where_it_is() {
        // Slow enough not to reach the far edge before the energy is gone.
        let slow = Lifecycle { stride: 2.0, ..VITAL };
        let (at_225, spent) = after(runner(1.0), slow, 225);
        assert!(spent.energy() < 1e-3, "its 223 ticks at full thrust are over: {}", spent.energy());
        let (at_300, still) = after(runner(1.0), slow, 300);
        assert!((at_300 - at_225).abs() < 3.1, "it gets no further: {at_225} then {at_300}");
        let habitat = HabitatId::OpenPlain.build();
        assert_eq!(still.action(299, slow, &habitat).thrust, Vec2::ZERO, "its thrust is gone");
        assert!(!still.is_dead(), "but it is alive, and counts if it lies in the refuge");
    }

    #[test]
    fn the_vital_last_longer_in_tar() {
        let pit = Rect::new(Vec2::new(0.0, 0.0), Vec2::new(1600.0, 900.0));
        let habitat = HabitatId::OpenPlain.build().with_tar_pits(vec![pit]);
        let mired_at = |vitality: f32, lifecycle: Lifecycle| {
            let temperament = Temperament { vitality: Allele::new(vitality), ..Temperament::CALM };
            let mut evoly = Evoly::born(
                Genome::new(vec![gene(0.5, 0.5)], temperament),
                Vec2::new(300.0, 450.0),
            );
            for tick in 0..300 {
                evoly.live_one_tick(tick, lifecycle, &habitat);
            }
            evoly.mired_tick()
        };
        assert_eq!(mired_at(0.0, VITAL), Some(29), "the frailest: one second");
        assert_eq!(mired_at(0.5, VITAL), Some(59), "in the middle: two");
        assert_eq!(mired_at(1.0, VITAL), Some(89), "the most vital: three");
        assert_eq!(mired_at(1.0, PLAIN), Some(59), "without weight: two for everybody");
    }

    #[test]
    fn a_calm_evoly_turns_slowly_and_an_erratic_one_at_once() {
        let erratic =
            Lifecycle { traits: TraitImpact { erraticism: 1.0, ..TraitImpact::NONE }, ..PLAIN };
        let habitat = HabitatId::OpenPlain.build();
        let thrust_late = |erraticism: f32, lifecycle: Lifecycle| {
            let temperament =
                Temperament { erraticism: Allele::new(erraticism), ..Temperament::CALM };
            let genome = Genome::new(vec![gene(1.0, 0.0), gene(0.0, 1.0)], temperament);
            let evoly = Evoly::born(genome, Vec2::new(800.0, 450.0));
            let action = evoly.action(299, lifecycle, &habitat);
            assert_eq!(action.gene_index, 1, "the second gene, which pushes west");
            action.thrust.x
        };
        assert!((thrust_late(1.0, erratic) + 1.0).abs() < 1e-6, "erratic: full speed back at once");
        assert!((thrust_late(0.5, erratic) - 0.0).abs() < 1e-6, "half: it comes to a halt");
        assert!((thrust_late(0.0, erratic) - 0.9).abs() < 1e-6, "calm: it barely slows");
        assert!(
            (thrust_late(0.0, PLAIN) + 1.0).abs() < 1e-6,
            "without weight every gene steers as it says"
        );
    }

    #[test]
    fn the_laid_out_genes_say_what_the_genome_says_and_are_no_part_of_an_evoly() {
        let habitat = HabitatId::OpenPlain.build();
        let mut prng = domain_prng::Prng::from_seed(5);
        for traits in [TraitImpact::NONE, TraitImpact::FULL] {
            let lifecycle = Lifecycle {
                lifespan_ticks: 240,
                stride: 6.0,
                tar_ticks: 60,
                refuge_pace: 1.0,
                traits,
            };
            let genome = Genome::random(LocusCount::new(24), &mut prng);
            let fresh = Evoly::born(genome.clone(), Vec2::new(300.0, 450.0));
            let acted = fresh.clone();
            let calm = 1.0 - genome.temperament().erraticism.get();
            let turn = traits.erraticism.mul_add(-calm, 1.0) * 2.0;
            let turn = if turn >= 2.0 { turn } else { turn.max(LEAST_TURN) };
            for tick in 0..240 {
                let action = acted.action(tick, lifecycle, &habitat);
                let index = genome.gene_index_at(ratio(tick, 240));
                assert_eq!(action.gene_index, index, "tick {tick}: the gene the genome names");
                assert_eq!(action.thrust, genome.course_at(index, turn), "tick {tick}: its course");
            }
            // Asked with another turn than the one its genes were laid out for, the
            // Evoly still answers for that turn.
            let other = Lifecycle { traits: TraitImpact::NONE, ..lifecycle };
            let index = genome.gene_index_at(0.5);
            let thrust = acted.action(120, other, &habitat).thrust;
            assert_eq!(thrust, genome.course_at(index, 2.0), "another turn: the genome answers");
            assert_eq!(acted, fresh, "having acted makes no other Evoly of it");
            let stored = serde_json::to_string(&acted).expect("encode");
            assert_eq!(stored, serde_json::to_string(&fresh).expect("encode"), "nor is it stored");
            let read: Evoly = serde_json::from_str(&stored).expect("decode");
            assert_eq!(
                read.action(7, lifecycle, &habitat),
                fresh.action(7, lifecycle, &habitat),
                "one that was read acts as one that was born"
            );
        }
    }
}
