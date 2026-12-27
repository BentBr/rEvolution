//! Carries out what the shell asked for: start, load, save, settings, quit.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::window::FileDragAndDrop;
use infra_persistence::{Library, Settings};

use super::awards::Shop;
use super::menu::Pending;
use super::stage::palette;
use crate::lab::{Lab, Playback};
use crate::session::{
    found_lab, import_habitat, load_lab, refound_lab, resettle_lab, save_habitat, save_lab,
    share_habitat, stirred,
};
use crate::shell::{Effect, Fault, Notice, Screen, Shell};
use crate::trade::offer_habitat;

/// The folder saves, habitats and settings live in.
#[derive(Debug, Resource)]
pub(crate) struct Store(pub(crate) Library);

/// Reaches into the running experiment: other founders, other settings, another
/// habitat. Says what went wrong, if something did - then nothing has changed.
fn reach(lab: &mut Lab, effect: Effect) -> Result<(), Notice> {
    match effect {
        Effect::Refound(path) => refound_lab(lab, &path),
        Effect::Resettle(path) => resettle_lab(lab, &path),
        Effect::Unfound => {
            lab.unfound();
            Ok(())
        }
        Effect::AskNoMore => {
            lab.ask_no_more();
            Ok(())
        }
        Effect::Retune(wanted) => {
            lab.retune(&wanted);
            Ok(())
        }
        Effect::MoveTo(habitat) => {
            lab.move_to(habitat);
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(crate) fn perform(
    mut commands: Commands,
    mut pending: ResMut<Pending>,
    mut shell: ResMut<Shell>,
    (store, mut shop): (Res<Store>, ResMut<Shop>),
    mut lab: Option<ResMut<Lab>>,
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
            Effect::Found(config, path) => {
                *labs_started = labs_started.saturating_add(1);
                match found_lab(&path, *labs_started, config) {
                    Ok(founded) => {
                        commands.insert_resource(founded);
                        commands.insert_resource(Playback::default());
                    }
                    Err(notice) => {
                        shell.notice = Some(notice);
                        shell.running = None;
                        shell.screen = Screen::Setup;
                    }
                }
            }
            Effect::Refound(_)
            | Effect::Resettle(_)
            | Effect::Unfound
            | Effect::AskNoMore
            | Effect::Retune(_)
            | Effect::MoveTo(_) => {
                if let Some(lab) = &mut lab
                    && let Err(notice) = reach(lab, effect)
                {
                    shell.notice = Some(notice);
                }
            }
            Effect::Load(path) => {
                *labs_started = labs_started.saturating_add(1);
                match load_lab(&path, *labs_started) {
                    Ok(loaded) => {
                        shell.running = Some(loaded.experiment().config().clone());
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
            Effect::SaveHabitat { name, description, habitat } => {
                shell.notice = Some(save_habitat(&store.0, &name, &description, &habitat));
                // Read again at once: a habitat of one's own is an achievement.
                shell.customs = store.0.habitats().unwrap_or_default();
            }
            Effect::ShareHabitat(name) if shell.at_a_store() => {
                shell.notice = Some(offer_habitat(&store.0, shop.0.as_mut(), &name, &palette()));
            }
            Effect::ShareHabitat(name) => share(&mut shell, &store.0, &name),
            Effect::SaveSettings => {
                if let Err(error) =
                    store.0.save_settings(Settings { locale: shell.locale, ..shell.settings })
                {
                    shell.notice = Some(Notice::SaveFailed(Fault::from(&error)));
                }
            }
            Effect::SaveCareer => drop(store.0.save_career(&shell.career)),
            Effect::ResetAchievements => {
                let stored = store
                    .0
                    .save_achievements(&shell.achievements)
                    .and_then(|()| store.0.save_career(&shell.career));
                if let Err(error) = stored {
                    shell.notice = Some(Notice::SaveFailed(Fault::from(&error)));
                }
            }
            Effect::NewSeed => shell.form.reseed(entropy()),
            Effect::OpenLink(address) => {
                // A browser that does not open is nothing the game can mend.
                let (program, before) = browser();
                let _started =
                    std::process::Command::new(program).args(before).arg(address).spawn();
            }
            Effect::Copy(text) => {
                // Without a clipboard nothing was copied, and nothing is claimed.
                if arboard::Clipboard::new().and_then(|mut board| board.set_text(text)).is_err() {
                    shell.notice = None;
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

/// A number nobody can foresee, for the seed of a new experiment: the clock, stirred.
/// Only the seed comes from here; from the seed on everything is determined.
fn entropy() -> u64 {
    #[expect(
        clippy::disallowed_methods,
        reason = "the clock only picks the seed a new experiment is offered; the seed is a \
                  setting the player sees and can type, and everything follows from it alone"
    )]
    let now = std::time::SystemTime::now();
    let (seconds, nanos) = now
        .duration_since(std::time::UNIX_EPOCH)
        .map_or((0, 0), |since| (since.as_secs(), since.subsec_nanos()));
    stirred(seconds, nanos)
}

/// Puts a saved habitat out for others and shows the folder it lies in: from there
/// the file goes wherever it should.
fn share(shell: &mut Shell, library: &Library, name: &str) {
    let (said, folder) = share_habitat(library, name, &palette());
    shell.notice = Some(said);
    if let Some(folder) = folder {
        let (program, before) = browser();
        let _shown = std::process::Command::new(program).args(before).arg(folder).spawn();
    }
}

/// A file dropped on the window is a habitat of somebody else - where habitats are at
/// home. Anywhere else it is not looked at.
pub(crate) fn dropped(
    mut drops: MessageReader<FileDragAndDrop>,
    mut shell: ResMut<Shell>,
    store: Res<Store>,
) {
    for dropped in drops.read() {
        let FileDragAndDrop::DroppedFile { path_buf, .. } = dropped else { continue };
        if shell.takes_files() {
            shell.notice = Some(import_habitat(&store.0, path_buf));
            shell.customs = store.0.habitats().unwrap_or_default();
        }
    }
}

/// The program that shows an address in the browser on this system, and what it wants
/// before the address.
const fn browser() -> (&'static str, &'static [&'static str]) {
    if cfg!(target_os = "macos") {
        ("open", &[])
    } else if cfg!(target_os = "windows") {
        ("cmd", &["/C", "start", ""])
    } else {
        ("xdg-open", &[])
    }
}
