//! The new-experiment form: numbers the player steps up and down or types.

use domain_experiment::{AncestryRecord, ExperimentConfig, HabitatChoice, Motion, seed_text};
use domain_genetics::{Burst, Growth, LocusCount, MutationConfig, TraitImpact};
use domain_habitat::HabitatId;
use domain_i18n::{Locale, Msg};
use domain_math::ratio;
use domain_selection::Reproduction;
use infra_persistence::SavedHabitat;

use super::entry::{hundredths, is_share, written_in};
use super::field::{Field, Step, preset_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SetupForm {
    /// Index into the built-in habitats followed by the saved custom ones.
    pub(super) habitat: usize,
    pub(super) seed: u64,
    pub(super) founders: u32,
    pub(super) capacity: u32,
    pub(super) brood: u32,
    pub(super) loci: u8,
    /// The most motor genes a genome may grow to; growth is off while it equals `loci`.
    pub(super) loci_limit: u8,
    /// Chance of a new gene. Like every percentage of the form it is kept in
    /// hundredths of a percent: `525` is 5.25 %.
    pub(super) growth: u32,
    /// Index into [`BURSTS`].
    pub(super) burst: usize,
    pub(super) lifespan: u32,
    /// Mutation rate, in hundredths of a percent.
    pub(super) rate: u32,
    /// Mutation step, in hundredths of a percent.
    pub(super) step: u32,
    pub(super) ancestry: AncestryRecord,
    /// Chance of losing a gene, in hundredths of a percent; it counts while
    /// `loss_on` is set.
    pub(super) loss: u32,
    pub(super) loss_on: bool,
    /// Top speed, in hundredths of a percent of the standard pace.
    pub(super) speed: u32,
    /// How much slower Evolies are in the refuge, in hundredths of a percent; it
    /// counts while `slow_on` is set.
    pub(super) slow: u32,
    pub(super) slow_on: bool,
    /// How much vitality, erraticism, community and aggression count, each in
    /// hundredths of a percent.
    pub(super) traits: [u32; 4],
}

/// The choices for how many genes are gained at once.
pub(super) const BURSTS: [Burst; 4] =
    [Burst::One, Burst::Several(2), Burst::Several(3), Burst::UpTo(3)];

/// Why a typed value was not taken over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Not a number between these two, both included (a percentage: in hundredths).
    OutOfRange(u32, u32),
    /// Not a seed: one to ten letters and digits.
    NoSeed,
}

/// How many genes are gained at once, as the form writes it.
pub(super) fn burst_text(burst: Burst, locale: Locale) -> String {
    match burst {
        Burst::One => 1.to_string(),
        Burst::Several(count) => count.to_string(),
        Burst::UpTo(most) => Msg::GrowthRandom.with(locale, &[&most.to_string()]),
    }
}

/// What is recorded about where an Evoly comes from, as the form writes it.
pub(super) fn ancestry_text(ancestry: AncestryRecord, locale: Locale) -> String {
    let msg = match ancestry {
        AncestryRecord::Off => Msg::AncestryOff,
        AncestryRecord::Note => Msg::AncestryNote,
        AncestryRecord::Tree => Msg::AncestryTree,
    };
    msg.text(locale).to_owned()
}

fn stepped(value: u32, step: Step, by: u32, min: u32, max: u32) -> u32 {
    match step {
        Step::Down => value.saturating_sub(by).max(min),
        Step::Up => value.saturating_add(by).min(max),
    }
}

impl SetupForm {
    /// The form filled from `config`. An experiment without growth shows the standard
    /// 5 % for it: the chance only counts once genomes may grow.
    pub(crate) fn from_config(config: &ExperimentConfig) -> Self {
        let reproduction = &config.reproduction;
        let (loss, slow) =
            (hundredths(reproduction.deletion), hundredths(1.0 - config.motion.refuge_pace));
        let habitat = match &config.habitat {
            HabitatChoice::Preset(id) => {
                HabitatId::ALL.iter().position(|preset| preset == id).unwrap_or(0)
            }
            HabitatChoice::Custom { .. } => 0,
        };
        Self {
            habitat,
            seed: config.seed,
            founders: config.founders,
            capacity: config.reproduction.carrying_capacity.max(config.founders),
            brood: config.reproduction.max_brood,
            loci: config.loci.get(),
            loci_limit: config.reproduction.growth.limit.get().max(config.loci.get()),
            growth: if reproduction.growth.chance > 0.0 {
                hundredths(reproduction.growth.chance)
            } else {
                500
            },
            burst: BURSTS.iter().position(|burst| *burst == reproduction.growth.burst).unwrap_or(0),
            lifespan: config.lifespan_seconds,
            rate: hundredths(reproduction.mutation.rate),
            step: hundredths(reproduction.mutation.step),
            ancestry: config.ancestry,
            loss,
            loss_on: loss > 0,
            speed: hundredths(config.motion.speed),
            slow,
            slow_on: slow > 0,
            traits: [
                config.traits.vitality,
                config.traits.erraticism,
                config.traits.community,
                config.traits.aggression,
            ]
            .map(hundredths),
        }
    }

    /// Chooses habitat number `index` of the built-in ones followed by the `customs`
    /// saved ones. An index beyond them changes nothing.
    pub(crate) const fn pick_habitat(&mut self, index: usize, customs: usize) {
        if index < HabitatId::ALL.len().saturating_add(customs) {
            self.habitat = index;
        }
    }

    /// The habitat chosen right now, as an index into the built-in ones followed by
    /// the saved ones.
    pub(crate) const fn habitat_index(&self) -> usize {
        self.habitat
    }

    /// Steps one field. `customs` is the number of saved custom habitats on offer.
    pub(crate) fn adjust(&mut self, field: Field, step: Step, customs: usize) {
        match field {
            Field::Habitat => {
                let choices = HabitatId::ALL.len().saturating_add(customs);
                let moved = match step {
                    Step::Up => self.habitat.saturating_add(1),
                    Step::Down => {
                        self.habitat.checked_sub(1).unwrap_or_else(|| choices.saturating_sub(1))
                    }
                };
                self.habitat = if moved >= choices { 0 } else { moved };
            }
            Field::Founders
            | Field::Capacity
            | Field::Brood
            | Field::Loci
            | Field::LociLimit
            | Field::GrowthChance
            | Field::Lifespan
            | Field::MutationRate
            | Field::MutationStep
            | Field::DeletionChance
            | Field::TopSpeed
            | Field::RefugeSlow
            | Field::ImpactVitality
            | Field::ImpactErraticism
            | Field::ImpactCommunity
            | Field::ImpactAggression => {
                let by = match field {
                    Field::Founders | Field::Capacity => 10,
                    Field::Lifespan => 5,
                    // Ten percent of the standard pace; one percent of everything else.
                    Field::TopSpeed => 1_000,
                    // The weight of a trait in steps of five percent.
                    _ if Field::IMPACTS.contains(&field) => 500,
                    _ if is_share(field) => 100,
                    _ => 1,
                };
                if let (Some(now), Some((min, max))) = (self.number(field), self.range(field)) {
                    self.set_number(field, stepped(now, step, by, min, max));
                }
            }
            Field::GrowthBurst => {
                let moved = match step {
                    Step::Up => self.burst.saturating_add(1),
                    Step::Down => {
                        self.burst.checked_sub(1).unwrap_or(BURSTS.len().saturating_sub(1))
                    }
                };
                self.burst = if moved >= BURSTS.len() { 0 } else { moved };
            }
            // A seed is typed or rolled.
            Field::Seed => {}
            Field::Ancestry => {
                self.ancestry = match (self.ancestry, step) {
                    (AncestryRecord::Off, Step::Up) | (AncestryRecord::Tree, Step::Down) => {
                        AncestryRecord::Note
                    }
                    (AncestryRecord::Note, Step::Up) | (AncestryRecord::Off, Step::Down) => {
                        AncestryRecord::Tree
                    }
                    (AncestryRecord::Tree, Step::Up) | (AncestryRecord::Note, Step::Down) => {
                        AncestryRecord::Off
                    }
                };
            }
        }
    }

    fn burst(&self) -> Burst {
        BURSTS.get(self.burst).copied().unwrap_or_default()
    }

    /// Growth as set - or none at all while genomes may not get longer than they start.
    fn growth(&self) -> Growth {
        if self.loci_limit > self.loci {
            Growth {
                chance: ratio(self.growth, 10_000),
                limit: LocusCount::new(self.loci_limit),
                burst: self.burst(),
            }
        } else {
            Growth::NONE
        }
    }

    fn choice(&self, customs: &[SavedHabitat]) -> HabitatChoice {
        if let Some(id) = HabitatId::ALL.get(self.habitat) {
            return HabitatChoice::Preset(*id);
        }
        let custom =
            self.habitat.checked_sub(HabitatId::ALL.len()).and_then(|index| customs.get(index));
        custom.map_or(HabitatChoice::Preset(HabitatId::OpenPlain), |saved| HabitatChoice::Custom {
            name: saved.name.clone(),
            habitat: saved.habitat.clone(),
        })
    }

    /// What the form shows for `field`.
    pub(crate) fn value(&self, field: Field, locale: Locale, customs: &[SavedHabitat]) -> String {
        match field {
            Field::Habitat => match self.choice(customs) {
                HabitatChoice::Preset(id) => preset_name(id).text(locale).to_owned(),
                HabitatChoice::Custom { name, .. } => name,
            },
            Field::Seed => seed_text(self.seed),
            Field::Founders => self.founders.to_string(),
            Field::Capacity => self.capacity.to_string(),
            Field::Brood => self.brood.to_string(),
            Field::Loci => self.loci.to_string(),
            Field::LociLimit => self.loci_limit.to_string(),
            Field::GrowthBurst => burst_text(self.burst(), locale),
            Field::Lifespan => self.lifespan.to_string(),
            Field::Ancestry => ancestry_text(self.ancestry, locale),
            // Every percentage, with its decimals.
            _ => self.number(field).map_or_else(String::new, |value| written_in(value, locale)),
        }
    }

    /// The experiment these settings describe.
    pub(crate) fn config(&self, customs: &[SavedHabitat]) -> ExperimentConfig {
        let [vitality, erraticism, community, aggression] =
            self.traits.map(|weight| ratio(weight, 10_000));
        ExperimentConfig {
            seed: self.seed,
            habitat: self.choice(customs),
            founders: self.founders,
            loci: LocusCount::new(self.loci),
            lifespan_seconds: self.lifespan,
            reproduction: Reproduction {
                carrying_capacity: self.capacity,
                max_brood: self.brood,
                mutation: MutationConfig {
                    rate: ratio(self.rate, 10_000),
                    step: ratio(self.step, 10_000),
                },
                growth: self.growth(),
                deletion: if self.loss_on { ratio(self.loss, 10_000) } else { 0.0 },
                erraticism,
            },
            ancestry: self.ancestry,
            motion: Motion {
                speed: ratio(self.speed, 10_000),
                refuge_pace: if self.slow_on { 1.0 - ratio(self.slow, 10_000) } else { 1.0 },
            },
            traits: TraitImpact { vitality, erraticism, community, aggression },
        }
    }
}

#[cfg(test)]
mod tests {
    use infra_persistence::SAVE_FORMAT;

    use super::*;

    fn form() -> SetupForm {
        SetupForm::from_config(&ExperimentConfig::default())
    }

    fn custom(name: &str) -> SavedHabitat {
        SavedHabitat {
            format: SAVE_FORMAT,
            name: name.to_owned(),
            description: String::new(),
            habitat: HabitatId::TheMire.build(),
            mastered: false,
            imported: false,
            item: None,
            created: None,
            updated: None,
        }
    }

    #[test]
    fn the_untouched_form_gives_back_the_default_experiment() {
        assert_eq!(
            form().config(&[]),
            ExperimentConfig::default(),
            "defaults survive the round trip"
        );
    }

    #[test]
    fn every_field_has_a_label_and_a_value() {
        for field in Field::ALL {
            assert!(!field.label().text(Locale::En).is_empty(), "{field:?} label");
            assert!(!form().value(field, Locale::En, &[]).is_empty(), "{field:?} value");
        }
        assert_eq!(
            form().value(Field::Habitat, Locale::De, &[]),
            "Die Mauer",
            "preset names are translated"
        );
    }

    #[test]
    fn numbers_step_within_their_limits() {
        let mut form = form();
        form.adjust(Field::Lifespan, Step::Up, 0);
        assert_eq!(form.config(&[]).lifespan_seconds, 25, "steps of five seconds");
        for _ in 0..100 {
            form.adjust(Field::Lifespan, Step::Down, 0);
            form.adjust(Field::Brood, Step::Up, 0);
            form.adjust(Field::Loci, Step::Up, 0);
        }
        let config = form.config(&[]);
        assert_eq!(config.lifespan_seconds, 5, "lower limit");
        assert_eq!(config.reproduction.max_brood, 8, "upper limit");
        assert_eq!(config.loci, LocusCount::MAX, "a hundred loci at most");
        form.adjust(Field::Seed, Step::Up, 0);
        assert_eq!(form.config(&[]).seed, config.seed, "a seed is typed or rolled, not stepped");
    }

    #[test]
    fn founders_and_capacity_keep_each_other_in_line() {
        let mut form = form();
        form.adjust(Field::Founders, Step::Up, 0);
        let config = form.config(&[]);
        assert_eq!(
            (config.founders, config.reproduction.carrying_capacity),
            (110, 110),
            "capacity follows up"
        );
        form.adjust(Field::Capacity, Step::Down, 0);
        form.adjust(Field::Capacity, Step::Down, 0);
        let lowered = form.config(&[]);
        assert_eq!(
            (lowered.founders, lowered.reproduction.carrying_capacity),
            (90, 90),
            "founders follow down"
        );
        form.adjust(Field::Capacity, Step::Up, 0);
        assert_eq!(form.config(&[]).founders, 90, "raising the capacity leaves the founders alone");
    }

    #[test]
    fn mutation_is_set_in_whole_percent() {
        let mut form = form();
        form.adjust(Field::MutationRate, Step::Up, 0);
        form.adjust(Field::MutationStep, Step::Down, 0);
        let mutation = form.config(&[]).reproduction.mutation;
        assert!((mutation.rate - 0.11).abs() < 1e-6, "11 %: {}", mutation.rate);
        assert!((mutation.step - 0.04).abs() < 1e-6, "4 %: {}", mutation.step);
    }

    #[test]
    fn the_habitat_cycles_through_presets_and_custom_habitats() {
        let customs = [custom("My Bog")];
        let mut form = form();
        let mut seen = Vec::new();
        for _ in 0..13 {
            seen.push(form.value(Field::Habitat, Locale::En, &customs));
            form.adjust(Field::Habitat, Step::Up, customs.len());
        }
        assert_eq!(
            seen,
            [
                "The Wall",
                "Chicane",
                "The Island",
                "The Maze",
                "Tar Fields",
                "The Gauntlet",
                "The Labyrinth",
                "The Warren",
                "The Catacombs",
                "The Minotaur",
                "My Bog",
                "Open Plain",
                "The Mire"
            ],
            "presets, then custom, wrapping"
        );
        form.adjust(Field::Habitat, Step::Down, customs.len());
        form.adjust(Field::Habitat, Step::Down, customs.len());
        form.adjust(Field::Habitat, Step::Down, customs.len());
        assert_eq!(
            form.value(Field::Habitat, Locale::En, &customs),
            "My Bog",
            "and backwards past the start"
        );
        assert_eq!(
            form.config(&customs).habitat.build(),
            HabitatId::TheMire.build(),
            "the saved geometry is used"
        );
    }

    #[test]
    fn a_custom_habitat_that_disappeared_falls_back_to_the_open_plain() {
        let customs = [custom("My Bog")];
        let mut form = form();
        form.pick_habitat(HabitatId::ALL.len(), 1);
        assert_eq!(
            form.config(&[]).habitat,
            HabitatChoice::Preset(HabitatId::OpenPlain),
            "never a dangling index"
        );
        assert_eq!(form.config(&customs).habitat.name(), "My Bog", "while it exists it is used");
    }

    #[test]
    fn genomes_grow_only_when_the_limit_is_above_the_start() {
        let mut form = form();
        assert_eq!(form.value(Field::LociLimit, Locale::En, &[]), "4", "starts at the start count");
        form.adjust(Field::GrowthChance, Step::Up, 0);
        assert_eq!(form.config(&[]).reproduction.growth, Growth::NONE, "no room, no growth");
        form.adjust(Field::LociLimit, Step::Down, 0);
        assert_eq!(form.value(Field::LociLimit, Locale::En, &[]), "4", "never below the start");
        for _ in 0..3 {
            form.adjust(Field::LociLimit, Step::Up, 0);
        }
        assert_eq!(
            form.config(&[]).reproduction.growth,
            Growth { chance: 0.06, limit: LocusCount::new(7), burst: Burst::One },
            "limit 7, six percent, one gene at a time"
        );
        for _ in 0..120 {
            form.adjust(Field::LociLimit, Step::Up, 0);
        }
        assert_eq!(form.value(Field::LociLimit, Locale::En, &[]), "100", "a hundred is the most");
    }

    #[test]
    fn raising_the_start_count_takes_the_limit_along() {
        let mut form = form();
        for _ in 0..3 {
            form.adjust(Field::Loci, Step::Up, 0);
        }
        assert_eq!(form.value(Field::Loci, Locale::En, &[]), "7", "seven genes at start");
        assert_eq!(form.value(Field::LociLimit, Locale::En, &[]), "7", "the limit follows");
        form.adjust(Field::Loci, Step::Down, 0);
        assert_eq!(
            form.value(Field::LociLimit, Locale::En, &[]),
            "7",
            "but does not come back down"
        );
        assert_eq!(form.config(&[]).loci, LocusCount::new(6), "start");
        assert_eq!(form.config(&[]).reproduction.growth.limit, LocusCount::new(7), "limit");
    }

    #[test]
    fn the_burst_cycles_through_one_two_three_and_random() {
        let mut form = form();
        form.adjust(Field::LociLimit, Step::Up, 0);
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.push((
                form.value(Field::GrowthBurst, Locale::En, &[]),
                form.config(&[]).reproduction.growth.burst,
            ));
            form.adjust(Field::GrowthBurst, Step::Up, 0);
        }
        assert_eq!(
            seen,
            [
                ("1".to_owned(), Burst::One),
                ("2".to_owned(), Burst::Several(2)),
                ("3".to_owned(), Burst::Several(3)),
                ("random, 1 to 3".to_owned(), Burst::UpTo(3)),
                ("1".to_owned(), Burst::One),
            ],
            "and round again"
        );
        form.adjust(Field::GrowthBurst, Step::Down, 0);
        form.adjust(Field::GrowthBurst, Step::Down, 0);
        assert_eq!(
            form.value(Field::GrowthBurst, Locale::De, &[]),
            "zufällig, 1 bis 3",
            "backwards from one is the random choice, in German"
        );
        for _ in 0..200 {
            form.adjust(Field::GrowthChance, Step::Down, 0);
        }
        assert_eq!(form.value(Field::GrowthChance, Locale::En, &[]), "0", "the chance stops at 0");
        for _ in 0..200 {
            form.adjust(Field::GrowthChance, Step::Up, 0);
        }
        assert_eq!(form.value(Field::GrowthChance, Locale::En, &[]), "100", "and at 100");
    }

    #[test]
    fn ancestry_cycles_through_off_note_and_tree() {
        let mut form = form();
        let mut seen = Vec::new();
        for _ in 0..3 {
            seen.push(form.value(Field::Ancestry, Locale::En, &[]));
            form.adjust(Field::Ancestry, Step::Up, 0);
        }
        assert_eq!(seen, ["note per Evoly", "family tree (larger saves)", "off"], "upwards");
        assert_eq!(form.config(&[]).ancestry, AncestryRecord::Note, "and round to the note again");
        form.adjust(Field::Ancestry, Step::Down, 0);
        assert_eq!(form.config(&[]).ancestry, AncestryRecord::Off, "downwards");
        form.adjust(Field::Ancestry, Step::Down, 0);
        assert_eq!(form.config(&[]).ancestry, AncestryRecord::Tree, "the tree");
        form.adjust(Field::Ancestry, Step::Down, 0);
        assert_eq!(form.value(Field::Ancestry, Locale::De, &[]), "Notiz je Evoly", "in German");
    }
}
