//! One generation: a population of Evolies living out its lifespan.
//!
//! The simulation is tick-driven and fully deterministic: [`Generation::step`]
//! advances every Evoly by one tick, and the same genomes, habitat and random
//! stream always produce the same [`Verdict`]. Rendering and the headless
//! fast-forward both drive this same code.

use domain_genetics::Genome;
use domain_habitat::Habitat;
use domain_math::{Vec2, count, ratio};
use domain_prng::Prng;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// The fewest Evolies one thread takes on: below this, handing work over costs more
/// than doing it.
const PARALLEL_GRAIN: usize = 16;
/// How many Evoly-ticks a generation must still have for more than one core to pay
/// off. Measured on ten cores: 200 Evolies with a 20 s lifespan (120 000) run 2.7 times
/// as fast on all cores, 100 Evolies 1.6 times; a tenth of that gains nothing.
const PARALLEL_FROM: u64 = 40_000;

/// How much of its pace a maximally vigorous Evoly gives up: strength is heavy.
const VIGOR_DRAG: f32 = 0.5;

/// The fixed rules of one lifespan.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lifecycle {
    /// Length of the generation in ticks. At the last tick the cull happens.
    pub lifespan_ticks: u32,
    /// Distance covered per tick at full thrust on one axis, in habitat units.
    pub stride: f32,
    /// How many ticks of its life an Evoly lasts in tar pits: with this many it dies.
    pub tar_ticks: u32,
    /// The share of its pace an Evoly keeps inside the refuge: `1.0` moves on as
    /// before, `0.0` stops where it arrives.
    pub refuge_pace: f32,
}

/// One living individual: its inherited genome plus this lifespan's state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evoly {
    genome: Genome,
    position: Vec2,
    arrival_tick: Option<u32>,
    /// Ticks spent in tar pits so far. They add up over the whole life.
    tarred: u32,
    /// The tick at which the tar killed it, if it did.
    mired_tick: Option<u32>,
}

impl Evoly {
    #[must_use]
    pub const fn genome(&self) -> &Genome {
        &self.genome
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

    /// What this Evoly does at `tick`: which gene it expresses and how that moves it.
    #[must_use]
    pub fn action(&self, tick: u32, lifecycle: Lifecycle, habitat: &Habitat) -> Action {
        let phase = ratio(tick, lifecycle.lifespan_ticks);
        let gene_index = self.genome.gene_index_at(phase);
        let thrust = self.genome.motor().get(gene_index).map_or(Vec2::ZERO, |gene| gene.thrust());
        let impeded = habitat.impedes(self.position);
        let drag = self.genome.temperament().vigor.get().mul_add(-VIGOR_DRAG, 1.0);
        let calm = if habitat.shelters(self.position) { lifecycle.refuge_pace } else { 1.0 };
        Action {
            gene_index,
            thrust,
            pace: lifecycle.stride * drag * habitat.pace_factor(self.position) * calm,
            impeded,
        }
    }

    fn live_one_tick(&mut self, tick: u32, lifecycle: Lifecycle, habitat: &Habitat) {
        if self.is_mired() {
            return;
        }
        let action = self.action(tick, lifecycle, habitat);
        self.position = habitat.travel(self.position, action.thrust.scaled(action.pace));
        if habitat.harms(self.position) {
            self.tarred = self.tarred.saturating_add(1);
            if self.tarred >= lifecycle.tar_ticks {
                // Dead on the spot, wherever that is - also inside the refuge.
                self.mired_tick = Some(tick);
                self.arrival_tick = None;
                return;
            }
        }
        self.arrival_tick =
            if habitat.shelters(self.position) { self.arrival_tick.or(Some(tick)) } else { None };
    }
}

/// What an Evoly is doing at one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Action {
    /// Index of the motor gene being expressed.
    pub gene_index: usize,
    /// Net thrust of that gene, each axis in `-1.0..=1.0`.
    pub thrust: Vec2,
    /// Distance per tick at full thrust, after vigor drag and impediments.
    pub pace: f32,
    /// Whether it is standing in an impediment.
    pub impeded: bool,
}

/// A genome that made it through the cull.
#[derive(Debug, Clone, PartialEq)]
pub struct Survivor {
    /// Its place in the birth order of its generation (0-based).
    pub index: usize,
    pub genome: Genome,
    /// When it reached the refuge. Earlier arrival ranks as fitter.
    pub arrival_tick: u32,
}

/// The outcome of a finished generation.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// Evolies inside the refuge at the cull, fittest (earliest arrival) first.
    pub survivors: Vec<Survivor>,
    /// Evolies outside the refuge at the cull, and alive until then.
    pub perished: u32,
    /// Evolies eaten during the lifespan. Always 0 until predation lands (see roadmap M3).
    pub eaten: u32,
    /// Evolies that died in a tar pit during the lifespan.
    pub mired: u32,
}

/// A generation in progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Generation {
    evolies: Vec<Evoly>,
    lifecycle: Lifecycle,
    tick: u32,
}

impl Generation {
    /// Births one Evoly per genome at a random place in the nursery.
    #[must_use]
    pub fn spawn(
        genomes: Vec<Genome>,
        habitat: &Habitat,
        lifecycle: Lifecycle,
        prng: &mut Prng,
    ) -> Self {
        let evolies = genomes
            .into_iter()
            .map(|genome| Evoly {
                genome,
                position: habitat.spawn_point(prng),
                arrival_tick: None,
                tarred: 0,
                mired_tick: None,
            })
            .collect();
        Self { evolies, lifecycle, tick: 0 }
    }

    #[must_use]
    pub fn evolies(&self) -> &[Evoly] {
        &self.evolies
    }

    #[must_use]
    pub const fn tick(&self) -> u32 {
        self.tick
    }

    #[must_use]
    pub const fn lifecycle(&self) -> Lifecycle {
        self.lifecycle
    }

    #[must_use]
    pub const fn is_finished(&self) -> bool {
        self.tick >= self.lifecycle.lifespan_ticks
    }

    /// How many Evolies are in the refuge right now.
    #[must_use]
    pub fn sheltered(&self) -> u32 {
        count(self.evolies.iter().filter(|evoly| evoly.is_sheltered()).count())
    }

    /// Advances every Evoly by one tick. Does nothing once the lifespan is over.
    pub fn step(&mut self, habitat: &Habitat) {
        if self.is_finished() {
            return;
        }
        let (tick, lifecycle) = (self.tick, self.lifecycle);
        for evoly in &mut self.evolies {
            evoly.live_one_tick(tick, lifecycle, habitat);
        }
        self.tick = self.tick.saturating_add(1);
    }

    /// Fast-forwards to the end of the lifespan - on every core the machine has
    /// when there is enough left to do.
    ///
    /// Evolies do not affect each other within a lifespan, so each one lives out
    /// its remaining ticks on whichever thread picks it up. The result is the same
    /// as stepping tick by tick, whatever the number of threads. (Once Evolies take
    /// up space this no longer holds: see the crowding plan for the two-step tick.)
    pub fn run_to_end(&mut self, habitat: &Habitat) {
        let (from, lifecycle) = (self.tick, self.lifecycle);
        let live = |evoly: &mut Evoly| {
            for tick in from..lifecycle.lifespan_ticks {
                evoly.live_one_tick(tick, lifecycle, habitat);
            }
        };
        let remaining = u64::from(lifecycle.lifespan_ticks.saturating_sub(from));
        let work = remaining.saturating_mul(u64::from(count(self.evolies.len())));
        if work >= PARALLEL_FROM {
            self.evolies.par_iter_mut().with_min_len(PARALLEL_GRAIN).for_each(live);
        } else {
            self.evolies.iter_mut().for_each(live);
        }
        self.tick = self.tick.max(lifecycle.lifespan_ticks);
    }

    /// The cull: everyone outside the refuge dies. Call once the lifespan is over;
    /// calling early culls at the current tick.
    #[must_use]
    pub fn conclude(self) -> Verdict {
        let population = count(self.evolies.len());
        let mired = count(self.evolies.iter().filter(|evoly| evoly.is_mired()).count());
        let mut survivors: Vec<Survivor> = self
            .evolies
            .into_iter()
            .enumerate()
            .filter_map(|(index, evoly)| {
                evoly.arrival_tick.map(|arrival_tick| Survivor {
                    index,
                    genome: evoly.genome,
                    arrival_tick,
                })
            })
            .collect();
        // Stable sort: equal arrivals keep birth order, so the ranking is deterministic.
        survivors.sort_by_key(|survivor| survivor.arrival_tick);
        let perished = population.saturating_sub(count(survivors.len())).saturating_sub(mired);
        Verdict { survivors, perished, eaten: 0, mired }
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::{Allele, MotorGene, Temperament};
    use domain_habitat::HabitatId;
    use domain_math::Rect;

    use super::*;

    const LIFECYCLE: Lifecycle =
        Lifecycle { lifespan_ticks: 300, stride: 6.0, tar_ticks: 60, refuge_pace: 1.0 };

    fn walker(west: f32, east: f32, vigor: f32) -> Genome {
        let gene = MotorGene {
            west: Allele::new(west),
            east: Allele::new(east),
            north: Allele::MIN,
            south: Allele::MIN,
            span: Allele::MAX,
        };
        let temperament = Temperament {
            vigor: Allele::new(vigor),
            aggression: Allele::MIN,
            altruism: Allele::MIN,
        };
        Genome::new(vec![gene], temperament)
    }

    fn run(genomes: Vec<Genome>, habitat: &Habitat) -> Verdict {
        let mut generation =
            Generation::spawn(genomes, habitat, LIFECYCLE, &mut Prng::from_seed(1));
        generation.run_to_end(habitat);
        generation.conclude()
    }

    #[test]
    fn eastward_runner_survives_on_the_open_plain() {
        let verdict = run(vec![walker(0.0, 1.0, 0.0)], &HabitatId::OpenPlain.build());
        assert_eq!(verdict.survivors.len(), 1, "the runner reaches the refuge");
        assert_eq!(verdict.perished, 0, "nobody perished");
    }

    #[test]
    fn idler_and_westward_runner_perish() {
        let verdict =
            run(vec![walker(0.5, 0.5, 0.0), walker(1.0, 0.0, 0.0)], &HabitatId::OpenPlain.build());
        assert!(verdict.survivors.is_empty(), "neither reaches the refuge");
        assert_eq!(verdict.perished, 2, "both perished");
        assert_eq!(verdict.eaten, 0, "no predation yet");
    }

    /// The open plain with tar from `west` to `east`, across its whole height.
    fn tarred(strips: &[(f32, f32)]) -> Habitat {
        let pits = strips
            .iter()
            .map(|(west, east)| Rect::new(Vec2::new(*west, 0.0), Vec2::new(*east, 900.0)))
            .collect();
        HabitatId::OpenPlain.build().with_tar_pits(pits)
    }

    #[test]
    fn a_narrow_tar_pit_is_crossed_and_a_wide_one_kills() {
        // In tar a runner covers 2.1 units a tick and lasts 60 ticks: 126 units.
        let crossed = run(vec![walker(0.0, 1.0, 0.0)], &tarred(&[(600.0, 660.0)]));
        assert_eq!(crossed.survivors.len(), 1, "60 units of tar are survivable");
        assert_eq!(crossed.mired, 0, "nobody died in it");
        let stuck = run(vec![walker(0.0, 1.0, 0.0)], &tarred(&[(600.0, 1000.0)]));
        assert!(stuck.survivors.is_empty(), "400 units are not");
        assert_eq!((stuck.mired, stuck.perished), (1, 0), "it died in the tar, not at the cull");
    }

    #[test]
    fn time_in_tar_adds_up_over_the_whole_life() {
        // 80 units take 39 ticks: one such pit is survivable, two are not.
        let one = run(vec![walker(0.0, 1.0, 0.0)], &tarred(&[(500.0, 580.0)]));
        assert_eq!(one.survivors.len(), 1, "one pit of 80 units");
        let two = run(vec![walker(0.0, 1.0, 0.0)], &tarred(&[(500.0, 580.0), (900.0, 980.0)]));
        assert_eq!(two.mired, 1, "the second pit finishes what the first began");
    }

    #[test]
    fn a_mired_evoly_stays_where_it_died_and_is_never_sheltered() {
        let habitat = tarred(&[(0.0, 1600.0)]);
        let mut generation = Generation::spawn(
            vec![walker(0.0, 1.0, 0.0), walker(0.5, 0.5, 0.0)],
            &habitat,
            LIFECYCLE,
            &mut Prng::from_seed(3),
        );
        for _ in 0..LIFECYCLE.tar_ticks {
            assert!(generation.evolies().iter().all(|evoly| !evoly.is_mired()), "still alive");
            generation.step(&habitat);
        }
        let died_at: Vec<Vec2> = generation.evolies().iter().map(Evoly::position).collect();
        assert!(
            generation.evolies().iter().all(|evoly| evoly.mired_tick() == Some(59)),
            "everything is tar: both die at the end of their second second"
        );
        generation.run_to_end(&habitat);
        let after: Vec<Vec2> = generation.evolies().iter().map(Evoly::position).collect();
        assert_eq!(after, died_at, "the dead do not move");
        assert_eq!(generation.sheltered(), 0, "and are not sheltered");
        let verdict = generation.conclude();
        assert_eq!((verdict.mired, verdict.perished), (2, 0), "both counted as mired");
    }

    #[test]
    fn a_tar_pit_in_the_refuge_kills_there_too() {
        // The refuge of the open plain begins at x = 1400.
        let verdict = run(vec![walker(0.0, 1.0, 0.0)], &tarred(&[(1400.0, 1600.0)]));
        assert!(verdict.survivors.is_empty(), "reaching the refuge is not enough");
        assert_eq!(verdict.mired, 1, "the tar inside it kills");
    }

    #[test]
    fn a_straight_runner_is_stopped_by_the_wall() {
        let verdict = run(vec![walker(0.0, 1.0, 0.0)], &HabitatId::TheWall.build());
        assert_eq!(verdict.perished, 1, "the wall blocks a purely eastward programme");
    }

    #[test]
    fn overshooting_the_refuge_keeps_the_evoly_inside_bounds() {
        let habitat = HabitatId::OpenPlain.build();
        let mut generation = Generation::spawn(
            vec![walker(0.0, 1.0, 0.0)],
            &habitat,
            LIFECYCLE,
            &mut Prng::from_seed(1),
        );
        generation.run_to_end(&habitat);
        let position = generation.evolies()[0].position();
        assert!(
            habitat.bounds().contains(position),
            "runner stays in the habitat, at {position:?}"
        );
    }

    #[test]
    fn vigor_slows_an_evoly_down() {
        let habitat = HabitatId::OpenPlain.build();
        let mut generation = Generation::spawn(
            vec![walker(0.0, 1.0, 0.0), walker(0.0, 1.0, 1.0)],
            &habitat,
            LIFECYCLE,
            &mut Prng::from_seed(1),
        );
        let start: Vec<f32> = generation.evolies().iter().map(|e| e.position().x).collect();
        for _ in 0..10 {
            generation.step(&habitat);
        }
        let covered: Vec<f32> = generation
            .evolies()
            .iter()
            .zip(&start)
            .map(|(evoly, from)| evoly.position().x - from)
            .collect();
        assert!(
            (covered[0] - 60.0).abs() < 1e-3,
            "light body covers 10 full strides, got {}",
            covered[0]
        );
        assert!(
            (covered[1] - 30.0).abs() < 1e-3,
            "heavy body covers half of that, got {}",
            covered[1]
        );
    }

    #[test]
    fn an_impediment_slows_an_evoly_down() {
        let mire = HabitatId::TheMire.build();
        let inside = mire.impediments()[0].center();
        let mut generation = Generation::spawn(
            vec![walker(0.0, 1.0, 0.0)],
            &mire,
            LIFECYCLE,
            &mut Prng::from_seed(1),
        );
        generation.evolies[0].position = inside;
        let action = generation.evolies()[0].action(0, LIFECYCLE, &mire);
        assert!(action.impeded, "standing in the bog");
        let slowed = 6.0 * domain_habitat::IMPEDIMENT_PACE;
        assert!((action.pace - slowed).abs() < 1e-5, "pace is cut, got {}", action.pace);
        generation.step(&mire);
        let covered = generation.evolies()[0].position().x - inside.x;
        assert!((covered - 2.1).abs() < 1e-3, "one slowed stride east, got {covered}");
    }

    #[test]
    fn action_reports_the_expressed_gene() {
        let habitat = HabitatId::OpenPlain.build();
        let generation = Generation::spawn(
            vec![walker(0.25, 1.0, 1.0)],
            &habitat,
            LIFECYCLE,
            &mut Prng::from_seed(1),
        );
        let action = generation.evolies()[0].action(0, LIFECYCLE, &habitat);
        assert_eq!(action.gene_index, 0, "the only gene");
        assert!((action.thrust.x - 0.75).abs() < 1e-6, "east minus west");
        assert!((action.pace - 3.0).abs() < 1e-6, "full vigor halves the stride");
        assert!(!action.impeded, "open ground");
    }

    #[test]
    fn survivors_are_ranked_by_arrival() {
        let verdict =
            run(vec![walker(0.0, 0.8, 0.0), walker(0.0, 1.0, 0.0)], &HabitatId::OpenPlain.build());
        let arrivals: Vec<u32> = verdict.survivors.iter().map(|s| s.arrival_tick).collect();
        assert_eq!(arrivals.len(), 2, "both arrive");
        assert!(arrivals.is_sorted(), "earliest arrival first: {arrivals:?}");
    }

    #[test]
    fn step_stops_at_the_end_of_the_lifespan() {
        let habitat = HabitatId::OpenPlain.build();
        let mut generation = Generation::spawn(
            vec![walker(0.0, 1.0, 0.0)],
            &habitat,
            LIFECYCLE,
            &mut Prng::from_seed(1),
        );
        generation.run_to_end(&habitat);
        let before = generation.clone();
        generation.step(&habitat);
        assert!(generation.is_finished(), "lifespan is over");
        assert_eq!(generation, before, "stepping a finished generation changes nothing");
        assert_eq!(generation.tick(), LIFECYCLE.lifespan_ticks, "tick stops at the lifespan");
    }

    #[test]
    fn same_inputs_give_the_same_verdict() {
        let habitat = HabitatId::Chicane.build();
        let mut prng = Prng::from_seed(9);
        let genomes: Vec<Genome> = (0..50)
            .map(|_| Genome::random(domain_genetics::LocusCount::new(4), &mut prng))
            .collect();
        assert_eq!(
            run(genomes.clone(), &habitat),
            run(genomes, &habitat),
            "the simulation is deterministic"
        );
    }

    #[test]
    fn sheltered_counts_evolies_currently_in_the_refuge() {
        let habitat = HabitatId::OpenPlain.build();
        let mut generation = Generation::spawn(
            vec![walker(0.0, 1.0, 0.0), walker(0.5, 0.5, 0.0)],
            &habitat,
            LIFECYCLE,
            &mut Prng::from_seed(1),
        );
        assert_eq!(generation.sheltered(), 0, "nobody starts in the refuge");
        generation.run_to_end(&habitat);
        assert_eq!(generation.sheltered(), 1, "only the runner is sheltered");
    }

    #[test]
    fn a_survivor_remembers_its_place_in_the_birth_order() {
        let habitat = HabitatId::OpenPlain.build();
        let genomes = vec![
            walker(1.0, 0.0, 0.0),
            walker(0.0, 1.0, 0.0),
            walker(1.0, 0.0, 0.0),
            walker(0.0, 1.0, 0.5),
        ];
        let verdict = run(genomes.clone(), &habitat);
        assert_eq!(
            verdict.survivors.iter().map(|survivor| survivor.index).collect::<Vec<_>>(),
            [1, 3],
            "the two that walked east, the lighter one first"
        );
        for survivor in &verdict.survivors {
            assert_eq!(
                survivor.genome, genomes[survivor.index],
                "index and genome belong together"
            );
        }
    }

    #[test]
    fn running_to_the_end_on_all_cores_equals_stepping_tick_by_tick() {
        // 2 000 Evolies x 300 ticks: enough work for every core. The other tests of
        // this file run small generations, on one core.
        let mut prng = Prng::from_seed(21);
        let genomes: Vec<Genome> = (0..2_000)
            .map(|_| Genome::random(domain_genetics::LocusCount::new(6), &mut prng))
            .collect();
        let habitat = HabitatId::Chicane.build();
        let spawn =
            || Generation::spawn(genomes.clone(), &habitat, LIFECYCLE, &mut Prng::from_seed(3));
        let (mut stepped, mut parallel, mut resumed) = (spawn(), spawn(), spawn());
        while !stepped.is_finished() {
            stepped.step(&habitat);
        }
        parallel.run_to_end(&habitat);
        assert_eq!(parallel, stepped, "every position and arrival tick is identical");
        assert_eq!(parallel.tick(), LIFECYCLE.lifespan_ticks, "the lifespan is over");
        // Started mid-lifespan, as fast-forward does with the generation on screen.
        for _ in 0..7 {
            resumed.step(&habitat);
        }
        resumed.run_to_end(&habitat);
        assert_eq!(resumed, stepped, "also when it takes over mid-lifespan");
        resumed.run_to_end(&habitat);
        assert_eq!(resumed, stepped, "and running a finished generation changes nothing");
    }

    #[test]
    fn the_refuge_slows_an_evoly_down_only_once_it_is_inside() {
        let habitat = HabitatId::OpenPlain.build();
        let live = |refuge_pace: f32, ticks: u32| {
            let lifecycle = Lifecycle { refuge_pace, ..LIFECYCLE };
            let genomes = vec![walker(0.0, 1.0, 0.0)];
            let mut generation =
                Generation::spawn(genomes, &habitat, lifecycle, &mut Prng::from_seed(1));
            for _ in 0..ticks {
                generation.step(&habitat);
            }
            generation.evolies()[0].clone()
        };
        let arrival = live(1.0, 300).arrival_tick().expect("the runner arrives");
        for refuge_pace in [0.5, 0.0] {
            let slowed = live(refuge_pace, 300);
            assert_eq!(slowed.arrival_tick(), Some(arrival), "{refuge_pace}: it arrives as before");
            assert_eq!(
                live(refuge_pace, arrival).position(),
                live(1.0, arrival).position(),
                "{refuge_pace}: outside the refuge nothing is slowed"
            );
        }
        let (free, half, held) =
            (live(1.0, arrival + 10), live(0.5, arrival + 10), live(0.0, arrival + 10));
        let entry = live(1.0, arrival + 1).position().x;
        assert!((held.position().x - entry).abs() < 1e-3, "at 0 it stays where it came in");
        let (covered, halved) = (free.position().x - entry, half.position().x - entry);
        assert!(covered > 1.0, "at full pace it moves on: {covered}");
        assert!((halved - covered / 2.0).abs() < 1e-2, "at half pace half as far: {halved}");
    }
}
