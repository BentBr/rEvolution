//! What the setup form takes when a value is typed, and what it refuses.

use domain_experiment::{SEED_SPAN, seed_from_text};
use domain_genetics::LocusCount;

use super::field::Field;
use super::form::{Refused, SetupForm};

impl SetupForm {
    /// The whole numbers a field takes, smallest and largest; `None` for a field that
    /// is no number.
    pub(crate) fn range(&self, field: Field) -> Option<(u32, u32)> {
        let most_genes = u32::from(LocusCount::MAX.get());
        match field {
            Field::Founders => Some((10, 1000)),
            Field::Capacity => Some((10, 2000)),
            Field::Brood => Some((1, 8)),
            Field::Loci => Some((1, most_genes)),
            // A genome cannot be told to stay shorter than it starts.
            Field::LociLimit => Some((u32::from(self.loci), most_genes)),
            Field::GrowthChance | Field::MutationRate => Some((0, 100)),
            Field::Lifespan => Some((5, 120)),
            Field::MutationStep => Some((0, 50)),
            Field::Habitat | Field::Seed | Field::GrowthBurst | Field::Ancestry => None,
        }
    }

    /// Whether the value of `field` can be typed: the numbers and the seed.
    pub(crate) fn is_typed(&self, field: Field) -> bool {
        field == Field::Seed || self.range(field).is_some()
    }

    pub(super) fn number(&self, field: Field) -> Option<u32> {
        match field {
            Field::Founders => Some(self.founders),
            Field::Capacity => Some(self.capacity),
            Field::Brood => Some(self.brood),
            Field::Loci => Some(u32::from(self.loci)),
            Field::LociLimit => Some(u32::from(self.loci_limit)),
            Field::GrowthChance => Some(self.growth_percent),
            Field::Lifespan => Some(self.lifespan),
            Field::MutationRate => Some(self.rate_percent),
            Field::MutationStep => Some(self.step_percent),
            Field::Habitat | Field::Seed | Field::GrowthBurst | Field::Ancestry => None,
        }
    }

    /// Sets a number that lies within the range of its field, and whatever follows
    /// from it.
    pub(super) fn set_number(&mut self, field: Field, value: u32) {
        let genes = |fallback: u8| u8::try_from(value).unwrap_or(fallback);
        match field {
            Field::Founders => {
                self.founders = value;
                // The population can never exceed the carrying capacity, founders included.
                self.capacity = self.capacity.max(value);
            }
            Field::Capacity => {
                self.capacity = value;
                self.founders = self.founders.min(value);
            }
            Field::Brood => self.brood = value,
            Field::Loci => {
                self.loci = genes(self.loci);
                // A genome cannot start longer than it may ever get.
                self.loci_limit = self.loci_limit.max(self.loci);
            }
            Field::LociLimit => self.loci_limit = genes(self.loci_limit),
            Field::GrowthChance => self.growth_percent = value,
            Field::Lifespan => self.lifespan = value,
            Field::MutationRate => self.rate_percent = value,
            Field::MutationStep => self.step_percent = value,
            Field::Habitat | Field::Seed | Field::GrowthBurst | Field::Ancestry => {}
        }
    }

    /// Takes over what was typed for `field` - or says why not, and changes nothing.
    pub(crate) fn enter(&mut self, field: Field, typed: &str) -> Result<(), Refused> {
        let typed = typed.trim();
        if field == Field::Seed {
            self.seed = seed_from_text(typed).ok_or(Refused::NoSeed)?;
            return Ok(());
        }
        let Some((min, max)) = self.range(field) else { return Ok(()) };
        let refused = Refused::OutOfRange(min, max);
        let plain = !typed.is_empty() && typed.chars().all(|digit| digit.is_ascii_digit());
        let value = typed.parse::<u32>().ok().filter(|_| plain).ok_or(refused)?;
        if !(min..=max).contains(&value) {
            return Err(refused);
        }
        self.set_number(field, value);
        Ok(())
    }

    /// Gives the form a seed of its own: `raw` is any number, the seed is what ten
    /// characters can write of it.
    pub(crate) fn reseed(&mut self, raw: u64) {
        self.seed = raw.checked_rem(SEED_SPAN).unwrap_or(0);
    }
}
