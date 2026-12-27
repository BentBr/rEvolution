//! The survival chart of a running experiment: one column per generation, or per group
//! of generations once the history is longer than the chart is wide.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::bars::text;
use super::hud::{Slot, Warned};
use super::playback::Forward;
use super::theme::{EMBER, Icon, MIST, SHELL, WATER};
use super::widgets::{Kit, icon, line, rounded, survival_color};
use crate::lab::Lab;
use crate::readout::{self, Bar, COLUMNS};

/// A row the chart's bars stand in.
#[derive(Debug, Component)]
pub(crate) struct Chart;

/// The caption line and the bars of a survival chart.
pub(crate) fn chart_block(parent: &mut ChildSpawnerCommands, kit: &Kit, height: f32) {
    let block = Node {
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(6.0),
        ..default()
    };
    parent.spawn(block).with_children(|block| {
        let captions = Node { justify_content: JustifyContent::SpaceBetween, ..default() };
        block.spawn(captions).with_children(|captions| {
            captions.spawn(line(6.0)).with_children(|caption| {
                let sign = icon(kit, Icon::Warning, 14.0, EMBER);
                caption.spawn((Warned, sign)).insert(Node {
                    width: Val::Px(14.0),
                    height: Val::Px(14.0),
                    display: Display::None,
                    ..default()
                });
                caption.spawn(text(Slot::Caption, kit.fonts.text(15.0), MIST));
            });
            captions.spawn(text(Slot::Last, kit.fonts.strong(15.0), SHELL));
        });
        let chart = Node {
            height: Val::Px(height),
            padding: UiRect::all(Val::Px(4.0)),
            align_items: AlignItems::FlexEnd,
            column_gap: Val::Px(1.0),
            border_radius: rounded(8.0),
            ..default()
        };
        block.spawn((Chart, chart, BackgroundColor(WATER)));
    });
}

/// A chart column: its colour, its height in percent, and how much of that height the
/// worst generation of the column reached (the rest is drawn paler).
pub(crate) fn column(bar: Bar) -> (Color, f32, f32) {
    let clamp = |count: u64| u32::try_from(count).unwrap_or(u32::MAX);
    let color = if bar.worst.0 == 0 {
        EMBER
    } else {
        survival_color(clamp(bar.survivors), clamp(bar.capacity))
    };
    let share = bar.share();
    let solid = if share > 0.0 { (bar.low() / share).clamp(0.0, 1.0) } else { 1.0 };
    // Even an extinction leaves a mark: a column is never lower than a sliver.
    (color, (share * 100.0).max(5.0), solid * 100.0)
}

/// Redraws the charts when a generation was added or another experiment is on screen.
pub(crate) fn chart(
    mut commands: Commands,
    lab: Option<Res<Lab>>,
    forward: Option<Res<Forward>>,
    charts: Query<Entity, With<Chart>>,
    mut seen: Local<Option<(u32, u32)>>,
    mut drawn: Local<Vec<Bar>>,
) {
    let wanted = match (forward, lab) {
        (Some(forward), _) => {
            *seen = None;
            forward.summary.chart.clone()
        }
        (None, Some(lab)) => {
            let chronicle = lab.experiment().chronicle();
            let state = Some((lab.id(), chronicle.generations()));
            if *seen == state {
                return;
            }
            *seen = state;
            readout::chart(chronicle.records(), COLUMNS)
        }
        (None, None) => return,
    };
    if *drawn == wanted {
        return;
    }
    for chart in &charts {
        commands.entity(chart).despawn_related::<Children>().with_children(|chart| {
            for bar in &wanted {
                let (color, height, solid) = column(*bar);
                let node = Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    height: Val::Percent(height),
                    align_items: AlignItems::FlexEnd,
                    ..default()
                };
                chart.spawn((node, BackgroundColor(color.with_alpha(0.4)))).with_children(|pale| {
                    let part = Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(solid),
                        ..default()
                    };
                    pale.spawn((part, BackgroundColor(color)));
                });
            }
        });
    }
    *drawn = wanted;
}

#[cfg(test)]
mod tests {
    use super::super::theme::{EVOLY, KELP};
    use super::*;

    #[test]
    fn a_chart_column_is_coloured_by_how_it_went_and_never_vanishes() {
        let (none, sliver, _) = column(Bar { survivors: 0, capacity: 300, worst: (0, 100) });
        assert_eq!(none, EMBER, "nobody survived");
        assert!((sliver - 5.0).abs() < 0.01, "an extinction still leaves a sliver: {sliver}");
        let (some, half, solid) = column(Bar { survivors: 150, capacity: 300, worst: (50, 100) });
        assert_eq!(some, EVOLY, "some survived");
        assert!((half - 50.0).abs() < 0.01, "half the height: {half}");
        assert!((solid - 100.0).abs() < 0.01, "every generation alike: nothing pale: {solid}");
        let (all, full, _) = column(Bar { survivors: 300, capacity: 300, worst: (100, 100) });
        assert_eq!(all, KELP, "everybody survived, in every generation of the column");
        assert!((full - 100.0).abs() < 0.01, "the full height: {full}");
    }

    #[test]
    fn a_crash_inside_a_column_shows_in_its_colour_and_its_pale_part() {
        let (crash, height, solid) = column(Bar { survivors: 270, capacity: 300, worst: (0, 100) });
        assert_eq!(crash, EMBER, "one extinction among them marks the column");
        assert!((height - 90.0).abs() < 0.01, "the average keeps its height: {height}");
        assert!(solid < 0.01, "and nothing of it is solid: {solid}");
        let (dip, _, part) = column(Bar { survivors: 240, capacity: 300, worst: (40, 100) });
        assert_eq!(dip, EVOLY, "a dip is no extinction");
        assert!((part - 50.0).abs() < 0.01, "solid up to the worst generation: {part}");
    }
}
