//! The switch that preserves a generation: what it says, pure.

use domain_i18n::{Locale, Msg};

use crate::lab::Lab;

/// The switch that preserves the generation seen last, or gives it back to nature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Keep {
    /// A generation is preserved right now.
    pub(crate) on: bool,
    /// What a press does, in words.
    pub(crate) label: String,
    /// That a generation is preserved, in words: nothing while none is.
    pub(crate) state: Option<String>,
    pub(crate) hint: String,
}

pub(crate) fn keep(lab: &Lab, locale: Locale) -> Keep {
    let on = lab.experiment().is_preserved();
    let label = if on { Msg::BackToNature } else { Msg::Preserve };
    Keep {
        on,
        label: label.text(locale).to_owned(),
        state: on.then(|| Msg::HistoryPreserved.text(locale).to_owned()),
        hint: Msg::PreserveHint.text(locale).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_opening::Step;

    use super::*;
    use crate::sidebar::{opened, sidebar};

    #[test]
    fn the_switch_says_what_a_press_does_and_opens_with_the_lineages() {
        let mut lab = Lab::new(1, ExperimentConfig::default());
        let nature = keep(&lab, Locale::En);
        assert_eq!((nature.on, nature.label.as_str()), (false, "Preserve"), "nature at first");
        assert_eq!(nature.state, None, "nothing is preserved: nothing says so");
        assert!(nature.hint.contains("exact copies"), "it explains itself: {}", nature.hint);
        lab.preserve(true);
        let kept = keep(&lab, Locale::En);
        assert_eq!((kept.on, kept.label.as_str()), (true, "Back to nature"), "preserved");
        assert_eq!(kept.state.as_deref(), Some("Generation preserved"), "and it says so");
        let early = opened(sidebar(&lab, Locale::En), Step::Mutation);
        assert_eq!(early.keep, None, "not before lineages open");
        assert!(opened(sidebar(&lab, Locale::En), Step::Lineage).keep.is_some(), "from then on");
    }
}
