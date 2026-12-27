//! Every setting of an experiment as one string, to copy and to paste: the lines of
//! the setup form in a fixed order, written in base64.
//!
//! A habitat of the player's own travels by its name only: the code brings back the
//! settings where a habitat of that name is saved.
//!
//! A code says which version of the game wrote it and carries a checksum over all of
//! it: a code that was cut short or changed on its way is refused instead of read as
//! other settings. The checksum is no signature - see `infra_persistence::digest`.
//! What makes a code from anywhere harmless is that every value in it passes the
//! same check as a typed one.

use domain_experiment::{AncestryRecord, ExperimentConfig, HabitatChoice};
use domain_habitat::HabitatId;
use domain_i18n::Locale;
use infra_persistence::{GAME_VERSION, SavedHabitat, digest};

use super::field::Field;
use super::form::{BURSTS, SetupForm};
use super::overview;

/// The first part of every code: how the rest is to be read.
const VERSION: &str = "4";
/// The lines of the form that are written as they are typed, in the code's order.
/// A percentage is written with a comma: the point parts the lines.
const TYPED: [Field; 17] = [
    Field::Seed,
    Field::Founders,
    Field::Capacity,
    Field::Brood,
    Field::Loci,
    Field::LociLimit,
    Field::GrowthChance,
    Field::Lifespan,
    Field::MutationRate,
    Field::MutationStep,
    Field::DeletionChance,
    Field::TopSpeed,
    Field::RefugeSlow,
    Field::ImpactVitality,
    Field::ImpactErraticism,
    Field::ImpactCommunity,
    Field::ImpactAggression,
];
const ANCESTRIES: [AncestryRecord; 3] =
    [AncestryRecord::Off, AncestryRecord::Note, AncestryRecord::Tree];
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Why a pasted code was not taken over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BadCode {
    /// Not a settings code, or one with a value no experiment can have.
    Unreadable,
    /// It asks for a habitat of the player's own that is not saved here.
    Habitat(String),
}

fn letter(six: u32) -> char {
    let place = usize::try_from(six % 64).unwrap_or(0);
    LETTERS.get(place).map_or('A', |byte| char::from(*byte))
}

fn base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut parts = chunk.iter().copied();
        let (first, second, third) = (parts.next().unwrap_or(0), parts.next(), parts.next());
        let all = u32::from_be_bytes([0, first, second.unwrap_or(0), third.unwrap_or(0)]);
        out.push(letter(all / 262_144));
        out.push(letter(all / 4096));
        out.push(second.map_or('=', |_| letter(all / 64)));
        out.push(third.map_or('=', |_| letter(all)));
    }
    out
}

fn bytes(text: &str) -> Option<Vec<u8>> {
    let sixes = text
        .trim()
        .trim_end_matches('=')
        .chars()
        .map(|sign| {
            let place = LETTERS.iter().position(|byte| char::from(*byte) == sign)?;
            u32::try_from(place).ok()
        })
        .collect::<Option<Vec<u32>>>()?;
    let mut out = Vec::new();
    for chunk in sixes.chunks(4) {
        // Two letters hold one byte, three hold two, four hold three.
        let (missing, held) = match chunk.len() {
            2 => (4096, 1),
            3 => (64, 2),
            4 => (1, 3),
            _ => return None,
        };
        let joined = chunk.iter().fold(0_u32, |sum, six| sum.wrapping_mul(64).wrapping_add(*six));
        let all = joined.wrapping_mul(missing);
        out.extend(all.to_be_bytes().into_iter().skip(1).take(held));
    }
    Some(out)
}

/// The settings of `config` as a code.
pub(crate) fn code(config: &ExperimentConfig) -> String {
    // A version has points of its own: here they are dashes.
    let mut parts = vec![GAME_VERSION.replace('.', "-")];
    let typed = |field: &Field| overview::value(config, *field, Locale::En).replace('.', ",");
    parts.extend(TYPED.iter().map(typed));
    let burst = config.reproduction.growth.burst;
    let place = |found: Option<usize>| found.unwrap_or(0).to_string();
    parts.push(place(BURSTS.iter().position(|known| *known == burst)));
    parts.push(place(ANCESTRIES.iter().position(|known| *known == config.ancestry)));
    // The habitat comes last: a name may hold any sign, the dot included.
    parts.push(match &config.habitat {
        HabitatChoice::Preset(id) => {
            format!("p{}", place(HabitatId::ALL.iter().position(|known| known == id)))
        }
        HabitatChoice::Custom { name, .. } => format!("c{name}"),
    });
    let sealed = parts.join(".");
    let seal = digest(&[sealed.as_bytes()]);
    base64(format!("{VERSION}.{seal:016x}.{sealed}").as_bytes())
}

/// The lines of a code of the newest kind, once its checksum was found to fit: what
/// follows the checksum and the version of the game that wrote the code.
fn unsealed(rest: &str) -> Option<&str> {
    let (seal, sealed) = rest.split_once('.')?;
    let fits = seal.len() == 16
        && u64::from_str_radix(seal, 16).ok() == Some(digest(&[sealed.as_bytes()]));
    let (_written_by, lines) = sealed.split_once('.')?;
    fits.then_some(lines)
}

/// The form a code describes - or why it describes none. Every value passes the same
/// check as a typed one.
pub(crate) fn form(code: &str, customs: &[SavedHabitat]) -> Result<SetupForm, BadCode> {
    let plain = bytes(code).and_then(|raw| String::from_utf8(raw).ok());
    let plain = plain.ok_or(BadCode::Unreadable)?;
    let (version, rest) = plain.split_once('.').ok_or(BadCode::Unreadable)?;
    // A code of another kind - an older one, without checksum - is no code.
    if version != VERSION {
        return Err(BadCode::Unreadable);
    }
    let rest = unsealed(rest).ok_or(BadCode::Unreadable)?;
    let mut parts = rest.splitn(TYPED.len().saturating_add(3), '.');
    let mut form = SetupForm::from_config(&ExperimentConfig::default());
    for field in TYPED {
        let part = parts.next().ok_or(BadCode::Unreadable)?;
        form.enter(field, part).map_err(|_| BadCode::Unreadable)?;
    }
    let mut number = || parts.next().and_then(|part| part.parse::<usize>().ok());
    let burst = number().filter(|index| *index < BURSTS.len()).ok_or(BadCode::Unreadable)?;
    let ancestry = number().and_then(|index| ANCESTRIES.get(index)).ok_or(BadCode::Unreadable)?;
    form.burst = burst;
    form.ancestry = *ancestry;
    form.settle();
    let habitat = parts.next().ok_or(BadCode::Unreadable)?;
    let presets = HabitatId::ALL.len();
    form.habitat = if let Some(name) = habitat.strip_prefix('c') {
        let saved = customs.iter().position(|custom| custom.name == name);
        let saved = saved.ok_or_else(|| BadCode::Habitat(name.to_owned()))?;
        presets.saturating_add(saved)
    } else {
        let index = habitat.strip_prefix('p').and_then(|index| index.parse::<usize>().ok());
        index.filter(|index| *index < presets).ok_or(BadCode::Unreadable)?
    };
    Ok(form)
}

#[cfg(test)]
mod tests {
    use domain_experiment::Motion;
    use domain_genetics::{Burst, Growth, LocusCount, MutationConfig, TraitImpact};
    use domain_habitat::HabitatDraft;
    use domain_selection::Reproduction;

    use super::*;

    fn tuned() -> ExperimentConfig {
        ExperimentConfig {
            seed: 123_456_789,
            habitat: HabitatId::Chicane.into(),
            founders: 40,
            loci: LocusCount::new(6),
            lifespan_seconds: 25,
            reproduction: Reproduction {
                carrying_capacity: 300,
                max_brood: 3,
                mutation: MutationConfig { rate: 0.12, step: 0.07 },
                growth: Growth { chance: 0.03, limit: LocusCount::new(40), burst: Burst::UpTo(3) },
                deletion: 0.0025,
                erraticism: 0.5,
            },
            traits: TraitImpact {
                vitality: 0.9,
                erraticism: 0.5,
                community: 0.125,
                aggression: 0.0,
            },
            ancestry: AncestryRecord::Tree,
            motion: Motion { speed: 1.5, refuge_pace: 0.25 },
        }
    }

    #[test]
    fn base64_is_the_standard_one_and_reads_back() {
        assert_eq!(base64(b""), "", "nothing");
        assert_eq!(base64(b"f"), "Zg==", "one byte, padded");
        assert_eq!(base64(b"fo"), "Zm8=", "two bytes");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy", "whole groups");
        for text in ["", "f", "fo", "foo", "foob", "1.K3.p0", "\u{e4}\u{444}"] {
            assert_eq!(bytes(&base64(text.as_bytes())), Some(text.as_bytes().to_vec()), "{text}");
        }
        assert_eq!(bytes("Zm8"), Some(b"fo".to_vec()), "padding may be left out");
        assert_eq!(bytes(" Zm8=\n"), Some(b"fo".to_vec()), "spaces around it do not matter");
        assert_eq!(bytes("Z"), None, "one letter holds no byte");
        assert_eq!(bytes("Zm8*"), None, "a sign base64 does not have");
    }

    #[test]
    fn a_code_brings_back_exactly_the_experiment_it_was_made_from() {
        for config in [ExperimentConfig::default(), tuned()] {
            let written = code(&config);
            assert!(
                written.chars().all(|sign| sign.is_ascii_alphanumeric() || "+/=".contains(sign)),
                "only base64: {written}"
            );
            let read = form(&written, &[]).map(|form| form.config(&[]));
            assert_eq!(read, Ok(config), "the same settings, the same evolution");
        }
    }

    #[test]
    fn a_habitat_of_ones_own_travels_by_name() {
        let habitat = HabitatDraft::default().build().unwrap();
        let saved = SavedHabitat {
            format: 1,
            name: "My.Bog".to_owned(),
            description: String::new(),
            habitat: habitat.clone(),
            mastered: false,
            imported: false,
            item: None,
            created: None,
            updated: None,
        };
        let choice = HabitatChoice::Custom { name: "My.Bog".to_owned(), habitat };
        let config = ExperimentConfig { habitat: choice, ..tuned() };
        let written = code(&config);
        let other = SavedHabitat { name: "Other".to_owned(), ..saved.clone() };
        let here = [other.clone(), saved];
        assert_eq!(
            form(&written, &here).map(|form| form.config(&here)),
            Ok(config),
            "found by its name, dots and all"
        );
        assert_eq!(
            form(&written, &[other]),
            Err(BadCode::Habitat("My.Bog".to_owned())),
            "where it is not saved, the code says which habitat it needs"
        );
    }

    /// A code of the current kind over `lines`, with a checksum that fits: what
    /// somebody writes who knows how a code is made.
    fn resealed(lines: &[String]) -> String {
        let sealed = format!("{}.{}", GAME_VERSION.replace('.', "-"), lines.join("."));
        let seal = digest(&[sealed.as_bytes()]);
        base64(format!("{VERSION}.{seal:016x}.{sealed}").as_bytes())
    }

    #[test]
    fn what_is_no_code_changes_nothing() {
        for text in ["", "hello", "!!!"] {
            assert_eq!(form(text, &[]), Err(BadCode::Unreadable), "refused: {text}");
        }
        // A fitting checksum is not enough: every value is checked like a typed one.
        let plain = String::from_utf8(bytes(&code(&tuned())).unwrap()).unwrap();
        let fine: Vec<String> =
            plain.splitn(4, '.').nth(3).expect("the lines").split('.').map(str::to_owned).collect();
        let last = fine.len() - 1;
        let read = form(&resealed(&fine), &[]).map(|form| form.config(&[]));
        assert_eq!(read, Ok(tuned()), "a well-formed one is taken");
        let changed = |at: usize, value: &str| {
            let mut lines = fine.clone();
            lines[at] = value.to_owned();
            resealed(&lines)
        };
        let wrong = [
            (changed(0, "no seed"), "a seed that is none"),
            (changed(1, "40000"), "more founders than the setup allows"),
            (changed(last - 2, "9"), "a burst there is not"),
            (changed(last - 1, "7"), "an ancestry record there is not"),
            (changed(last, "p99"), "a habitat there is not"),
            (changed(last, "x"), "a habitat of no kind"),
            (resealed(&fine[..last]), "a line too few"),
        ];
        for (text, why) in wrong {
            assert_eq!(form(&text, &[]), Err(BadCode::Unreadable), "refused: {why}");
        }
    }

    #[test]
    fn only_a_code_of_the_current_kind_is_read() {
        // The kinds before had fewer lines and no checksum: they are no codes any more.
        for older in [
            &b"1.00000000A1.40.300.3.6.40.3.25.12.7.3.2.p3"[..],
            b"2.00000000A1.40.300.3.6.40.3.25.12.7.0,5.150.25.3.2.p3",
        ] {
            assert_eq!(form(&base64(older), &[]), Err(BadCode::Unreadable), "an older kind");
        }
        let new = code(&tuned());
        let plain = String::from_utf8(bytes(&new).unwrap()).unwrap();
        assert!(plain.starts_with("4."), "a new code says so: {plain}");
        let written_by = GAME_VERSION.replace('.', "-");
        assert!(plain.contains(&format!(".{written_by}.")), "and which game wrote it: {plain}");
        assert!(
            plain.contains(".0,25.150.75.90.50.12,5.0."),
            "decimals with a comma, the point parts: {plain}"
        );
    }

    #[test]
    fn a_code_that_was_changed_on_its_way_is_refused() {
        let written = code(&tuned());
        let plain = String::from_utf8(bytes(&written).unwrap()).unwrap();
        assert!(form(&base64(plain.as_bytes()), &[]).is_ok(), "as written, it is read");
        // Forty founders become four hundred: still a value the setup allows.
        let changed = plain.replacen(".40.300.", ".400.300.", 1);
        assert_ne!(changed, plain, "the founders were in the code");
        assert_eq!(form(&base64(changed.as_bytes()), &[]), Err(BadCode::Unreadable), "changed");
        let cut = plain.as_bytes().split_last().expect("not empty").1;
        assert_eq!(form(&base64(cut), &[]), Err(BadCode::Unreadable), "cut short");
        let unsealed = plain.splitn(4, '.').nth(3).expect("the lines");
        let forged = format!("4.0000000000000000.0-0-0.{unsealed}");
        assert_eq!(form(&base64(forged.as_bytes()), &[]), Err(BadCode::Unreadable), "no seal");
        // Without a checksum - the kind before - the same lines are no code.
        let older = format!("3.{unsealed}");
        assert_eq!(form(&base64(older.as_bytes()), &[]), Err(BadCode::Unreadable), "unsealed");
    }
}
