//! The new-experiment form: whole numbers the player steps up and down.

use domain_experiment::{AncestryRecord, ExperimentConfig, HabitatChoice};
use domain_genetics::{Burst, Growth, LocusCount, MutationConfig};
use domain_habitat::HabitatId;
use domain_i18n::{Locale, Msg};
use domain_math::ratio;
use domain_selection::Reproduction;
use infra_persistence::SavedHabitat;

/// One line of the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Habitat,
    Seed,
    Founders,
    Capacity,
    Brood,
    Loci,
    LociLimit,
    GrowthChance,
    GrowthBurst,
    Lifespan,
    MutationRate,
    MutationStep,
    Ancestry,
}

impl Field {
    pub(crate) const ALL: [Self; 13] = [
        Self::Habitat,
        Self::Seed,
        Self::Founders,
        Self::Capacity,
        Self::Brood,
        Self::Loci,
        Self::LociLimit,
        Self::GrowthChance,
        Self::GrowthBurst,
        Self::Lifespan,
        Self::MutationRate,
        Self::MutationStep,
        Self::Ancestry,
    ];

    pub(crate) const fn label(self) -> Msg {
        match self {
            Self::Habitat => Msg::FieldHabitat,
            Self::Seed => Msg::FieldSeed,
            Self::Founders => Msg::FieldFounders,
            Self::Capacity => Msg::FieldCapacity,
            Self::Brood => Msg::FieldBrood,
            Self::Loci => Msg::FieldLoci,
            Self::LociLimit => Msg::FieldLociLimit,
            Self::GrowthChance => Msg::FieldGrowthChance,
            Self::GrowthBurst => Msg::FieldGrowthBurst,
            Self::Lifespan => Msg::FieldLifespan,
            Self::MutationRate => Msg::FieldMutationRate,
            Self::MutationStep => Msg::FieldMutationStep,
            Self::Ancestry => Msg::FieldAncestry,
        }
    }
}

impl Field {
    /// What the tooltip of this line explains.
    pub(crate) const fn hint(self) -> Msg {
        match self {
            Self::Habitat => Msg::HintHabitat,
            Self::Seed => Msg::HintSeed,
            Self::Founders => Msg::HintFounders,
            Self::Capacity => Msg::HintCapacity,
            Self::Brood => Msg::HintBrood,
            Self::Loci => Msg::HintLoci,
            Self::LociLimit => Msg::HintLociLimit,
            Self::GrowthChance => Msg::HintGrowthChance,
            Self::GrowthBurst => Msg::HintGrowthBurst,
            Self::Lifespan => Msg::HintLifespan,
            Self::MutationRate => Msg::HintMutationRate,
            Self::MutationStep => Msg::HintMutationStep,
            Self::Ancestry => Msg::HintAncestry,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Down,
    Up,
}

/// The translated name of a built-in habitat.
pub(super) const fn preset_name(id: HabitatId) -> Msg {
    match id {
        HabitatId::OpenPlain => Msg::HabitatOpenPlain,
        HabitatId::TheMire => Msg::HabitatTheMire,
        HabitatId::TheWall => Msg::HabitatTheWall,
        HabitatId::Chicane => Msg::HabitatChicane,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SetupForm {
    /// Index into the built-in habitats followed by the saved custom ones.
    habitat: usize,
    seed: u64,
    founders: u32,
    capacity: u32,
    brood: u32,
    loci: u8,
    /// The most motor genes a genome may grow to; growth is off while it equals `loci`.
    loci_limit: u8,
    growth_percent: u32,
    /// Index into [`BURSTS`].
    burst: usize,
    lifespan: u32,
    rate_percent: u32,
    step_percent: u32,
    ancestry: AncestryRecord,
}

/// The choices for how many genes are gained at once.
const BURSTS: [Burst; 4] = [Burst::One, Burst::Several(2), Burst::Several(3), Burst::UpTo(3)];

fn stepped(value: u32, step: Step, by: u32, min: u32, max: u32) -> u32 {
    match step {
        Step::Down => value.saturating_sub(by).max(min),
        Step::Up => value.saturating_add(by).min(max),
    }
}

impl SetupForm {
    /// The form filled from `config`. Mutation starts at the standard 10 % / 5 %:
    /// the form works in whole percent and does not read fractions back.
    pub(crate) fn from_config(config: &ExperimentConfig) -> Self {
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
            growth_percent: 5,
            burst: 0,
            lifespan: config.lifespan_seconds,
            rate_percent: 10,
            step_percent: 5,
            ancestry: config.ancestry,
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
            Field::Seed => {
                self.seed = match step {
                    Step::Down => self.seed.saturating_sub(1),
                    Step::Up => self.seed.saturating_add(1),
                };
            }
            Field::Founders => {
                self.founders = stepped(self.founders, step, 10, 10, 1000);
                // The population can never exceed the carrying capacity, founders included.
                self.capacity = self.capacity.max(self.founders);
            }
            Field::Capacity => {
                self.capacity = stepped(self.capacity, step, 10, 10, 2000);
                self.founders = self.founders.min(self.capacity);
            }
            Field::Brood => self.brood = stepped(self.brood, step, 1, 1, 8),
            Field::Loci => {
                let loci =
                    stepped(u32::from(self.loci), step, 1, 1, u32::from(LocusCount::MAX.get()));
                self.loci = u8::try_from(loci).unwrap_or(self.loci);
                // A genome cannot start longer than it may ever get.
                self.loci_limit = self.loci_limit.max(self.loci);
            }
            Field::LociLimit => {
                let most = u32::from(LocusCount::MAX.get());
                let limit =
                    stepped(u32::from(self.loci_limit), step, 1, u32::from(self.loci), most);
                self.loci_limit = u8::try_from(limit).unwrap_or(self.loci_limit);
            }
            Field::GrowthChance => {
                self.growth_percent = stepped(self.growth_percent, step, 1, 0, 100);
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
            Field::Lifespan => self.lifespan = stepped(self.lifespan, step, 5, 5, 120),
            Field::MutationRate => self.rate_percent = stepped(self.rate_percent, step, 1, 0, 100),
            Field::MutationStep => self.step_percent = stepped(self.step_percent, step, 1, 0, 50),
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
                chance: ratio(self.growth_percent, 100),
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
            Field::Seed => self.seed.to_string(),
            Field::Founders => self.founders.to_string(),
            Field::Capacity => self.capacity.to_string(),
            Field::Brood => self.brood.to_string(),
            Field::Loci => self.loci.to_string(),
            Field::LociLimit => self.loci_limit.to_string(),
            Field::GrowthChance => self.growth_percent.to_string(),
            Field::GrowthBurst => match self.burst() {
                Burst::One => 1.to_string(),
                Burst::Several(count) => count.to_string(),
                Burst::UpTo(most) => Msg::GrowthRandom.with(locale, &[&most.to_string()]),
            },
            Field::Lifespan => self.lifespan.to_string(),
            Field::MutationRate => self.rate_percent.to_string(),
            Field::MutationStep => self.step_percent.to_string(),
            Field::Ancestry => match self.ancestry {
                AncestryRecord::Off => Msg::AncestryOff.text(locale).to_owned(),
                AncestryRecord::Note => Msg::AncestryNote.text(locale).to_owned(),
                AncestryRecord::Tree => Msg::AncestryTree.text(locale).to_owned(),
            },
        }
    }

    /// The experiment these settings describe.
    pub(crate) fn config(&self, customs: &[SavedHabitat]) -> ExperimentConfig {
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
                    rate: ratio(self.rate_percent, 100),
                    step: ratio(self.step_percent, 100),
                },
                growth: self.growth(),
            },
            ancestry: self.ancestry,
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
            habitat: HabitatId::TheMire.build(),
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
            form.adjust(Field::Seed, Step::Down, 0);
        }
        let config = form.config(&[]);
        assert_eq!(config.lifespan_seconds, 5, "lower limit");
        assert_eq!(config.reproduction.max_brood, 8, "upper limit");
        assert_eq!(config.loci, LocusCount::MAX, "sixteen loci at most");
        assert_eq!(config.seed, 0, "the seed stops at zero");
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
        for _ in 0..5 {
            seen.push(form.value(Field::Habitat, Locale::En, &customs));
            form.adjust(Field::Habitat, Step::Up, customs.len());
        }
        assert_eq!(
            seen,
            ["The Wall", "Chicane", "My Bog", "Open Plain", "The Mire"],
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
        form.adjust(Field::Habitat, Step::Up, 1);
        form.adjust(Field::Habitat, Step::Up, 1);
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
        for _ in 0..20 {
            form.adjust(Field::LociLimit, Step::Up, 0);
        }
        assert_eq!(form.value(Field::LociLimit, Locale::En, &[]), "16", "sixteen is the most");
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
