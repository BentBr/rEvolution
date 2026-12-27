//! A date and time of day, and how each language writes it.
//!
//! The pattern is a text like any other (`formats/<language>.toml`, key
//! `date_time`), so a language - or a translator - decides the order and the
//! separators: `d.m.Y H:i` gives `23.12.2026 18:04`.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Locale, Msg};

/// A calendar date and a time of day, as a clock on the wall shows them.
///
/// Stored as `2026-12-23T18:04:11`. It carries no time zone: it is the local
/// time of the machine at the moment it was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DateTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

/// The text is not a date and time in the form `2026-12-23T18:04:11`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidDateTime(String);

impl fmt::Display for InvalidDateTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "not a date and time: {}", self.0)
    }
}

/// Reads `digits` as a number; `None` unless it is exactly `length` ASCII digits.
fn number<T: std::str::FromStr>(digits: &str, length: usize) -> Option<T> {
    (digits.len() == length && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

impl DateTime {
    /// `None` when a part is out of range (month 13, hour 24, ...). Days run to 31
    /// in every month: this is a record of a moment that happened, not a calendar.
    #[must_use]
    pub const fn new(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Option<Self> {
        let valid = month >= 1
            && month <= 12
            && day >= 1
            && day <= 31
            && hour <= 23
            && minute <= 59
            && second <= 59;
        if valid { Some(Self { year, month, day, hour, minute, second }) } else { None }
    }

    /// Reads the stored form, `2026-12-23T18:04:11`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (date, time) = text.split_once('T')?;
        let mut date = date.split('-');
        let mut time = time.split(':');
        let parsed = Self::new(
            number(date.next()?, 4)?,
            number(date.next()?, 2)?,
            number(date.next()?, 2)?,
            number(time.next()?, 2)?,
            number(time.next()?, 2)?,
            number(time.next()?, 2)?,
        )?;
        (date.next().is_none() && time.next().is_none()).then_some(parsed)
    }

    /// Writes this moment after `pattern`: `Y` year, `m` month, `d` day, `H` hour
    /// (24 hours), `i` minute, `s` second, each with leading zeros. A letter may be
    /// repeated (`hh:ii`) and the hour may be written small; everything else is
    /// copied as it is.
    #[must_use]
    pub fn format(self, pattern: &str) -> String {
        let mut out = String::with_capacity(pattern.len().saturating_add(8));
        let mut previous = None;
        for sign in pattern.chars() {
            let part = match sign {
                'Y' => Some(format!("{:04}", self.year)),
                'm' => Some(format!("{:02}", self.month)),
                'd' => Some(format!("{:02}", self.day)),
                'H' | 'h' => Some(format!("{:02}", self.hour)),
                'i' => Some(format!("{:02}", self.minute)),
                's' => Some(format!("{:02}", self.second)),
                _ => None,
            };
            match part {
                // The second letter of `hh` belongs to the first.
                Some(_) if previous == Some(sign) => {}
                Some(part) => out.push_str(&part),
                None => out.push(sign),
            }
            previous = Some(sign);
        }
        out
    }

    /// This moment the way `locale` writes dates.
    #[must_use]
    pub fn localized(self, locale: Locale) -> String {
        self.format(Msg::DateTime.text(locale))
    }

    /// The day of this moment the way `locale` writes dates, without the time.
    #[must_use]
    pub fn day(self, locale: Locale) -> String {
        self.format(Msg::Date.text(locale))
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.format("Y-m-dTH:i:s"))
    }
}

impl From<DateTime> for String {
    fn from(moment: DateTime) -> Self {
        moment.to_string()
    }
}

impl TryFrom<String> for DateTime {
    type Error = InvalidDateTime;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text).ok_or(InvalidDateTime(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment() -> DateTime {
        DateTime::new(2026, 12, 3, 8, 4, 9).unwrap()
    }

    #[test]
    fn the_day_alone_is_written_in_the_order_of_each_language() {
        let slashed = [Locale::En, Locale::Fr, Locale::Es, Locale::It, Locale::Pt];
        let dotted = [Locale::De, Locale::Pl, Locale::Uk];
        for locale in slashed {
            assert_eq!(moment().day(locale), "03/12/2026", "{locale:?}: day, month, year");
        }
        for locale in dotted {
            assert_eq!(moment().day(locale), "03.12.2026", "{locale:?}: with dots");
        }
        assert_eq!(moment().day(Locale::Nl), "03-12-2026", "Dutch: with dashes");
        assert_eq!(moment().day(Locale::Sv), "2026-12-03", "Swedish: the year first");
        for locale in Locale::ALL {
            let day = moment().day(locale);
            assert!(
                moment().localized(locale).starts_with(&day),
                "{locale:?}: the day of the moment"
            );
            assert!(!day.contains(':'), "{locale:?}: without the time");
        }
    }

    #[test]
    fn each_language_writes_the_date_its_own_way() {
        assert_eq!(moment().localized(Locale::De), "03.12.2026 08:04", "German");
        assert_eq!(moment().localized(Locale::En), "03/12/2026 08:04", "English (UK)");
    }

    #[test]
    fn a_pattern_decides_order_and_separators() {
        assert_eq!(moment().format("Y/m/d hh:ii"), "2026/12/03 08:04", "letters may be doubled");
        assert_eq!(moment().format("Y-m-d H:i:s"), "2026-12-03 08:04:09", "with seconds");
        assert_eq!(moment().format("d. m. (Y)"), "03. 12. (2026)", "other signs are copied");
        assert_eq!(moment().format("YYYY, dd"), "2026, 03", "a run of one letter is one part");
        assert_eq!(moment().format("d d"), "03 03", "a part may appear twice");
        assert_eq!(moment().format(""), "", "an empty pattern is an empty text");
    }

    #[test]
    fn the_stored_form_reads_back() {
        assert_eq!(moment().to_string(), "2026-12-03T08:04:09", "stored form");
        assert_eq!(DateTime::parse("2026-12-03T08:04:09"), Some(moment()), "and back");
        let json = serde_json::to_string(&moment()).unwrap();
        assert_eq!(json, "\"2026-12-03T08:04:09\"", "a plain text in a file");
        assert_eq!(serde_json::from_str::<DateTime>(&json).unwrap(), moment(), "round trip");
    }

    #[test]
    fn anything_else_is_refused() {
        for text in [
            "",
            "2026-12-03",
            "2026-12-03 08:04:09",
            "2026-13-03T08:04:09",
            "2026-00-03T08:04:09",
            "2026-12-32T08:04:09",
            "2026-12-03T24:04:09",
            "2026-12-03T08:60:09",
            "2026-12-03T08:04:60",
            "26-12-03T08:04:09",
            "2026-12-03T08:04:09:01",
            "2026-12-03-01T08:04:09",
            "2026-12-+3T08:04:09",
        ] {
            assert_eq!(DateTime::parse(text), None, "{text:?} is not a moment");
        }
        let error = serde_json::from_str::<DateTime>("\"yesterday\"").unwrap_err();
        assert!(error.to_string().contains("not a date and time: yesterday"), "got {error}");
    }

    #[test]
    fn moments_sort_by_time() {
        let earlier = DateTime::new(2026, 12, 3, 8, 4, 9).unwrap();
        let later = DateTime::new(2027, 1, 1, 0, 0, 0).unwrap();
        assert!(earlier < later, "a later year is later");
        assert_eq!(DateTime::new(2026, 2, 0, 0, 0, 0), None, "there is no day zero");
    }
}
