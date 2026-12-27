//! Carries out what the shell asked for: start, load, save, settings, quit.

use std::path::Path;

use bevy::prelude::*;
use infra_persistence::{Library, Settings};
use infra_store::Storefront;

use super::awards::Shop;
use super::market::Parting;
use super::menu::Pending;
use super::stage::palette;
use crate::lab::{Lab, Playback};
use crate::session::{
    delete_habitat, found_lab, load_lab, refound_lab, resettle_lab, save_habitat, save_lab,
    share_habitat, stirred,
};
use crate::shell::{Effect, Fault, Notice, Progress, Screen, Shell, Standing};
use crate::trade::{Farewell, offer_habitat, part};

/// The folder saves, habitats and settings live in.
#[derive(Debug, Resource)]
pub(crate) struct Store(pub(crate) Library);

impl Store {
    /// The library as of this moment: a habitat it writes carries today's date.
    pub(crate) fn today(&self) -> Library {
        self.0.dated(super::awards::now())
    }
}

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
    (store, mut shop, mut parting): (Res<Store>, ResMut<Shop>, ResMut<Parting>),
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
                        shell.progress = progress(&shell, &path, &loaded);
                        commands.insert_resource(loaded);
                        commands.insert_resource(Playback { paused: true, ..Playback::default() });
                        shell.screen = Screen::Lab;
                    }
                    Err(notice) => shell.notice = Some(notice),
                }
            }
            Effect::Save(name) => {
                if let Some(lab) = &lab {
                    let more = shell.saved(save_lab(&store.0, &name, lab));
                    // What waited for the save goes on with the next look.
                    pending.0.extend(more);
                }
            }
            Effect::SaveHabitat { .. }
            | Effect::ShareHabitat(_)
            | Effect::DeleteHabitat(_)
            | Effect::Unsubscribe { .. } => {
                habitats(effect, &mut shell, &store, shop.0.as_mut(), &mut parting.0);
            }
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

/// How far the experiment just read from `path` is, and what it is called.
fn progress(shell: &Shell, path: &Path, loaded: &Lab) -> Progress {
    let name =
        shell.saves.iter().find(|(known, _)| known == path).map(|(_, save)| save.name.clone());
    let experiment = loaded.experiment();
    Progress::loaded(name, experiment.chronicle().generations(), experiment.history().len())
}

/// What is done with a habitat of the player's own: saved, put out for others, removed.
fn habitats(
    effect: Effect,
    shell: &mut Shell,
    store: &Store,
    shop: &mut dyn Storefront,
    parting: &mut Vec<Farewell>,
) {
    match effect {
        Effect::SaveHabitat { name, description, habitat } => {
            shell.habitat_saved(save_habitat(&store.today(), &name, &description, &habitat));
        }
        Effect::ShareHabitat(name) if shell.at_a_store() => {
            shell.notice = Some(offer_habitat(&store.0, shop, &name, &palette()));
        }
        Effect::ShareHabitat(name) => share(shell, &store.0, &name),
        Effect::DeleteHabitat(name) => {
            shell.habitat_gone(delete_habitat(&store.0, &name, false));
        }
        // Without the store nobody can end a subscription: the habitat stays.
        Effect::Unsubscribe { name, .. } if !shell.at_a_store() => {
            shell.habitat_gone(Notice::HabitatStillHere(name, None));
        }
        Effect::Unsubscribe { name, item } => {
            // Pressed again while the store has not answered: one request is enough.
            if part(parting, item, name.clone()) {
                shop.unsubscribe(item);
            }
            // Said until the store answers: the habitat is still on its list.
            shell.notice = Some(Notice::HabitatParting(name));
        }
        _ => {}
    }
    // Read again at once: a habitat of one's own is an achievement, and one that is
    // gone is no longer on any list.
    shell.customs = store.0.habitats().unwrap_or_default();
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
    let stale = shell.creator.standing() == Standing::Unsaved;
    let (said, folder) = share_habitat(library, name, &palette(), stale);
    shell.notice = Some(said);
    if let Some(folder) = folder {
        let (program, before) = browser();
        let _shown = std::process::Command::new(program).args(before).arg(folder).spawn();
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
