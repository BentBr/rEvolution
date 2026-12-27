//! Typing a value into the setup form instead of stepping to it.

use domain_habitat::HabitatId;
use domain_i18n::{Locale, Msg};

use super::code::BadCode;
use super::entry::is_share;
use super::form::Refused;
use super::{Copied, Effect, Field, Notice, Row, Screen, Shell, UiAction, code};

/// The longest number the form takes: its largest value has four digits.
const MAX_DIGITS: usize = 4;
/// The longest percentage: "100.00".
const MAX_SHARE: usize = 6;
/// The longest settings code taken: far more than one with a long habitat name has.
const MAX_CODE: usize = 400;

/// A value of the setup form that is being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Editing {
    /// The line of the form - or `None`: the settings code, every line at once.
    pub(crate) field: Option<Field>,
    pub(crate) text: String,
    /// Still the value the field had: the first character typed replaces it.
    fresh: bool,
    /// It was not taken as it stands: marked until it is typed on.
    pub(crate) refused: bool,
}

impl Editing {
    const fn room(&self) -> usize {
        match self.field {
            None => MAX_CODE,
            Some(Field::Seed) => domain_experiment::SEED_LENGTH,
            Some(field) if is_share(field) => MAX_SHARE,
            Some(_) => MAX_DIGITS,
        }
    }

    /// The character as this field takes it, if it takes it at all: digits for a
    /// number - with a point or a comma for a percentage, written as the decimal sign
    /// of the language -, letters and digits for a seed.
    fn accepted(&self, character: char, locale: Locale) -> Option<char> {
        match self.field {
            // Base64 tells capitals from small letters.
            None => (character.is_ascii_alphanumeric() || "+/=".contains(character))
                .then_some(character),
            Some(Field::Seed) => {
                character.is_ascii_alphanumeric().then(|| character.to_ascii_uppercase())
            }
            Some(field) if is_share(field) => {
                if ".,".contains(character) {
                    Msg::DecimalPoint.text(locale).chars().next()
                } else {
                    character.is_ascii_digit().then_some(character)
                }
            }
            Some(_) => character.is_ascii_digit().then_some(character),
        }
    }
}

impl Shell {
    /// Whether key presses are text right now: for a name, or for a value of the form.
    pub(crate) const fn is_typing(&self) -> bool {
        self.names() || self.editing.is_some()
    }

    /// Whether a name is being asked for.
    pub(super) const fn names(&self) -> bool {
        matches!(self.screen, Screen::SaveDialog | Screen::HabitatNameDialog)
    }

    /// Starts typing the value of `field`, if it is one that can be typed.
    pub(super) fn edit(&mut self, field: Field) {
        if self.forms() && self.form.is_typed(field) {
            let text = self.form.value(field, self.locale, &self.customs);
            self.editing = Some(Editing { field: Some(field), text, fresh: true, refused: false });
        }
    }

    /// Starts typing - or rather pasting - a settings code.
    pub(super) fn edit_code(&mut self) {
        if self.screen == Screen::Setup {
            let text = String::new();
            self.editing = Some(Editing { field: None, text, fresh: false, refused: false });
        }
    }

    /// Takes over a settings code; an empty one is nothing to take over.
    fn take_code(&mut self, typed: &str) -> Result<(), Notice> {
        if typed.trim().is_empty() {
            return Ok(());
        }
        self.form = code::form(typed, &self.customs).map_err(|bad| match bad {
            BadCode::Unreadable => Notice::CodeInvalid,
            BadCode::Habitat(name) => Notice::CodeHabitat(name),
        })?;
        Ok(())
    }

    /// What is done on the setup form and with the settings of an experiment.
    pub(super) fn setup_action(&mut self, action: UiAction) -> Vec<Effect> {
        match action {
            // Only where the form is on screen: a page that is read changes nothing.
            UiAction::Adjust(..) if !self.forms() => Vec::new(),
            UiAction::Adjust(field, step) => {
                // The habitats that are still locked are passed over.
                let choices = HabitatId::ALL.len().saturating_add(self.customs.len());
                for _ in 0..choices.max(1) {
                    self.form.adjust(field, step, self.customs.len());
                    if field != Field::Habitat || self.habitat_open(self.form.habitat_index()) {
                        break;
                    }
                }
                Vec::new()
            }
            UiAction::Edit(field) => {
                self.edit(field);
                Vec::new()
            }
            UiAction::EditCode => {
                self.edit_code();
                Vec::new()
            }
            UiAction::Describe => {
                self.describing = self.screen == Screen::HabitatNameDialog;
                Vec::new()
            }
            UiAction::NameIt => {
                self.describing = false;
                Vec::new()
            }
            UiAction::Reseed if self.screen == Screen::Setup => vec![Effect::NewSeed],
            UiAction::Toggle(switch) => {
                if self.forms() {
                    self.form.toggle(switch);
                }
                Vec::new()
            }
            UiAction::Copy(what) => self.running.as_ref().map_or_else(Vec::new, |config| {
                self.notice = Some(Notice::Copied);
                vec![Effect::Copy(match what {
                    Copied::Seed => domain_experiment::seed_text(config.seed),
                    Copied::Settings => code::code(config),
                })]
            }),
            UiAction::Start => {
                self.screen = Screen::Lab;
                self.begin();
                let config = self.staged(self.form.config(&self.customs));
                self.running = Some(config.clone());
                let from = self.founders_save().map(|(path, _)| path.clone());
                vec![from.map_or_else(
                    || Effect::Start(config.clone()),
                    |path| Effect::Found(config.clone(), path),
                )]
            }
            UiAction::PickHabitat(index) => {
                if self.habitat_open(index) {
                    self.form.pick_habitat(index, self.customs.len());
                }
                self.screen = Screen::Setup;
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Adds a typed (or pasted) character to the value being typed. What the field
    /// does not take is left out. A percentage has one decimal sign, and a nought
    /// before it when nothing else is: ".5" becomes "0.5".
    pub(super) fn type_value(&mut self, character: char) {
        let locale = self.locale;
        let Some(editing) = &mut self.editing else { return };
        let Some(character) = editing.accepted(character, locale) else { return };
        if editing.fresh {
            editing.text.clear();
            editing.fresh = false;
        }
        editing.refused = false;
        if editing.field.is_some_and(is_share) && !character.is_ascii_digit() {
            if editing.text.contains(character) {
                return;
            }
            if editing.text.is_empty() {
                editing.text.push('0');
            }
        }
        if editing.text.chars().count() < editing.room() {
            editing.text.push(character);
        }
    }

    pub(super) fn erase_value(&mut self) {
        if let Some(editing) = &mut self.editing {
            editing.fresh = false;
            editing.refused = false;
            editing.text.pop();
        }
    }

    /// Takes over the value being typed. `false` when it was refused: the player is
    /// told why and goes on typing.
    pub(super) fn commit(&mut self) -> bool {
        let Some(editing) = self.editing.take() else { return true };
        let taken = match editing.field {
            None => self.take_code(&editing.text),
            Some(field) => self.form.enter(field, &editing.text).map_err(|refused| match refused {
                Refused::OutOfRange(min, max) => Notice::OutOfRange(field, min, max),
                Refused::NoSeed => Notice::SeedInvalid,
            }),
        };
        match taken {
            Ok(()) => true,
            Err(notice) => {
                self.notice = Some(notice);
                self.editing = Some(Editing { fresh: false, refused: true, ..editing });
                false
            }
        }
    }
}

/// How much of a settings code the box shows while it is typed.
const CODE_SHOWN: usize = 36;

impl Shell {
    /// The dialog that asks for a name: of a saved experiment, or of a habitat.
    pub(super) fn name_dialog(&self, title: Msg) -> Vec<Row> {
        let mut rows = vec![
            Row::Title(self.label(title)),
            Row::Entry {
                label: self.label(Msg::NameLabel),
                value: self.name.clone(),
                edit: UiAction::NameIt,
                typing: !self.describing,
            },
            Row::Text(self.label(Msg::NameHint)),
        ];
        // A habitat can say in a sentence what it is about; a saved experiment cannot.
        if self.screen == Screen::HabitatNameDialog {
            let written = &self.creator.description;
            // An empty box says what it is for, until it is typed into.
            let value = if written.is_empty() && !self.describing {
                self.label(Msg::DescriptionHint)
            } else {
                written.clone()
            };
            rows.push(Row::Entry {
                label: self.label(Msg::DescriptionLabel),
                value,
                edit: UiAction::Describe,
                typing: self.describing,
            });
        }
        rows.push(self.button(Msg::Save, UiAction::Confirm));
        rows.push(self.back());
        rows
    }

    /// The box a settings code is pasted into. A long code shows its end.
    pub(super) fn code_entry(&self) -> Row {
        let typed = self.editing.as_ref().filter(|editing| editing.field.is_none());
        let value = typed.map_or_else(
            || self.label(Msg::SettingsCodeHint),
            |editing| {
                let signs = editing.text.chars().count();
                let tail: String =
                    editing.text.chars().skip(signs.saturating_sub(CODE_SHOWN)).collect();
                if signs > CODE_SHOWN { format!("...{tail}") } else { tail }
            },
        );
        Row::Entry {
            label: self.label(Msg::SettingsCode),
            value,
            edit: UiAction::EditCode,
            typing: typed.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::{ExperimentConfig, SEED_SPAN, seed_text};
    use domain_i18n::Locale;

    use super::super::{Effect, Row, UiAction};
    use super::*;

    fn setup() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Setup;
        shell
    }

    fn typed(shell: &mut Shell, text: &str) {
        for character in text.chars() {
            shell.apply(UiAction::Type(character));
        }
    }

    fn shown(shell: &Shell, field: Field) -> (String, bool) {
        let label = field.label().text(shell.locale);
        shell
            .panel()
            .rows
            .into_iter()
            .find_map(|row| match row {
                Row::Stepper { label: name, value, typing, .. } if name == label => {
                    Some((value, typing))
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    #[test]
    fn a_number_is_typed_and_taken_over_with_enter() {
        let mut shell = setup();
        assert!(!shell.is_typing(), "nothing is typed at first");
        shell.apply(UiAction::Edit(Field::Founders));
        assert!(shell.is_typing(), "keys are text now");
        assert_eq!(shown(&shell, Field::Founders), ("100".to_owned(), true), "the value, lit");
        typed(&mut shell, "13x7");
        assert_eq!(shown(&shell, Field::Founders).0, "137", "the first key replaces; no letters");
        shell.apply(UiAction::Erase);
        typed(&mut shell, "5");
        shell.apply(UiAction::Confirm);
        assert!(!shell.is_typing(), "Enter ends it");
        assert_eq!(shell.form.config(&[]).founders, 135, "and the number is taken over");
        assert_eq!(shell.notice, None, "nothing to complain about");
    }

    /// Whether the line of `field` is shown as wrong.
    fn wrong(shell: &Shell, field: Field) -> bool {
        let label = field.label().text(shell.locale);
        shell.panel().rows.iter().any(
            |row| matches!(row, Row::Stepper { label: name, refused: true, .. } if name == label),
        )
    }

    #[test]
    fn a_percentage_gets_its_nought_and_the_decimal_sign_of_the_language() {
        let step = Field::MutationStep;
        let mut shell = setup();
        shell.apply(UiAction::Edit(step));
        typed(&mut shell, ".5");
        assert_eq!(shown(&shell, step), ("0.5".to_owned(), true), "a nought before the point");
        typed(&mut shell, ".,7");
        assert_eq!(shown(&shell, step), ("0.57".to_owned(), true), "and one sign only");
        shell.apply(UiAction::Confirm);
        assert_eq!(shown(&shell, step), ("0.57".to_owned(), false), "taken");

        shell.locale = Locale::De;
        assert_eq!(shown(&shell, step).0, "0,57", "German writes a comma");
        shell.apply(UiAction::Edit(step));
        assert_eq!(shown(&shell, step), ("0,57".to_owned(), true), "also while it is typed");
        typed(&mut shell, ".25");
        assert_eq!(shown(&shell, step).0, "0,25", "a typed point is a comma there");
        shell.apply(UiAction::Confirm);
        assert_eq!(shown(&shell, step), ("0,25".to_owned(), false), "and is taken like one");
        let taken = shell.form.config(&[]).reproduction.mutation.step;
        assert!((taken - 0.0025).abs() < 1e-6, "0,25 % is 0.0025, got {taken}");
        let told = Notice::OutOfRange(Field::MutationRate, 50, 10_000).text(Locale::De);
        assert!(told.contains("0,5"), "the range is written the same way: {told}");
        shell.locale = Locale::En;
        shell.apply(UiAction::Edit(Field::Founders));
        typed(&mut shell, ".5");
        assert_eq!(shown(&shell, Field::Founders).0, "5", "a whole number has no sign");
    }

    #[test]
    fn a_value_that_is_refused_is_marked_until_it_is_typed_on() {
        let step = Field::MutationStep;
        let mut shell = setup();
        assert!(!wrong(&shell, step), "nothing is wrong at first");
        shell.apply(UiAction::Edit(step));
        typed(&mut shell, "75");
        assert!(!wrong(&shell, step), "nor while it is typed");
        shell.apply(UiAction::Confirm);
        assert_eq!(shell.notice, Some(Notice::OutOfRange(step, 0, 5_000)), "75 % is too much");
        assert_eq!(shown(&shell, step), ("75".to_owned(), true), "it stays to be corrected");
        assert!(wrong(&shell, step), "and is shown as wrong");
        assert!(!wrong(&shell, Field::MutationRate), "it alone");
        shell.apply(UiAction::Erase);
        assert!(!wrong(&shell, step), "typing on takes the mark away");
        shell.apply(UiAction::Confirm);
        assert_eq!(shown(&shell, step), ("7".to_owned(), false), "what is right is taken");
        assert!(!wrong(&shell, step), "and nothing is marked any more");
        shell.apply(UiAction::Edit(step));
        typed(&mut shell, "99");
        shell.apply(UiAction::Confirm);
        shell.apply(UiAction::Cancel);
        assert_eq!(shown(&shell, step), ("7".to_owned(), false), "given up: the old value");
        assert!(!wrong(&shell, step), "and no mark");
    }

    #[test]
    fn a_number_outside_its_range_is_refused_and_named() {
        let mut shell = setup();
        for wrong in ["9", "1001", ""] {
            shell.apply(UiAction::Edit(Field::Founders));
            shell.apply(UiAction::Erase);
            shell.apply(UiAction::Erase);
            shell.apply(UiAction::Erase);
            typed(&mut shell, wrong);
            shell.apply(UiAction::Confirm);
            assert_eq!(
                shell.notice,
                Some(Notice::OutOfRange(Field::Founders, 10, 1000)),
                "'{wrong}' is refused with the range"
            );
            assert!(shell.is_typing(), "and can be corrected");
            assert_eq!(shell.form.config(&[]).founders, 100, "nothing was changed");
            shell.apply(UiAction::Cancel);
        }
        let text = Notice::OutOfRange(Field::Founders, 10, 1000).text(Locale::En);
        assert_eq!(text, "Founders: a number from 10 to 1000", "the player is told");
    }

    #[test]
    fn escape_gives_up_the_typed_value_and_stays_on_the_form() {
        let mut shell = setup();
        shell.apply(UiAction::Edit(Field::Lifespan));
        typed(&mut shell, "99");
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Setup, "still on the form");
        assert!(!shell.is_typing(), "typing is over");
        assert_eq!(shell.form.config(&[]).lifespan_seconds, 20, "the old value stands");
    }

    #[test]
    fn whatever_is_done_next_takes_the_typed_value_over_first() {
        let mut shell = setup();
        shell.apply(UiAction::Edit(Field::Capacity));
        typed(&mut shell, "333");
        shell.apply(UiAction::Edit(Field::Brood));
        assert_eq!(shell.form.config(&[]).reproduction.carrying_capacity, 333, "taken over");
        assert_eq!(
            shell.editing.as_ref().and_then(|editing| editing.field),
            Some(Field::Brood),
            "next"
        );
        typed(&mut shell, "9");
        assert_eq!(shell.apply(UiAction::Start), Vec::new(), "a refused value starts nothing");
        assert_eq!(shell.screen, Screen::Setup, "the form stays open");
        assert_eq!(shell.notice, Some(Notice::OutOfRange(Field::Brood, 1, 8)), "and says why");
        shell.apply(UiAction::Erase);
        typed(&mut shell, "6");
        let effects = shell.apply(UiAction::Start);
        assert!(
            matches!(effects.as_slice(), [Effect::Start(config)] if config.reproduction.max_brood == 6),
            "a good value is taken over by the start: {effects:?}"
        );
    }

    #[test]
    fn a_seed_is_typed_or_pasted_in_letters_and_digits() {
        let mut shell = setup();
        shell.apply(UiAction::Edit(Field::Seed));
        // Pasted text arrives character by character, like typed text.
        typed(&mut shell, "k3x9-q2m7 ab!zzz");
        assert_eq!(shown(&shell, Field::Seed).0, "K3X9Q2M7AB", "capitals, ten at most, no signs");
        shell.apply(UiAction::Confirm);
        assert_eq!(seed_text(shell.form.config(&[]).seed), "K3X9Q2M7AB", "the seed as typed");
        shell.apply(UiAction::Edit(Field::Seed));
        shell.apply(UiAction::Erase);
        typed(&mut shell, "7");
        shell.apply(UiAction::Confirm);
        assert_eq!(seed_text(shell.form.config(&[]).seed), "K3X9Q2M7A7", "one character corrected");
        shell.apply(UiAction::Edit(Field::Seed));
        for _ in 0..10 {
            shell.apply(UiAction::Erase);
        }
        shell.apply(UiAction::Confirm);
        assert_eq!(shell.notice, Some(Notice::SeedInvalid), "an empty seed is none");
    }

    #[test]
    fn only_numbers_and_the_seed_can_be_typed() {
        let mut shell = setup();
        for field in [Field::Habitat, Field::GrowthBurst, Field::Ancestry] {
            shell.apply(UiAction::Edit(field));
            assert!(!shell.is_typing(), "{field:?} is chosen, not typed");
        }
        shell.screen = Screen::MainMenu;
        shell.apply(UiAction::Edit(Field::Founders));
        assert!(!shell.is_typing(), "and only on the form");
    }

    #[test]
    fn a_new_experiment_gets_a_seed_of_its_own_unless_one_was_asked_for() {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        let effects = shell.apply(UiAction::Open(Screen::Setup));
        assert!(effects.contains(&Effect::NewSeed), "a fresh form asks for a seed: {effects:?}");
        shell.form.reseed(u64::MAX);
        let seed = shell.form.config(&[]).seed;
        assert!(seed < SEED_SPAN, "whatever the number, ten characters write the seed: {seed}");
        shell.apply(UiAction::Open(Screen::HabitatPicker));
        let back = shell.apply(UiAction::Cancel);
        assert!(!back.contains(&Effect::NewSeed), "coming back from the habitats keeps it");
        let mut fixed = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        fixed.asked.seed = true;
        let kept = fixed.apply(UiAction::Open(Screen::Setup));
        assert!(!kept.contains(&Effect::NewSeed), "a seed from the command line stays");
    }

    #[test]
    fn the_settings_of_a_running_experiment_can_be_read() {
        let mut shell = setup();
        shell.apply(UiAction::Edit(Field::Seed));
        typed(&mut shell, "HELLO");
        shell.apply(UiAction::Start);
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        let rows = shell.panel().rows;
        let fixed: Vec<(String, String)> = rows
            .iter()
            .flat_map(|row| match row {
                Row::Fixed(_, facts) => facts.clone(),
                _ => Vec::new(),
            })
            .map(|(name, value, _)| (name, value))
            .collect();
        assert!(
            fixed.contains(&("Seed".to_owned(), "00000HELLO".to_owned())),
            "with what was chosen: {fixed:?}"
        );
        // Every line of the form is on the page once: fixed, or with its buttons - a
        // switch in place of the name. The habitat is its picture.
        let named: Vec<String> = rows
            .iter()
            .filter_map(|row| match row {
                Row::Stepper { label, .. } | Row::Check { label, .. } => Some(label.clone()),
                _ => None,
            })
            .chain(fixed.into_iter().map(|(name, _)| name))
            .collect();
        for field in Field::ALL.into_iter().filter(|field| *field != Field::Habitat) {
            let name = shell.label(field.label());
            let switch = field.switch().map(|switch| shell.label(switch.label()));
            let times = named
                .iter()
                .filter(|shown| **shown == name || Some(*shown) == switch.as_ref())
                .count();
            assert!((1..=2).contains(&times), "{field:?} is on the page: {named:?}");
        }
        assert!(rows.iter().any(|row| matches!(row, Row::View(_))), "and the habitat is shown");
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Lab, "back to the experiment");
    }

    #[test]
    fn the_seed_is_rolled_with_one_button_instead_of_stepped() {
        let mut shell = setup();
        let seed = shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Stepper { label, down, up, edit, .. } if label == "Seed" => Some((down, up, edit)),
            _ => None,
        });
        assert_eq!(
            seed,
            Some((None, UiAction::Reseed, Some(UiAction::Edit(Field::Seed)))),
            "no less and more: one button rolls, a click on the value types"
        );
        assert_eq!(shell.apply(UiAction::Reseed), vec![Effect::NewSeed], "another random seed");
        shell.screen = Screen::MainMenu;
        assert_eq!(shell.apply(UiAction::Reseed), Vec::new(), "only on the form");
    }

    fn code_box(shell: &Shell) -> (String, bool) {
        shell
            .panel()
            .rows
            .into_iter()
            .find_map(|row| match row {
                Row::Entry { value, typing, edit: UiAction::EditCode, .. } => Some((value, typing)),
                _ => None,
            })
            .unwrap_or_default()
    }

    #[test]
    fn a_pasted_settings_code_fills_the_whole_form() {
        let mut source = setup();
        source.apply(UiAction::Edit(Field::Seed));
        typed(&mut source, "HELLO");
        source.apply(UiAction::Edit(Field::Founders));
        typed(&mut source, "250");
        source.apply(UiAction::Adjust(Field::Ancestry, crate::shell::Step::Up));
        let effects = source.apply(UiAction::Start);
        let [Effect::Start(started)] = effects.as_slice() else {
            panic!("the experiment starts: {effects:?}");
        };
        let copied = source.apply(UiAction::Copy(Copied::Settings));
        let [Effect::Copy(written)] = copied.as_slice() else {
            panic!("the code goes to the clipboard: {copied:?}");
        };
        assert_eq!(source.notice, Some(Notice::Copied), "and the player is told");

        let mut shell = setup();
        assert!(!code_box(&shell).1, "the box waits");
        assert!(code_box(&shell).0.contains("paste"), "and says what it is for");
        shell.apply(UiAction::EditCode);
        assert!(shell.is_typing(), "keys are text now");
        // A paste arrives character by character; line ends and blanks are left out.
        typed(&mut shell, &format!(" {written}\n"));
        assert!(code_box(&shell).1, "the box is lit");
        shell.apply(UiAction::Confirm);
        assert!(!shell.is_typing(), "Enter takes the code over");
        assert_eq!(shell.notice, None, "nothing to complain about");
        assert_eq!(&shell.form.config(&[]), started, "every setting at once");
    }

    #[test]
    fn a_wrong_settings_code_is_refused_and_changes_nothing() {
        let mut shell = setup();
        let before = shell.form;
        shell.apply(UiAction::EditCode);
        typed(&mut shell, "bm90IGEgY29kZQ==");
        assert_eq!(shell.apply(UiAction::Start), Vec::new(), "a refused code starts nothing");
        assert_eq!(shell.notice, Some(Notice::CodeInvalid), "the player is told");
        assert!(shell.is_typing(), "and can paste another");
        assert_eq!(shell.form, before, "the form is as it was");
        shell.apply(UiAction::Cancel);
        assert!(!shell.is_typing(), "Escape gives it up");
        shell.apply(UiAction::EditCode);
        shell.apply(UiAction::Confirm);
        assert_eq!(shell.notice, None, "an empty box is nothing to take over");
        assert_eq!(shell.form, before, "and changes nothing");
        let text = Notice::CodeHabitat("My Bog".to_owned()).text(Locale::En);
        assert!(text.contains("\"My Bog\""), "a missing habitat is named: {text}");
    }

    #[test]
    fn the_seed_and_the_settings_of_a_running_experiment_can_be_copied() {
        let mut shell = setup();
        assert_eq!(shell.apply(UiAction::Copy(Copied::Seed)), Vec::new(), "nothing runs yet");
        assert_eq!(shell.notice, None, "so nothing was copied");
        shell.apply(UiAction::Edit(Field::Seed));
        typed(&mut shell, "K3X9Q2M7AB");
        shell.apply(UiAction::Start);
        shell.apply(UiAction::Open(Screen::ExperimentSettings));
        let rows = shell.panel().rows;
        let beside_the_seed = rows.iter().any(|row| match row {
            Row::Fixed(_, facts) => facts
                .iter()
                .any(|(.., copy)| matches!(copy, Some((_, UiAction::Copy(Copied::Seed))))),
            _ => false,
        });
        assert!(beside_the_seed, "a button beside the seed");
        assert!(
            rows.iter().any(|row| matches!(row, Row::Button(_, UiAction::Copy(Copied::Settings)))),
            "and one for all of it"
        );
        assert_eq!(
            shell.apply(UiAction::Copy(Copied::Seed)),
            vec![Effect::Copy("K3X9Q2M7AB".to_owned())],
            "the seed as it is written"
        );
        assert_eq!(shell.notice, Some(Notice::Copied), "the player is told");
        assert_eq!(shell.screen, Screen::ExperimentSettings, "and stays on the page");
    }
}
