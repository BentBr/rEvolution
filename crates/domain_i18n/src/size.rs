//! The size of a file, the way a person reads it.

use crate::{Locale, Msg};

const KILOBYTE: u64 = 1000;
const MEGABYTE: u64 = 1_000_000;

/// `value` in `unit`s with one decimal, cut off rather than rounded.
fn tenths(value: u64, unit: u64, locale: Locale) -> String {
    let whole = value.checked_div(unit).unwrap_or(0);
    let tenth = unit.checked_div(10).unwrap_or(1).max(1);
    let fraction = value.checked_rem(unit).unwrap_or(0).checked_div(tenth).unwrap_or(0);
    format!("{whole}{}{fraction}", Msg::DecimalPoint.text(locale))
}

/// `bytes` as bytes, kilobytes or megabytes (decimal units: 1 kB is 1000 bytes),
/// with the decimal sign of `locale`.
#[must_use]
pub fn size(bytes: u64, locale: Locale) -> String {
    if bytes < KILOBYTE {
        Msg::SizeBytes.with(locale, &[&bytes.to_string()])
    } else if bytes < MEGABYTE {
        Msg::SizeKilobytes.with(locale, &[&tenths(bytes, KILOBYTE, locale)])
    } else {
        Msg::SizeMegabytes.with(locale, &[&tenths(bytes, MEGABYTE, locale)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_pick_a_readable_unit() {
        for (bytes, expected) in [
            (0, "0 B"),
            (999, "999 B"),
            (1000, "1.0 kB"),
            (18_649, "18.6 kB"),
            (999_999, "999.9 kB"),
            (1_000_000, "1.0 MB"),
            (15_250_000, "15.2 MB"),
            (u64::MAX, "18446744073709.5 MB"),
        ] {
            assert_eq!(size(bytes, Locale::En), expected, "{bytes} bytes");
        }
    }

    #[test]
    fn german_uses_a_decimal_comma() {
        assert_eq!(size(18_649, Locale::De), "18,6 kB", "kilobytes");
        assert_eq!(size(2_500_000, Locale::De), "2,5 MB", "megabytes");
        assert_eq!(size(12, Locale::De), "12 B", "bytes have no decimals");
    }
}
