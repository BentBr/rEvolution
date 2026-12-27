//! After an extinction: asks who founds the habitat anew - or does what the player
//! always wants - once, at the start of the generation that follows.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use infra_persistence::Library;

use super::effects::Store;
use crate::lab::{Lab, Playback};
use crate::shell::{ASK_FROM, Screen, Shell};
use crate::worker::Takeover;

/// Tells the shell what the player did to the experiment on screen: its history.
pub(crate) fn history(mut shell: ResMut<Shell>, lab: Option<Res<Lab>>) {
    let known = lab.as_ref().map_or(&[][..], |lab| lab.experiment().history());
    if shell.history.as_slice() != known {
        shell.history = known.to_vec();
    }
    let founders = lab.as_ref().and_then(|lab| lab.experiment().founders());
    let founded = founders.map(|chosen| chosen.from.as_str());
    if shell.founded.as_deref() != founded {
        shell.founded = founded.map(str::to_owned);
    }
    // How far it is counts in the menus only: the shell is not told every generation
    // while the experiment runs.
    if let Some(lab) = lab.as_ref().filter(|_| shell.screen != Screen::Lab) {
        let experiment = lab.experiment();
        // A generation is under way: what is changed now counts from the one after it.
        let next = experiment.upcoming_generation().saturating_add(1);
        let seen = (experiment.chronicle().generations(), next);
        if shell.progress.seen() != seen {
            shell.progress.see(seen.0, seen.1);
        }
    }
}

/// What a fast-forward that starts now does at an extinction: stop for the question,
/// if there is one to ask.
pub(crate) fn takeover(shell: &Shell, library: &Library) -> Takeover {
    if !shell.wonders(ASK_FROM) {
        return Takeover::Never;
    }
    // An experiment that has its answer - chosen founders, or random ones for good -
    // reports no extinction to stop for.
    library.latest_game().map_or(Takeover::Never, |_| Takeover::Ask)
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
    shell.died_out(extinctions, save);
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
    use crate::session::refound_lab;
    use crate::shell::{Effect, Screen, UiAction};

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

        // What a fast-forward would do, asked at its start.
        let plan = |watched: &World| takeover(watched.resource::<Shell>(), &Library::new(&folder));
        world.resource_mut::<Shell>().screen = Screen::Lab;
        assert_eq!(plan(&world), Takeover::Ask, "there is a save: it stops to ask");
        world.resource_mut::<Playback>().fast = true;
        die(&mut world, 1);
        assert!(world.resource::<Lab>().died_out(), "a fast-forward is not interrupted");
        world.resource_mut::<Playback>().fast = false;
        world.run_system_once(ask).expect("the system runs");
        assert_eq!(world.resource::<Shell>().screen, Screen::Extinct, "asked once it is over");

        // The answer: the Evolies of the save. They stay the founders by themselves.
        let effects = world.resource_mut::<Shell>().apply(UiAction::Recolonise(true));
        let [Effect::Refound(path)] = effects.as_slice() else {
            panic!("the save founds the habitat anew: {effects:?}")
        };
        refound_lab(&mut world.resource_mut::<Lab>(), path).expect("the save is read");
        assert_eq!(on_screen(&world), founders, "its Evolies are on screen");
        die(&mut world, 2);
        let lab = world.resource::<Lab>();
        let kept = lab.experiment().founders().map(|chosen| chosen.evolies.clone());
        assert_eq!(kept, Some(founders), "after every further extinction too");
        assert!(!lab.died_out(), "and there is nothing left to ask");
        assert_eq!(world.resource::<Shell>().screen, Screen::Lab, "so no question");
        world.run_system_once(history).expect("the system runs");
        let founded = world.resource::<Shell>().founded.clone();
        assert_eq!(founded.as_deref(), Some("Learnt"), "the window knows whose they are");

        // Bug: "always the last save" was a setting of the game and took over the next
        // experiment too. Another experiment with random founders is asked afresh.
        world.insert_resource(Lab::new(
            2,
            ExperimentConfig { lifespan_seconds: 0, ..Default::default() },
        ));
        die(&mut world, 10);
        assert_eq!(world.resource::<Shell>().screen, Screen::Extinct, "it is asked again");
        assert_eq!(world.resource::<Lab>().experiment().founders(), None, "random founders");
        drop(fs::remove_dir_all(&folder));
    }
}
