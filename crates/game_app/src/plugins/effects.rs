//! Carries out what the shell asked for: start, load, save, settings, quit.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use infra_persistence::{Library, Settings};

use super::menu::Pending;
use crate::lab::{Lab, Playback};
use crate::session::{load_lab, save_habitat, save_lab};
use crate::shell::{Effect, Notice, Screen, Shell};

/// The folder saves, habitats and settings live in.
#[derive(Debug, Resource)]
pub(crate) struct Store(pub(crate) Library);

pub(crate) fn perform(
    mut commands: Commands,
    mut pending: ResMut<Pending>,
    mut shell: ResMut<Shell>,
    store: Res<Store>,
    lab: Option<Res<Lab>>,
    mut exit: MessageWriter<AppExit>,
    mut labs_started: Local<u32>,
) {
    if pending.0.is_empty() {
        return;
    }
    for effect in std::mem::take(&mut pending.0) {
        match effect {
            Effect::Start(config) => {
                *labs_started = labs_started.saturating_add(1);
                commands.insert_resource(Lab::new(*labs_started, config));
                commands.insert_resource(Playback::default());
            }
            Effect::Load(path) => {
                *labs_started = labs_started.saturating_add(1);
                match load_lab(&path, *labs_started) {
                    Ok(loaded) => {
                        commands.insert_resource(loaded);
                        commands.insert_resource(Playback { paused: true, ..Playback::default() });
                        shell.screen = Screen::Lab;
                    }
                    Err(notice) => shell.notice = Some(notice),
                }
            }
            Effect::Save(name) => {
                if let Some(lab) = &lab {
                    shell.notice = Some(save_lab(&store.0, &name, lab));
                }
            }
            Effect::SaveHabitat(name, habitat) => {
                shell.notice = Some(save_habitat(&store.0, &name, &habitat));
            }
            Effect::SaveSettings => {
                if let Err(error) =
                    store.0.save_settings(Settings { locale: shell.locale, ..shell.settings })
                {
                    shell.notice = Some(Notice::SaveFailed(error.to_string()));
                }
            }
            Effect::ResetAchievements => {
                if let Err(error) = store.0.save_achievements(&shell.achievements) {
                    shell.notice = Some(Notice::SaveFailed(error.to_string()));
                }
            }
            Effect::RefreshLibrary => {
                shell.saves = store.0.games().unwrap_or_default();
                shell.customs = store.0.habitats().unwrap_or_default();
            }
            Effect::LeaveLab => commands.remove_resource::<Lab>(),
            Effect::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}
