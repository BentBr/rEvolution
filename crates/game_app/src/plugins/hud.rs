//! The heads-up display: one text block with the numbers that matter.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;

use crate::lab::{Lab, Playback};

#[derive(Debug, Component)]
struct HudText;

/// The HUD content for the current state of the lab.
fn hud_text(lab: &Lab, playback: Playback) -> String {
    let generation = lab.generation();
    let chronicle = lab.experiment().chronicle();
    let pace =
        if playback.paused { "paused".to_owned() } else { format!("{}x", playback.speed.ticks()) };
    let last = chronicle.latest().map_or_else(
        || "last generation: -".to_owned(),
        |record| format!("last generation: {} of {} survived", record.survivors, record.population),
    );
    let adaptation = chronicle.total_adaptation().map_or_else(
        || "total adaptation: not yet".to_owned(),
        |adaptation| {
            format!(
                "total adaptation: generation {} after {} deaths",
                adaptation.generation, adaptation.deaths
            )
        },
    );
    format!(
        "generation {} | tick {}/{} | {pace}\npopulation {} | in refuge {}\n{last}\ndeaths so far: {}\n{adaptation}",
        lab.generation_number(),
        generation.tick(),
        generation.lifecycle().lifespan_ticks,
        generation.evolies().len(),
        generation.sheltered(),
        chronicle.total_deaths(),
    )
}

fn setup(mut commands: Commands) {
    commands.spawn((
        HudText,
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));
}

fn refresh(lab: Res<Lab>, playback: Res<Playback>, mut texts: Query<&mut Text, With<HudText>>) {
    for mut text in &mut texts {
        **text = hud_text(&lab, *playback);
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, refresh);
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;

    use super::*;
    use crate::lab::Speed;

    fn lab() -> Lab {
        Lab::new(ExperimentConfig {
            habitat: HabitatId::OpenPlain,
            founders: 10,
            lifespan_seconds: 1,
            ..ExperimentConfig::default()
        })
    }

    #[test]
    fn a_fresh_lab_shows_generation_one_and_no_history() {
        let text = hud_text(&lab(), Playback::default());
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "generation 1 | tick 0/30 | 1x", "header line");
        assert_eq!(lines[1], "population 10 | in refuge 0", "population line");
        assert_eq!(lines[2], "last generation: -", "no finished generation yet");
        assert_eq!(lines[3], "deaths so far: 0", "no deaths yet");
        assert_eq!(lines[4], "total adaptation: not yet", "goal not reached");
    }

    #[test]
    fn pause_and_speed_are_shown() {
        assert!(
            hud_text(&lab(), Playback { speed: Speed::X10, paused: false }).contains("| 10x\n"),
            "speed"
        );
        assert!(
            hud_text(&lab(), Playback { speed: Speed::X10, paused: true }).contains("| paused\n"),
            "pause"
        );
    }

    #[test]
    fn a_finished_generation_shows_up_in_the_history() {
        let mut lab = lab();
        for _ in 0..31 {
            lab.tick();
        }
        let text = hud_text(&lab, Playback::default());
        assert!(text.starts_with("generation 2 | tick 0/30"), "rolled over: {text}");
        assert!(
            text.contains("last generation: ") && text.contains(" of 10 survived"),
            "history line: {text}"
        );
    }
}
