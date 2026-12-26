//! The settings of a running experiment, to read: every line of the setup form with
//! the value the experiment was started with.

use domain_experiment::{ExperimentConfig, HabitatChoice, seed_text};
use domain_i18n::{Locale, Msg};

use super::entry::{hundredths, written};
use super::field::{Field, preset_name};
use super::form::{ancestry_text, burst_text};
use super::rows::GROUPS;
use super::{Copied, Row, Screen, Shell, UiAction};

/// A share (`1.0` is 100 %) in percent, with the decimals it has - two at most.
fn percent(share: f32) -> String {
    written(hundredths(share))
}

/// What `config` holds for `field`, written as the setup form writes it.
pub(crate) fn value(config: &ExperimentConfig, field: Field, locale: Locale) -> String {
    let reproduction = &config.reproduction;
    let growth = reproduction.growth;
    match field {
        Field::Habitat => match &config.habitat {
            HabitatChoice::Preset(id) => preset_name(*id).text(locale).to_owned(),
            HabitatChoice::Custom { name, .. } => name.clone(),
        },
        Field::Seed => seed_text(config.seed),
        Field::Founders => config.founders.to_string(),
        Field::Capacity => reproduction.carrying_capacity.to_string(),
        Field::Brood => reproduction.max_brood.to_string(),
        Field::Loci => config.loci.get().to_string(),
        // Without growth a genome stays as long as it starts.
        Field::LociLimit => growth.limit.get().max(config.loci.get()).to_string(),
        Field::GrowthChance => percent(growth.chance),
        Field::GrowthBurst => burst_text(growth.burst, locale),
        Field::Lifespan => config.lifespan_seconds.to_string(),
        Field::MutationRate => percent(reproduction.mutation.rate),
        Field::MutationStep => percent(reproduction.mutation.step),
        Field::Ancestry => ancestry_text(config.ancestry, locale),
        Field::DeletionChance => percent(reproduction.deletion),
        Field::TopSpeed => percent(config.motion.speed),
        Field::RefugeSlow => percent(1.0 - config.motion.refuge_pace),
        Field::ImpactVitality => percent(config.traits.vitality),
        Field::ImpactErraticism => percent(config.traits.erraticism),
        Field::ImpactCommunity => percent(config.traits.community),
        Field::ImpactAggression => percent(config.traits.aggression),
    }
}

impl Shell {
    /// What the running experiment was started with, line by line as the setup form
    /// has it - to read, not to change.
    pub(super) fn experiment_settings(&self) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(Msg::ExperimentSettings)),
            Row::Text(self.label(Msg::ExperimentSettingsNote)),
        ];
        if let Some(config) = &self.running {
            let fact =
                |field: &Field| (self.label(field.label()), value(config, *field, self.locale));
            rows.push(Row::Facts(vec![fact(&Field::Habitat)]));
            for (heading, fields) in GROUPS {
                rows.push(Row::Group(self.label(heading)));
                rows.push(Row::Facts(fields.iter().map(fact).collect()));
            }
        }
        rows.extend(self.history_rows());
        if self.running.is_some() {
            let changes = [
                (Msg::ChangeHabitat, Screen::HabitatChange),
                (Msg::ChangeSettings, Screen::Retune),
                (Msg::FoundersPickTitle, Screen::Refound),
            ];
            rows.extend(
                changes
                    .into_iter()
                    .filter(|(_, screen)| self.reaches(*screen))
                    .map(|(label, screen)| self.button(label, UiAction::Open(screen))),
            );
            rows.push(self.button(Msg::CopySeed, UiAction::Copy(Copied::Seed)));
            rows.push(self.button(Msg::CopySettings, UiAction::Copy(Copied::Settings)));
        }
        rows.push(self.back());
        rows
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::Motion;
    use domain_genetics::{Burst, Growth, LocusCount, MutationConfig, TraitImpact};
    use domain_habitat::HabitatId;
    use domain_selection::Reproduction;

    use super::*;

    #[test]
    fn every_setting_is_written_as_it_was_chosen() {
        let config = ExperimentConfig {
            seed: 36,
            habitat: HabitatId::Chicane.into(),
            founders: 40,
            loci: LocusCount::new(6),
            lifespan_seconds: 25,
            reproduction: Reproduction {
                carrying_capacity: 300,
                max_brood: 3,
                mutation: MutationConfig { rate: 0.12, step: 0.0725 },
                growth: Growth { chance: 0.03, limit: LocusCount::new(40), burst: Burst::UpTo(3) },
                deletion: 0.005,
                erraticism: 0.3,
            },
            traits: TraitImpact {
                vitality: 0.8,
                erraticism: 0.3,
                community: 0.055,
                aggression: 0.0,
            },
            motion: Motion { speed: 2.5, refuge_pace: 0.4 },
            ..ExperimentConfig::default()
        };
        let read = |field| value(&config, field, Locale::En);
        assert_eq!(read(Field::Habitat), "Chicane", "the habitat by its name");
        assert_eq!(read(Field::Seed), "0000000010", "the seed as it is typed");
        assert_eq!(read(Field::Founders), "40", "founders");
        assert_eq!(read(Field::Capacity), "300", "capacity");
        assert_eq!(read(Field::Brood), "3", "brood");
        assert_eq!(read(Field::Loci), "6", "genes at the start");
        assert_eq!(read(Field::LociLimit), "40", "genes at most");
        assert_eq!(read(Field::GrowthChance), "3", "in percent");
        assert_eq!(read(Field::GrowthBurst), "random, 1 to 3", "how many at once");
        assert_eq!(read(Field::Lifespan), "25", "seconds");
        assert_eq!(read(Field::MutationRate), "12", "in percent");
        assert_eq!(read(Field::MutationStep), "7.25", "with its decimals");
        assert_eq!(read(Field::DeletionChance), "0.5", "half a percent");
        assert_eq!(read(Field::TopSpeed), "250", "of the standard pace");
        assert_eq!(read(Field::RefugeSlow), "60", "what is given up, not what is left");
        assert_eq!(read(Field::ImpactVitality), "80", "how much vitality counts");
        assert_eq!(read(Field::ImpactErraticism), "30", "erraticism");
        assert_eq!(read(Field::ImpactCommunity), "5.5", "community");
        assert_eq!(read(Field::ImpactAggression), "0", "aggression: off");
        for field in Field::ALL {
            assert!(!read(field).is_empty(), "{field:?} has a value");
        }
    }

    #[test]
    fn without_growth_the_limit_is_the_length_at_the_start() {
        let config = ExperimentConfig { loci: LocusCount::new(9), ..ExperimentConfig::default() };
        assert_eq!(config.reproduction.growth, Growth::NONE, "the default grows nothing");
        assert_eq!(value(&config, Field::LociLimit, Locale::En), "9", "never shorter than it is");
    }

    #[test]
    fn a_custom_habitat_goes_by_its_own_name() {
        let habitat =
            HabitatChoice::Custom { name: "Bog".to_owned(), habitat: HabitatId::TheMire.build() };
        let config = ExperimentConfig { habitat, ..ExperimentConfig::default() };
        assert_eq!(value(&config, Field::Habitat, Locale::De), "Bog", "not translated");
    }
}
