//! What the setup form takes when a value is typed, and what it refuses.

use domain_experiment::{SEED_SPAN, limits, seed_from_text};
use domain_genetics::LocusCount;
use domain_i18n::{Locale, Msg};

use super::field::{Field, Switch};
use super::form::{Refused, SetupForm};

/// Whether `field` is a percentage: typed with up to two decimals and kept in
/// hundredths of a percent.
pub(crate) const fn is_share(field: Field) -> bool {
    matches!(
        field,
        Field::GrowthChance
            | Field::MutationRate
            | Field::MutationStep
            | Field::DeletionChance
            | Field::TopSpeed
            | Field::RefugeSlow
            | Field::ImpactVitality
            | Field::ImpactErraticism
            | Field::ImpactCommunity
            | Field::ImpactAggression
    )
}

/// Hundredths of a percent as they are written: `500` is "5", `525` is "5.25".
pub(crate) fn written(hundredths: u32) -> String {
    let (whole, part) = (hundredths / 100, hundredths % 100);
    if part == 0 {
        whole.to_string()
    } else if part % 10 == 0 {
        format!("{whole}.{}", part / 10)
    } else {
        format!("{whole}.{part:02}")
    }
}

/// The same with the decimal sign of `locale`: "5,25" where a comma is written.
pub(crate) fn written_in(hundredths: u32, locale: Locale) -> String {
    written(hundredths).replace('.', Msg::DecimalPoint.text(locale))
}

/// A share (`1.0` is 100 %) in hundredths of a percent, rounded.
pub(crate) fn hundredths(share: f32) -> u32 {
    format!("{:.0}", share.clamp(0.0, 100.0) * 10_000.0).parse().unwrap_or(0)
}

/// What a typed percentage stands for, in hundredths: digits, then at most two
/// more behind a point or a comma.
fn share(typed: &str) -> Option<u32> {
    let (whole, part) = typed.split_once(['.', ',']).unwrap_or((typed, ""));
    let digits = |text: &str| text.chars().all(|sign| sign.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(part) {
        return None;
    }
    let behind = match part.len() {
        0 => 0,
        1 => part.parse::<u32>().ok()?.checked_mul(10)?,
        2 => part.parse::<u32>().ok()?,
        _ => return None,
    };
    whole.parse::<u32>().ok()?.checked_mul(100)?.checked_add(behind)
}

/// What a typed whole number stands for.
fn whole(typed: &str) -> Option<u32> {
    let plain = !typed.is_empty() && typed.chars().all(|digit| digit.is_ascii_digit());
    typed.parse::<u32>().ok().filter(|_| plain)
}

impl SetupForm {
    /// The numbers a field takes, smallest and largest - for a percentage in
    /// hundredths of a percent; `None` for a field that is no number.
    pub(crate) fn range(&self, field: Field) -> Option<(u32, u32)> {
        let most_genes = u32::from(LocusCount::MAX.get());
        match field {
            Field::Founders => Some(limits::FOUNDERS),
            Field::Capacity => Some(limits::CAPACITY),
            Field::Brood => Some(limits::BROOD),
            Field::Loci => Some((1, most_genes)),
            // A genome cannot be told to stay shorter than it starts.
            Field::LociLimit => Some((u32::from(self.loci), most_genes)),
            Field::GrowthChance
            | Field::MutationRate
            | Field::DeletionChance
            | Field::RefugeSlow
            | Field::ImpactVitality
            | Field::ImpactErraticism
            | Field::ImpactCommunity
            | Field::ImpactAggression => Some((0, 10_000)),
            Field::Lifespan => Some(limits::LIFESPAN),
            Field::MutationStep => Some((0, 5_000)),
            // A quarter of the standard pace to four times it.
            Field::TopSpeed => Some((2_500, 40_000)),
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
            Field::GrowthChance => Some(self.growth),
            Field::Lifespan => Some(self.lifespan),
            Field::MutationRate => Some(self.rate),
            Field::MutationStep => Some(self.step),
            Field::DeletionChance => Some(self.loss),
            Field::TopSpeed => Some(self.speed),
            Field::RefugeSlow => Some(self.slow),
            Field::ImpactVitality => Some(self.traits[0]),
            Field::ImpactErraticism => Some(self.traits[1]),
            Field::ImpactCommunity => Some(self.traits[2]),
            Field::ImpactAggression => Some(self.traits[3]),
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
            Field::GrowthChance => self.growth = value,
            Field::Lifespan => self.lifespan = value,
            Field::MutationRate => self.rate = value,
            Field::MutationStep => self.step = value,
            Field::DeletionChance => self.loss = value,
            Field::TopSpeed => self.speed = value,
            Field::RefugeSlow => self.slow = value,
            Field::ImpactVitality => self.traits[0] = value,
            Field::ImpactErraticism => self.traits[1] = value,
            Field::ImpactCommunity => self.traits[2] = value,
            Field::ImpactAggression => self.traits[3] = value,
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
        let value = if is_share(field) { share(typed) } else { whole(typed) }.ok_or(refused)?;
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

    /// Whether `switch` is on.
    pub(crate) const fn is_on(&self, switch: Switch) -> bool {
        match switch {
            Switch::Deletion => self.loss_on,
            Switch::RefugeSlow => self.slow_on,
        }
    }

    /// Switches `switch` over. One that is switched on with nothing set starts at a
    /// value that does something: 1 % of the births, half the pace.
    pub(crate) const fn toggle(&mut self, switch: Switch) {
        match switch {
            Switch::Deletion => {
                self.loss_on = !self.loss_on;
                if self.loss_on && self.loss == 0 {
                    self.loss = 100;
                }
            }
            Switch::RefugeSlow => {
                self.slow_on = !self.slow_on;
                if self.slow_on && self.slow == 0 {
                    self.slow = 5_000;
                }
            }
        }
    }

    /// Switches on what has a value and off what has none: after every line was
    /// filled in at once.
    pub(super) const fn settle(&mut self) {
        self.loss_on = self.loss > 0;
        self.slow_on = self.slow > 0;
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;

    use super::super::{Notice, Row, Screen, Shell, UiAction};
    use super::*;

    fn form() -> SetupForm {
        SetupForm::from_config(&ExperimentConfig::default())
    }

    fn setup() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Setup;
        shell
    }

    fn typed(shell: &mut Shell, field: Field, text: &str) {
        shell.apply(UiAction::Edit(field));
        for character in text.chars() {
            shell.apply(UiAction::Type(character));
        }
        shell.apply(UiAction::Confirm);
    }

    #[test]
    fn a_percentage_is_written_with_the_decimals_it_has() {
        for (hundredths_of, text) in
            [(0, "0"), (500, "5"), (520, "5.2"), (525, "5.25"), (5, "0.05")]
        {
            assert_eq!(written(hundredths_of), text, "{hundredths_of} hundredths");
            assert_eq!(share(text), Some(hundredths_of), "'{text}' reads back");
        }
        assert_eq!(hundredths(0.0525), 525, "a share in hundredths of a percent");
        assert_eq!(hundredths(0.1), 1000, "rounded, not cut off");
        assert_eq!(hundredths(-1.0), 0, "never below nothing");
    }

    #[test]
    fn a_percentage_takes_a_whole_number_or_two_decimals() {
        let mut form = form();
        for (text, rate) in [("7", 0.07), ("7.5", 0.075), ("0,25", 0.0025), ("12.", 0.12)] {
            assert_eq!(form.enter(Field::MutationRate, text), Ok(()), "'{text}' is taken");
            let taken = form.config(&[]).reproduction.mutation.rate;
            assert!((taken - rate).abs() < 1e-6, "'{text}' is {rate}, got {taken}");
        }
        let refused = Err(Refused::OutOfRange(0, 10_000));
        for wrong in ["", ".5", "1.234", "1.2.3", "abc", "-1", "100.01", "1 000"] {
            assert_eq!(form.enter(Field::MutationRate, wrong), refused, "'{wrong}' is refused");
        }
        assert!((form.config(&[]).reproduction.mutation.rate - 0.12).abs() < 1e-6, "unchanged");
        assert_eq!(
            form.enter(Field::Founders, "50.5"),
            Err(Refused::OutOfRange(10, 1000)),
            "whole"
        );
        assert_eq!(
            form.enter(Field::MutationStep, "50.01"),
            Err(Refused::OutOfRange(0, 5_000)),
            "50"
        );
        assert_eq!(form.enter(Field::MutationStep, "2.75"), Ok(()), "the step takes decimals too");
        assert_eq!(form.value(Field::MutationStep, Locale::En, &[]), "2.75", "and shows them");
    }

    #[test]
    fn typing_a_percentage_takes_a_point_or_a_comma_and_names_the_range() {
        let mut shell = setup();
        typed(&mut shell, Field::GrowthChance, "0,x7 5");
        assert_eq!(
            shell.form.value(Field::GrowthChance, Locale::En, &[]),
            "0.75",
            "digits and one sign"
        );
        typed(&mut shell, Field::MutationRate, "100.5");
        assert_eq!(
            shell.notice,
            Some(Notice::OutOfRange(Field::MutationRate, 0, 10_000)),
            "refused"
        );
        let told = Notice::OutOfRange(Field::MutationRate, 0, 10_000).text(Locale::En);
        assert_eq!(
            told, "Mutation rate (%): a number from 0 to 100",
            "in percent, not in hundredths"
        );
    }

    #[test]
    fn a_step_moves_a_percentage_by_one_percent_and_keeps_its_decimals() {
        let mut form = form();
        form.enter(Field::MutationRate, "9.25").unwrap();
        form.adjust(Field::MutationRate, super::super::Step::Up, 0);
        assert_eq!(form.value(Field::MutationRate, Locale::En, &[]), "10.25", "one percent more");
        form.adjust(Field::TopSpeed, super::super::Step::Up, 0);
        assert_eq!(form.value(Field::TopSpeed, Locale::En, &[]), "110", "speed in steps of ten");
        for _ in 0..100 {
            form.adjust(Field::TopSpeed, super::super::Step::Up, 0);
        }
        assert!((form.config(&[]).motion.speed - 4.0).abs() < 1e-6, "four times at most");
        for _ in 0..100 {
            form.adjust(Field::TopSpeed, super::super::Step::Down, 0);
        }
        assert!((form.config(&[]).motion.speed - 0.25).abs() < 1e-6, "a quarter at least");
    }

    #[test]
    fn a_switch_shows_its_line_and_only_then_its_value_counts() {
        let mut shell = setup();
        let line = |form: &Shell, name: &str| {
            form.panel()
                .rows
                .iter()
                .any(|row| matches!(row, Row::Stepper { label, .. } if label.as_str() == name))
        };
        let (loss, slow) = ("Chance of losing a gene per birth (%)", "Slower in the refuge by (%)");
        assert!(!line(&shell, loss) && !line(&shell, slow), "off: no line for the value");
        let off = shell.form.config(&[]);
        assert!(off.reproduction.deletion.abs() < f32::EPSILON, "off: no gene is lost");
        assert!((off.motion.refuge_pace - 1.0).abs() < f32::EPSILON, "off: full pace");
        shell.apply(UiAction::Toggle(Switch::Deletion));
        shell.apply(UiAction::Toggle(Switch::RefugeSlow));
        assert!(line(&shell, loss) && line(&shell, slow), "on: the value can be set");
        let on = shell.form.config(&[]);
        assert!((on.reproduction.deletion - 0.01).abs() < 1e-6, "on: starts at 1 %");
        assert!((on.motion.refuge_pace - 0.5).abs() < 1e-6, "on: starts at half the pace");
        typed(&mut shell, Field::DeletionChance, "0.5");
        typed(&mut shell, Field::RefugeSlow, "80");
        let set = shell.form.config(&[]);
        assert!((set.reproduction.deletion - 0.005).abs() < 1e-6, "half a percent");
        assert!((set.motion.refuge_pace - 0.2).abs() < 1e-6, "80 % slower leaves 20 %");
        assert_eq!(SetupForm::from_config(&set).config(&[]), set, "and reads back from the config");
        shell.apply(UiAction::Toggle(Switch::Deletion));
        assert!(!line(&shell, loss), "off again: the line goes");
        assert!(
            shell.form.config(&[]).reproduction.deletion.abs() < f32::EPSILON,
            "and counts no more"
        );
        shell.apply(UiAction::Toggle(Switch::Deletion));
        assert!(
            (shell.form.config(&[]).reproduction.deletion - 0.005).abs() < 1e-6,
            "the value was kept"
        );
    }

    #[test]
    fn a_switch_only_answers_on_the_setup_form() {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.apply(UiAction::Toggle(Switch::Deletion));
        assert!(!shell.form.is_on(Switch::Deletion), "not from the main menu");
    }
}
