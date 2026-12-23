//! Small pieces of text the panels share: seconds, numbers, compass directions.

use domain_experiment::TICKS_PER_SECOND;
use domain_i18n::{Locale, Msg};
use domain_math::{Vec2, ratio};

/// Thrust below this on both axes counts as standing still.
const REST: f32 = 0.05;
/// tan(22.5 degrees): below this ratio the smaller axis does not make a diagonal.
const DIAGONAL: f32 = 0.414;

/// `ticks` as seconds of simulated time with one decimal, in the way `locale` writes numbers.
pub(crate) fn seconds(ticks: u32, locale: Locale) -> String {
    format!("{:.1}", ratio(ticks, TICKS_PER_SECOND)).replace('.', Msg::DecimalPoint.text(locale))
}

pub(crate) fn number(value: f32) -> String {
    format!("{value:.2}")
}

pub(crate) fn percent(share: f32) -> String {
    format!("{:.0}", share * 100.0)
}

/// The compass direction of a thrust; north is up (`+y`), east is right (`+x`).
pub(crate) fn heading(thrust: Vec2) -> Msg {
    let (x, y) = (thrust.x, thrust.y);
    let (wide, tall) = (x.abs(), y.abs());
    if wide < REST && tall < REST {
        return Msg::HeadingRest;
    }
    let east_west = if x > 0.0 { Msg::HeadingE } else { Msg::HeadingW };
    let north_south = if y > 0.0 { Msg::HeadingN } else { Msg::HeadingS };
    if tall < wide * DIAGONAL {
        east_west
    } else if wide < tall * DIAGONAL {
        north_south
    } else {
        match (y > 0.0, x > 0.0) {
            (true, true) => Msg::HeadingNE,
            (true, false) => Msg::HeadingNW,
            (false, true) => Msg::HeadingSE,
            (false, false) => Msg::HeadingSW,
        }
    }
}

/// The line that asks how many generations to fast-forward, with what was typed so far.
pub(crate) fn entry(typed: u32, locale: Locale) -> String {
    let shown = if typed == 0 { String::new() } else { typed.to_string() };
    Msg::FastEntry.with(locale, &[&shown])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_follow_the_compass() {
        let cases = [
            (0.0, 0.0, Msg::HeadingRest),
            (0.02, -0.03, Msg::HeadingRest),
            (1.0, 0.0, Msg::HeadingE),
            (-0.5, 0.1, Msg::HeadingW),
            (0.0, 0.8, Msg::HeadingN),
            (0.1, -0.9, Msg::HeadingS),
            (0.5, 0.5, Msg::HeadingNE),
            (-0.5, 0.6, Msg::HeadingNW),
            (0.7, -0.6, Msg::HeadingSE),
            (-0.3, -0.3, Msg::HeadingSW),
        ];
        for (x, y, expected) in cases {
            assert_eq!(heading(Vec2::new(x, y)), expected, "thrust ({x}, {y})");
        }
    }

    #[test]
    fn time_is_shown_in_seconds_not_ticks() {
        assert_eq!(seconds(0, Locale::En), "0.0", "the start");
        assert_eq!(seconds(45, Locale::En), "1.5", "thirty ticks are one second");
        assert_eq!(seconds(600, Locale::En), "20.0", "a whole lifespan");
        assert_eq!(seconds(45, Locale::De), "1,5", "German writes a decimal comma");
    }

    #[test]
    fn numbers_and_shares_are_rounded_for_reading() {
        assert_eq!(number(0.256), "0.26", "two decimals");
        assert_eq!(percent(0.489), "49", "whole percent");
    }

    #[test]
    fn the_question_for_a_number_shows_what_was_typed() {
        assert!(
            entry(0, Locale::En).contains("? _"),
            "nothing typed yet: {}",
            entry(0, Locale::En)
        );
        assert!(entry(250, Locale::En).contains("250_"), "what stands there so far");
        assert!(entry(250, Locale::De).starts_with("Wie viele"), "in German too");
    }
}
