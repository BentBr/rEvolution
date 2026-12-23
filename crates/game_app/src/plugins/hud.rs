//! The heads-up display of a running experiment: counters, census, inspector, hints.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_i18n::Msg;

use crate::lab::{Lab, Playback};
use crate::shell::{Screen, Shell};
use crate::texts;

const TEXT_SIZE: f32 = 15.0;
const FAST_SIZE: f32 = 26.0;
const BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const EDGE: Val = Val::Px(10.0);

/// One block of text on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub(crate) enum Slot {
    /// Top left: counters and the census of population and survivors.
    Overview,
    /// Top right: the selected Evoly.
    Inspector,
    /// Centre: the fast-forward counters.
    Fast,
    /// Bottom left: a notice and the key hints.
    Hints,
}

/// What a slot says right now; empty means the slot is hidden.
pub(crate) fn slot_text(
    slot: Slot,
    shell: &Shell,
    lab: Option<&Lab>,
    playback: Playback,
) -> String {
    let Some(lab) = lab.filter(|_| shell.screen == Screen::Lab) else {
        return String::new();
    };
    let locale = shell.locale;
    match slot {
        Slot::Overview if !playback.fast => {
            format!("{}\n\n{}", texts::stats(lab, playback, locale), texts::census(lab, locale))
        }
        Slot::Inspector if !playback.fast => texts::inspector(lab, locale),
        Slot::Fast if playback.fast => texts::fast(lab, playback, locale),
        Slot::Hints => {
            let hint = playback
                .entry
                .map_or_else(|| Msg::KeysHint.text(locale).to_owned(), |n| texts::entry(n, locale));
            shell
                .notice
                .as_ref()
                .map_or_else(|| hint.clone(), |notice| format!("{}\n{hint}", notice.text(locale)))
        }
        Slot::Overview | Slot::Inspector | Slot::Fast => String::new(),
    }
}

fn block(slot: Slot, size: f32, place: Node) -> impl Bundle {
    let node =
        Node { position_type: PositionType::Absolute, padding: UiRect::all(Val::Px(8.0)), ..place };
    (slot, Text::new(""), super::font(size), node, BackgroundColor(BACKDROP), Visibility::Hidden)
}

pub(crate) fn setup(mut commands: Commands) {
    commands.spawn(block(Slot::Overview, TEXT_SIZE, Node { top: EDGE, left: EDGE, ..default() }));
    commands.spawn(block(Slot::Inspector, TEXT_SIZE, Node { top: EDGE, right: EDGE, ..default() }));
    commands.spawn(block(Slot::Hints, TEXT_SIZE, Node { bottom: EDGE, left: EDGE, ..default() }));
    commands.spawn(block(
        Slot::Fast,
        FAST_SIZE,
        Node { top: Val::Percent(30.0), left: Val::Percent(22.0), ..default() },
    ));
}

pub(crate) fn refresh(
    shell: Res<Shell>,
    lab: Option<Res<Lab>>,
    playback: Res<Playback>,
    mut blocks: Query<(&Slot, &mut Text, &mut Visibility)>,
) {
    for (slot, mut text, mut visibility) in &mut blocks {
        let wanted = slot_text(*slot, &shell, lab.as_deref(), *playback);
        let visible = if wanted.is_empty() { Visibility::Hidden } else { Visibility::Inherited };
        if *visibility != visible {
            *visibility = visible;
        }
        if **text != wanted {
            **text = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;
    use crate::shell::Notice;

    const SLOTS: [Slot; 4] = [Slot::Overview, Slot::Inspector, Slot::Fast, Slot::Hints];

    fn shell(screen: Screen) -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = screen;
        shell
    }

    fn lab() -> Lab {
        Lab::new(1, ExperimentConfig::default())
    }

    #[test]
    fn nothing_is_shown_outside_a_running_experiment() {
        let lab = lab();
        for slot in SLOTS {
            assert_eq!(
                slot_text(slot, &shell(Screen::MainMenu), Some(&lab), Playback::default()),
                "",
                "{slot:?} in the menu"
            );
            assert_eq!(
                slot_text(slot, &shell(Screen::Pause), Some(&lab), Playback::default()),
                "",
                "{slot:?} when paused"
            );
            assert_eq!(
                slot_text(slot, &shell(Screen::Lab), None, Playback::default()),
                "",
                "{slot:?} without a lab"
            );
        }
    }

    #[test]
    fn watching_shows_overview_inspector_and_hints() {
        let (shell, lab) = (shell(Screen::Lab), lab());
        let text = |slot| slot_text(slot, &shell, Some(&lab), Playback::default());
        assert!(text(Slot::Overview).starts_with("generation 1 |"), "counters first");
        assert!(text(Slot::Overview).contains("Population now"), "then the census");
        assert_eq!(text(Slot::Inspector), "Click an Evoly to inspect it", "inspector hint");
        assert!(text(Slot::Hints).starts_with("Space pause"), "key hints");
        assert_eq!(text(Slot::Fast), "", "no fast-forward panel");
    }

    #[test]
    fn fast_forward_shows_only_its_counters_and_the_hints() {
        let (shell, lab) = (shell(Screen::Lab), lab());
        let fast = Playback { fast: true, ..Playback::default() };
        let text = |slot| slot_text(slot, &shell, Some(&lab), fast);
        assert!(text(Slot::Fast).starts_with("Fast-forward"), "the counters");
        assert_eq!(text(Slot::Overview), "", "no overview");
        assert_eq!(text(Slot::Inspector), "", "no inspector");
        assert!(!text(Slot::Hints).is_empty(), "hints stay");
    }

    #[test]
    fn a_notice_is_shown_above_the_hints_in_the_chosen_language() {
        let mut shell = shell(Screen::Lab);
        shell.locale = Locale::De;
        shell.notice = Some(Notice::AllSurvived(42));
        let text = slot_text(Slot::Hints, &shell, Some(&lab()), Playback::default());
        assert!(
            text.starts_with("Jedes Evoly hat Generation 42 überlebt\nLeertaste Pause"),
            "notice, then hints: {text}"
        );
    }
}
