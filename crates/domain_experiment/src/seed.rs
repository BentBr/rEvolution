//! The seed as the player reads and types it: ten letters and digits.
//!
//! Inside, a seed is a number. Written down it is that number in base 36, with the
//! digits `0-9` and `A-Z`, filled up with zeros to ten places: short enough to type,
//! and it reads the same whatever the language.

/// How many characters a written seed has (longer only for a number beyond [`SEED_SPAN`]).
pub const SEED_LENGTH: usize = 10;

/// How many seeds ten characters can tell apart: 36 to the power of 10.
pub const SEED_SPAN: u64 = 3_656_158_440_062_976;

const BASE: u64 = 36;
const DIGITS: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// `seed` as it is written: at least ten characters of `0-9` and `A-Z`.
#[must_use]
pub fn seed_text(seed: u64) -> String {
    let mut reversed = Vec::with_capacity(13);
    let mut rest = seed;
    while rest > 0 || reversed.len() < SEED_LENGTH {
        let digit = rest.checked_rem(BASE).and_then(|digit| usize::try_from(digit).ok());
        let character = digit.and_then(|digit| DIGITS.get(digit)).copied().unwrap_or(b'0');
        reversed.push(char::from(character));
        rest = rest.checked_div(BASE).unwrap_or(0);
    }
    reversed.into_iter().rev().collect()
}

/// The seed written as `text`: one to ten letters and digits, capitals or not.
/// `None` for anything else.
#[must_use]
pub fn seed_from_text(text: &str) -> Option<u64> {
    if text.is_empty() || text.chars().count() > SEED_LENGTH {
        return None;
    }
    text.chars().try_fold(0_u64, |seed, character| {
        let digit = character.to_digit(36)?;
        seed.checked_mul(BASE)?.checked_add(u64::from(digit))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_is_written_with_ten_letters_and_digits() {
        assert_eq!(seed_text(0), "0000000000", "nothing but zeros");
        assert_eq!(seed_text(1), "0000000001", "filled up from the west");
        assert_eq!(seed_text(35), "000000000Z", "the last digit");
        assert_eq!(seed_text(36), "0000000010", "the next place");
        assert_eq!(seed_text(SEED_SPAN - 1), "ZZZZZZZZZZ", "the largest that fits ten");
        assert_eq!(seed_text(SEED_SPAN), "10000000000", "a larger number gets longer");
        assert_eq!(seed_text(u64::MAX).len(), 13, "the largest number of all");
    }

    #[test]
    fn what_is_written_reads_back_as_the_same_seed() {
        for seed in [0, 1, 35, 36, 1_000_000, 123_456_789_012, SEED_SPAN - 1] {
            assert_eq!(seed_from_text(&seed_text(seed)), Some(seed), "seed {seed}");
        }
        assert_eq!(seed_from_text("7"), Some(7), "short is fine: the zeros are implied");
        assert_eq!(seed_from_text("k3x9q2m7ab"), seed_from_text("K3X9Q2M7AB"), "any case");
        assert_eq!(SEED_SPAN, 36_u64.pow(10), "ten places of 36");
    }

    #[test]
    fn what_is_no_seed_is_refused() {
        assert_eq!(seed_from_text(""), None, "nothing");
        assert_eq!(seed_from_text("ABCDEFGHIJK"), None, "eleven characters");
        assert_eq!(seed_from_text("AB CD"), None, "a blank");
        assert_eq!(seed_from_text("AB-CD"), None, "a sign");
        assert_eq!(seed_from_text("ÄB"), None, "a letter outside A to Z");
        assert_eq!(seed_from_text("١٢"), None, "digits of another script");
    }
}
