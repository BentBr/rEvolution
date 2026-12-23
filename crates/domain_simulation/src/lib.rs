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
use serde::{Deserialize, Serialize};

/// How much of its pace a maximally vigorous Evoly gives up: strength is heavy.
const VIGOR_DRAG: f32 = 0.5;

/// The fixed rules of one lifespan.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lifecycle {
    /// Length of the generation in ticks. At the last tick the cull happens.
    pub lifespan_ticks: u32,
    /// Distance covered per tick at full thrust on one axis, in habitat units.
    pub stride: f32,
}

/// One living individual: its inherited genome plus this lifespan's state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evoly {
    genome: Genome,
    position: Vec2,
    arrival_tick: Option<u32>,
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

    /// What this Evoly does at `tick`: which gene it expresses and how that moves it.
    #[must_use]
    pub fn action(&self, tick: u32, lifecycle: Lifecycle, habitat: &Habitat) -> Action {
        let phase = ratio(tick, lifecycle.lifespan_ticks);
        let gene_index = self.genome.gene_index_at(phase);
        let thrust = self.genome.motor().get(gene_index).map_or(Vec2::ZERO, |gene| gene.thrust());
        let impeded = habitat.impedes(self.position);
        let drag = self.genome.temperament().vigor.get().mul_add(-VIGOR_DRAG, 1.0);
        Action {
            gene_index,
            thrust,
            pace: lifecycle.stride * drag * habitat.pace_factor(self.position),
            impeded,
        }
    }

    fn live_one_tick(&mut self, tick: u32, lifecycle: Lifecycle, habitat: &Habitat) {
        let action = self.action(tick, lifecycle, habitat);
        self.position = habitat.travel(self.position, action.thrust.scaled(action.pace));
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
    /// Evolies outside the refuge at the cull.
    pub perished: u32,
    /// Evolies eaten during the lifespan. Always 0 until predation lands (see roadmap M3).
    pub eaten: u32,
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
            .map(|genome| Evoly { genome, position: habitat.spawn_point(prng), arrival_tick: None })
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

    /// Fast-forwards to the end of the lifespan.
    pub fn run_to_end(&mut self, habitat: &Habitat) {
        while !self.is_finished() {
            self.step(habitat);
        }
    }

    /// The cull: everyone outside the refuge dies. Call once the lifespan is over;
    /// calling early culls at the current tick.
    #[must_use]
    pub fn conclude(self) -> Verdict {
        let population = count(self.evolies.len());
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
        let perished = population.saturating_sub(count(survivors.len()));
        Verdict { survivors, perished, eaten: 0 }
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::{Allele, MotorGene, Temperament};
    use domain_habitat::HabitatId;

    use super::*;

    const LIFECYCLE: Lifecycle = Lifecycle { lifespan_ticks: 300, stride: 6.0 };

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
}
