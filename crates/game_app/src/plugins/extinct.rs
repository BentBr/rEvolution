//! After an extinction: asks who founds the habitat anew - or does what the player
//! always wants - once, at the start of the generation that follows.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use infra_persistence::{AfterExtinction, Library};

use super::effects::Store;
use crate::lab::{Lab, Playback};
use crate::session::{founders_of, refound_lab};
use crate::shell::{ASK_FROM, Shell};
use crate::worker::Takeover;

/// Tells the shell what the player did to the experiment on screen: its history.
pub(crate) fn history(mut shell: ResMut<Shell>, lab: Option<Res<Lab>>) {
    let known = lab.as_ref().map_or(&[][..], |lab| lab.experiment().history());
    if shell.history.as_slice() != known {
        shell.history = known.to_vec();
    }
}

/// What a fast-forward that starts now does at an extinction: what the player would
/// be asked, or what they always answer.
pub(crate) fn takeover(shell: &Shell, library: &Library) -> Takeover {
    if !shell.wonders(ASK_FROM) {
        return Takeover::Never;
    }
    let Some(path) = library.latest_game() else { return Takeover::Never };
    match shell.settings.after_extinction {
        AfterExtinction::Ask => Takeover::Ask,
        AfterExtinction::Random => Takeover::Never,
        // A save that cannot be read takes nothing over: random founders, as always.
        AfterExtinction::LastSave => founders_of(&path)
            .map_or(Takeover::Never, |(from, founders)| Takeover::Always(from, founders)),
    }
}

/// Looks at an extinction of the experiment on screen. Waits while a tour is told or
/// a number is typed; a fast-forward has the lab to itself and is never interrupted.
pub(crate) fn ask(
    mut shell: ResMut<Shell>,
    lab: Option<ResMut<Lab>>,
    playback: Res<Playback>,
    store: Res<Store>,
) {
    let Some(mut lab) = lab else { return };
    if !lab.died_out() || playback.fast || playback.entry.is_some() || shell.tour.is_some() {
        return;
    }
    lab.heard();
    let extinctions = lab.experiment().chronicle().extinctions();
    // The folder is looked into only when a saved experiment could take over at all.
    let save = shell.wonders(extinctions).then(|| store.0.latest_game()).flatten();
    if let Some(path) = shell.died_out(extinctions, save)
        && let Err(notice) = refound_lab(&mut lab, &path)
    {
        shell.notice = Some(notice);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;

    use bevy::ecs::system::RunSystemOnce;
    use domain_experiment::{Experiment, ExperimentConfig};
    use domain_genetics::Genome;
    use domain_i18n::Locale;
    use infra_persistence::SaveGame;

    use super::*;
    use crate::shell::{Notice, Screen};

    /// An experiment nobody survives, watched by a player to whom everything is open.
    fn world(folder: &std::path::Path) -> World {
        let doomed = ExperimentConfig { lifespan_seconds: 0, ..ExperimentConfig::default() };
        let mut shell = Shell::unlocked(Locale::En, &doomed);
        shell.screen = Screen::Lab;
        let mut world = World::new();
        world.insert_resource(shell);
        world.insert_resource(Playback::default());
        world.insert_resource(Store(Library::new(folder)));
        world.insert_resource(Lab::new(1, doomed));
        world
    }

    fn on_screen(world: &World) -> Vec<Genome> {
        let lab = world.resource::<Lab>();
        lab.generation().evolies().iter().map(|evoly| evoly.genome().clone()).collect()
    }

    #[test]
    fn after_the_tenth_extinction_a_saved_experiment_can_take_over() {
        let folder =
            std::env::temp_dir().join(format!("revolution-extinct-{}", std::process::id()));
        let mut world = world(&folder);
        let die = |watched: &mut World, times: u32| {
            watched.resource_mut::<Lab>().skip(times);
            watched.run_system_once(ask).expect("the system runs");
        };

        die(&mut world, 10);
        assert_eq!(world.resource::<Shell>().screen, Screen::Lab, "no save: no question");
        assert!(!world.resource::<Lab>().died_out(), "but the extinction was looked at");

        let learnt =
            Experiment::new(ExperimentConfig { seed: 7, founders: 40, ..Default::default() });
        let founders = learnt.genomes().to_vec();
        let library = Library::new(&folder);
        library.save_game(&SaveGame::new("Learnt", learnt, None, BTreeSet::new())).expect("save");
        die(&mut world, 1);
        assert_eq!(world.resource::<Shell>().screen, Screen::Extinct, "now the game asks");
        assert_ne!(on_screen(&world), founders, "and random founders wait behind the question");

        let mut shell = world.resource_mut::<Shell>();
        shell.screen = Screen::Lab;
        shell.settings.after_extinction = AfterExtinction::LastSave;
        // A newer file that is no save: the load says so and the random founders stay.
        fs::write(folder.join("saves/zz-broken.revo"), b"not a save").expect("write");
        die(&mut world, 1);
        let notice = world.resource::<Shell>().notice.clone();
        assert!(matches!(notice, Some(Notice::LoadFailed(_))), "it is said: {notice:?}");
        assert_eq!(on_screen(&world).len(), 100, "random founders, as before");
        // What a fast-forward would do, asked at its start.
        let plan = |watched: &World| takeover(watched.resource::<Shell>(), &Library::new(&folder));
        assert_eq!(plan(&world), Takeover::Never, "the newest save cannot be read");
        fs::remove_file(folder.join("saves/zz-broken.revo")).expect("remove");
        world.resource_mut::<Playback>().fast = true;
        die(&mut world, 1);
        assert!(world.resource::<Lab>().died_out(), "a fast-forward is not interrupted");
        world.resource_mut::<Playback>().fast = false;
        world.run_system_once(ask).expect("the system runs");
        assert_eq!(on_screen(&world), founders, "always the save: its Evolies are on screen");
        assert_eq!(world.resource::<Shell>().screen, Screen::Lab, "without a question");
        // From now on they are the founders: they come back by themselves.
        die(&mut world, 2);
        let lab = world.resource::<Lab>();
        let kept = lab.experiment().founders().map(|chosen| chosen.evolies.clone());
        assert_eq!(kept, Some(founders.clone()), "after every further extinction too");
        assert!(!world.resource::<Lab>().died_out(), "and there is nothing left to ask");
        assert_eq!(
            plan(&world),
            Takeover::Always("Learnt".to_owned(), founders),
            "always the save: its Evolies, without asking"
        );
        world.resource_mut::<Shell>().settings.after_extinction = AfterExtinction::Ask;
        assert_eq!(plan(&world), Takeover::Ask, "or it stops to ask");
        world.resource_mut::<Shell>().settings.after_extinction = AfterExtinction::Random;
        assert_eq!(plan(&world), Takeover::Never, "or random founders, as always");
        drop(fs::remove_dir_all(&folder));
    }
}
