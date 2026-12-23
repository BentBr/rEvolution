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

/// The question in front of the experiment: how many generations to skip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Question {
    pub(crate) title: String,
    pub(crate) ask: String,
    /// What was typed so far, with the mark where the next digit goes.
    pub(crate) typed: String,
    pub(crate) hint: String,
    pub(crate) start: String,
    pub(crate) cancel: String,
}

/// The question for a number of generations, with what was `typed` so far.
pub(crate) fn question(typed: u32, locale: Locale) -> Question {
    let digits = if typed == 0 { String::new() } else { typed.to_string() };
    let said = |text: Msg| text.text(locale).to_owned();
    Question {
        title: said(Msg::ControlSkip),
        ask: said(Msg::FastEntry),
        typed: format!("{digits}_"),
        hint: said(Msg::FastEntryHint),
        start: said(Msg::FastEntryStart),
        cancel: said(Msg::FastEntryCancel),
    }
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
        let empty = question(0, Locale::En);
        assert_eq!(empty.typed, "_", "nothing typed yet: only the mark");
        assert_eq!(empty.title, "Skip generations", "named like the button that opened it");
        assert!(empty.ask.starts_with("How many generations"), "what is asked: {}", empty.ask);
        assert_eq!((empty.start.as_str(), empty.cancel.as_str()), ("Start", "Cancel"), "buttons");
        assert!(empty.hint.contains("Enter") && empty.hint.contains("Esc"), "the keys do the same");
        assert_eq!(question(250, Locale::En).typed, "250_", "what stands there so far");
        let german = question(250, Locale::De);
        assert!(german.ask.starts_with("Wie viele"), "in German too");
        assert_eq!(german.cancel, "Abbrechen", "and its buttons");
    }
}
