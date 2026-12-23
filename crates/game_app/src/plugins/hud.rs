//! The panels around a running experiment: counters in a bar on top, the population or
//! the selected Evoly in a sidebar, the keys and the survival chart below the habitat.
//! Nothing is written over the habitat itself.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_chronicle::GenerationRecord;
use domain_i18n::Msg;
use domain_math::ratio;

use super::playback::Forward;
use super::stage::Insets;
use super::theme::{ABYSS, EVOLY, Fonts, HULL, MIST, SHELL, WATER};
use super::widgets::{rounded, survival_color};
use crate::lab::{Lab, Playback};
use crate::shell::{Screen, Shell};
use crate::texts;

/// Height of the bar on top, width of the sidebar and height of the controls, at the
/// designed window size.
const TOP: f32 = 52.0;
const SIDE: f32 = 400.0;
const BOTTOM: f32 = 104.0;
/// How many generations the survival chart looks back.
const CHARTED: usize = 100;
const CHART_HEIGHT: f32 = 56.0;

/// One block of text on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub(crate) enum Slot {
    /// The bar on top: generation, time and pace.
    Headline,
    /// The sidebar: counters and the census of population and survivors.
    Overview,
    /// The sidebar, below: the selected Evoly.
    Inspector,
    /// Over the habitat: the fast-forward counters.
    Fast,
    /// Below the habitat: a notice and the key hints.
    Hints,
}

/// Whether an experiment is on screen, alone or behind a dialog.
const fn on_run(screen: Screen) -> bool {
    matches!(screen, Screen::Lab | Screen::Pause | Screen::SaveDialog)
}

/// What the panels cover of a window drawn at the designed size.
pub(crate) const fn insets(screen: Screen) -> Insets {
    if on_run(screen) {
        Insets { top: TOP, right: SIDE, bottom: BOTTOM, left: 0.0 }
    } else {
        Insets { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 }
    }
}

/// What a slot says right now; empty means the slot is hidden.
pub(crate) fn slot_text(
    slot: Slot,
    shell: &Shell,
    lab: Option<&Lab>,
    playback: Playback,
    forward: Option<&str>,
) -> String {
    if shell.screen != Screen::Lab || (lab.is_none() && forward.is_none()) {
        return String::new();
    }
    let locale = shell.locale;
    let counters = |shown: &Lab| {
        let stats = texts::stats(shown, playback, locale);
        let (headline, rest) = stats.split_once('\n').unwrap_or((stats.as_str(), ""));
        (headline.to_owned(), rest.to_owned())
    };
    match (slot, lab) {
        (Slot::Headline, Some(lab)) if !playback.fast => counters(lab).0,
        (Slot::Overview, Some(lab)) if !playback.fast => {
            format!("{}\n\n{}", counters(lab).1, texts::census(lab, locale))
        }
        (Slot::Inspector, Some(lab)) if !playback.fast => texts::inspector(lab, locale),
        // The lab is with the worker thread: show the counters it reports.
        (Slot::Fast, _) if playback.fast => forward.map_or_else(
            || lab.map_or_default(|lab| texts::fast(lab, playback, locale)),
            str::to_owned,
        ),
        (Slot::Hints, _) => {
            let hint = playback
                .entry
                .map_or_else(|| Msg::KeysHint.text(locale).to_owned(), |n| texts::entry(n, locale));
            shell
                .notice
                .as_ref()
                .map_or_else(|| hint.clone(), |notice| format!("{}\n{hint}", notice.text(locale)))
        }
        (Slot::Headline | Slot::Overview | Slot::Inspector | Slot::Fast, _) => String::new(),
    }
}

/// One bar of the chart: how much of the capacity survived (0 to 1), and how it went.
pub(crate) fn bars(records: &[GenerationRecord]) -> Vec<(f32, Color)> {
    let from = records.len().saturating_sub(CHARTED);
    records
        .iter()
        .skip(from)
        .map(|record| {
            let share = ratio(record.survivors, record.capacity.max(1)).clamp(0.0, 1.0);
            (share, survival_color(record.survivors, record.capacity))
        })
        .collect()
}

/// How much of the lifespan is over, from 0 to 1.
pub(crate) fn life_share(lab: &Lab) -> f32 {
    let generation = lab.generation();
    ratio(generation.tick(), generation.lifecycle().lifespan_ticks.max(1)).clamp(0.0, 1.0)
}

/// A panel of the run; shown only while an experiment is on screen.
#[derive(Debug, Component)]
pub(crate) struct RunPanel;

/// The panel that hides the habitat while fast-forwarding.
#[derive(Debug, Component)]
pub(crate) struct FastPanel;

/// The filled part of the lifespan bar.
#[derive(Debug, Component)]
pub(crate) struct LifeBar;

/// The row the chart's bars stand in.
#[derive(Debug, Component)]
pub(crate) struct Chart;

fn panel(place: Node) -> Node {
    Node { position_type: PositionType::Absolute, ..place }
}

fn text(slot: Slot, font: TextFont, color: Color) -> impl Bundle {
    (slot, Text::new(""), font, TextColor(color))
}

pub(crate) fn setup(mut commands: Commands, fonts: Res<Fonts>) {
    let (zero, side) = (Val::Px(0.0), Val::Px(SIDE));
    let top = Node {
        top: zero,
        left: zero,
        right: side,
        height: Val::Px(TOP),
        padding: UiRect::horizontal(Val::Px(16.0)),
        align_items: AlignItems::Center,
        column_gap: Val::Px(18.0),
        ..default()
    };
    commands
        .spawn((RunPanel, panel(top), BackgroundColor(ABYSS), Visibility::Hidden))
        .with_children(|top| {
            top.spawn(text(Slot::Headline, fonts.display(18.0), SHELL));
            let track = Node {
                flex_grow: 1.0,
                height: Val::Px(8.0),
                border_radius: rounded(4.0),
                overflow: Overflow::clip(),
                ..default()
            };
            top.spawn((track, BackgroundColor(HULL))).with_children(|track| {
                let done = Node { height: Val::Percent(100.0), ..default() };
                track.spawn((LifeBar, done, BackgroundColor(EVOLY)));
            });
        });
    let sidebar = Node {
        top: zero,
        right: zero,
        bottom: zero,
        width: side,
        padding: UiRect::all(Val::Px(14.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(14.0),
        overflow: Overflow::clip(),
        ..default()
    };
    commands
        .spawn((RunPanel, panel(sidebar), BackgroundColor(HULL), Visibility::Hidden))
        .with_children(|sidebar| {
            // Gene lines carry arrows, which only the monospace font has.
            sidebar.spawn(text(Slot::Overview, super::font(12.0), SHELL));
            sidebar.spawn(text(Slot::Inspector, super::font(12.0), SHELL));
        });
    let bottom = Node {
        left: zero,
        right: side,
        bottom: zero,
        height: Val::Px(BOTTOM),
        padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
        column_gap: Val::Px(24.0),
        ..default()
    };
    commands
        .spawn((RunPanel, panel(bottom), BackgroundColor(ABYSS), Visibility::Hidden))
        .with_children(|bottom| {
            let hints = Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() };
            bottom.spawn(hints).with_children(|hints| {
                hints.spawn(text(Slot::Hints, fonts.text(14.0), MIST));
            });
            let chart = Node {
                width: Val::Px(440.0),
                height: Val::Px(CHART_HEIGHT),
                align_self: AlignSelf::Center,
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(1.0),
                flex_shrink: 0.0,
                ..default()
            };
            bottom.spawn((Chart, chart));
        });
    let fast = Node {
        top: Val::Px(TOP),
        left: zero,
        right: side,
        bottom: Val::Px(BOTTOM),
        padding: UiRect::all(Val::Px(32.0)),
        ..default()
    };
    commands
        .spawn((RunPanel, FastPanel, panel(fast), BackgroundColor(WATER), Visibility::Hidden))
        .with_children(|fast| {
            fast.spawn(text(Slot::Fast, fonts.display(30.0), SHELL));
        });
}

pub(crate) fn refresh(
    shell: Res<Shell>,
    lab: Option<Res<Lab>>,
    playback: Res<Playback>,
    forward: Option<Res<Forward>>,
    mut blocks: Query<(&Slot, &mut Text)>,
    mut panels: Query<(&mut Visibility, Has<FastPanel>), With<RunPanel>>,
    mut life: Query<&mut Node, With<LifeBar>>,
) {
    let running = on_run(shell.screen) && (lab.is_some() || forward.is_some());
    for (mut visibility, fast) in &mut panels {
        let shown = running && (!fast || playback.fast);
        let wanted = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
    let reported = forward.as_deref().map(|forward| forward.text.as_str());
    for (slot, mut text) in &mut blocks {
        let wanted = slot_text(*slot, &shell, lab.as_deref(), *playback, reported);
        if **text != wanted {
            **text = wanted;
        }
    }
    let share = lab.as_deref().map_or(0.0, life_share);
    for mut node in &mut life {
        let wanted = Val::Percent(share * 100.0);
        if node.width != wanted {
            node.width = wanted;
        }
    }
}

/// Redraws the chart when a generation was added or another experiment is on screen.
pub(crate) fn chart(
    mut commands: Commands,
    lab: Option<Res<Lab>>,
    charts: Query<Entity, With<Chart>>,
    mut drawn: Local<Option<(u32, u32)>>,
) {
    let Some(lab) = lab else { return };
    let chronicle = lab.experiment().chronicle();
    let state = Some((lab.id(), chronicle.generations()));
    if *drawn == state {
        return;
    }
    *drawn = state;
    let wanted = bars(chronicle.records());
    for chart in &charts {
        commands.entity(chart).despawn_related::<Children>().with_children(|chart| {
            for (share, color) in &wanted {
                // Even an extinction leaves a mark: a bar is never lower than a sliver.
                let height = (share * CHART_HEIGHT).max(3.0);
                let bar = Node { flex_grow: 1.0, height: Val::Px(height), ..default() };
                chart.spawn((bar, BackgroundColor(*color)));
            }
        });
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
                slot_text(slot, &shell(Screen::MainMenu), Some(&lab), Playback::default(), None),
                "",
                "{slot:?} in the menu"
            );
            assert_eq!(
                slot_text(slot, &shell(Screen::Pause), Some(&lab), Playback::default(), None),
                "",
                "{slot:?} when paused"
            );
            assert_eq!(
                slot_text(slot, &shell(Screen::Lab), None, Playback::default(), None),
                "",
                "{slot:?} without a lab"
            );
        }
    }

    #[test]
    fn watching_shows_overview_inspector_and_hints() {
        let (shell, lab) = (shell(Screen::Lab), lab());
        let text = |slot| slot_text(slot, &shell, Some(&lab), Playback::default(), None);
        assert!(text(Slot::Headline).starts_with("generation 1 |"), "the bar on top");
        assert!(!text(Slot::Headline).contains('\n'), "one line only: {}", text(Slot::Headline));
        assert!(text(Slot::Overview).starts_with("population 100 |"), "counters first");
        assert!(!text(Slot::Overview).contains("generation 1 |"), "the headline is not repeated");
        assert!(text(Slot::Overview).contains("Population now"), "then the census");
        assert_eq!(text(Slot::Inspector), "Click an Evoly to inspect it", "inspector hint");
        assert!(text(Slot::Hints).starts_with("Space pause"), "key hints");
        assert_eq!(text(Slot::Fast), "", "no fast-forward panel");
    }

    #[test]
    fn fast_forward_shows_only_its_counters_and_the_hints() {
        let (shell, lab) = (shell(Screen::Lab), lab());
        let fast = Playback { fast: true, ..Playback::default() };
        let text = |slot| slot_text(slot, &shell, Some(&lab), fast, None);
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
        let text = slot_text(Slot::Hints, &shell, Some(&lab()), Playback::default(), None);
        assert!(
            text.starts_with("Jedes Evoly hat Generation 42 überlebt\nLeertaste Pause"),
            "notice, then hints: {text}"
        );
    }

    #[test]
    fn while_the_lab_is_with_the_worker_its_counters_and_the_hints_are_shown() {
        let shell = shell(Screen::Lab);
        let fast = Playback { fast: true, ..Playback::default() };
        let text = |slot| slot_text(slot, &shell, None, fast, Some("generation 812"));
        assert_eq!(text(Slot::Fast), "generation 812", "what the worker reported");
        assert!(!text(Slot::Hints).is_empty(), "the keys still work, so they are still named");
        assert_eq!(text(Slot::Overview), "", "nothing to count or inspect without the lab");
        assert_eq!(text(Slot::Inspector), "", "no Evoly to inspect");
        let menu = self::shell(Screen::Pause);
        assert_eq!(
            slot_text(Slot::Fast, &menu, None, fast, Some("generation 812")),
            "",
            "and nothing outside the lab screen"
        );
    }

    #[test]
    fn the_panels_surround_the_habitat_only_while_an_experiment_is_on_screen() {
        for screen in [Screen::Lab, Screen::Pause, Screen::SaveDialog] {
            let covered = insets(screen);
            assert!(covered.top > 0.0 && covered.right > 0.0 && covered.bottom > 0.0, "{screen:?}");
            assert!(covered.left.abs() < f32::EPSILON, "{screen:?}: nothing on the west side");
        }
        for screen in [Screen::MainMenu, Screen::Setup, Screen::Creator] {
            assert_eq!(insets(screen), Insets::default(), "{screen:?} has no run panels");
        }
    }

    #[test]
    fn the_chart_shows_the_last_hundred_generations_by_how_they_went() {
        let record = |generation: u32, survivors: u32| GenerationRecord {
            generation,
            population: 100,
            capacity: 100,
            survivors,
            perished: 100 - survivors,
            eaten: 0,
        };
        assert!(bars(&[]).is_empty(), "nothing lived yet");
        let three = bars(&[record(1, 0), record(2, 37), record(3, 100)]);
        let shares: Vec<f32> = three.iter().map(|(share, _)| *share).collect();
        assert_eq!(shares, [0.0, 0.37, 1.0], "how much of the capacity survived");
        let colors: Vec<Color> = three.iter().map(|(_, color)| *color).collect();
        assert_eq!(
            colors,
            [super::super::theme::EMBER, EVOLY, super::super::theme::KELP],
            "nobody, some, everyone"
        );
        let many: Vec<GenerationRecord> = (1..=250).map(|n| record(n, n % 100)).collect();
        let shown = bars(&many);
        assert_eq!(shown.len(), CHARTED, "only the last hundred");
        assert!((shown[0].0 - 0.51).abs() < 1e-6, "starting with generation 151: {:?}", shown[0]);
    }

    #[test]
    fn the_lifespan_bar_fills_as_the_generation_ages() {
        let mut lab = lab();
        assert!(life_share(&lab).abs() < f32::EPSILON, "a newborn generation");
        let lifespan = lab.generation().lifecycle().lifespan_ticks;
        for _ in 0..lifespan / 2 {
            lab.tick();
        }
        assert!((life_share(&lab) - 0.5).abs() < 0.02, "half way: {}", life_share(&lab));
    }
}
