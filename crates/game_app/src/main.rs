//! rEvolution: watch a population of Evolies adapt, generation after generation.
//!
//! This crate is the only one that knows Bevy. It owns the window, the menus,
//! playback, the HUD and the habitat creator, and a headless mode that
//! fast-forwards generations on the command line. All rules of evolution live
//! in the `domain_*` crates.

mod cli;
mod headless;
mod keep;
mod lab;
mod lineage;
mod plugins;
mod reachable;
mod readout;
mod session;
mod shell;
mod sidebar;
mod soundtrack;
mod texts;
mod worker;

use std::io::{self, Write};
use std::process::ExitCode;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use infra_persistence::Library;

use crate::cli::{Mode, Options};
use crate::headless::Limit;
use crate::lab::Playback;
use crate::plugins::effects::Store;
use crate::plugins::menu::Pending;
use crate::plugins::pointer::Pointer;
use crate::shell::{Asked, Screen, Shell, UiAction};

/// Where files go when the platform offers no data folder.
const FALLBACK_DATA_DIR: &str = "savegame";

/// The shell on its start screen, and the effects opening that screen asks for.
fn opening(options: &Options, library: &Library) -> (Shell, Pending) {
    let settings = library.settings();
    let locale = options.locale.unwrap_or(settings.locale);
    let mut shell = Shell::new(locale, &options.config);
    shell.settings = settings;
    shell.asked = Asked { seed: options.seed_given, everything: options.unlocked };
    shell.achievements = library.achievements();
    shell.career = library.career();
    shell.customs = library.habitats().unwrap_or_default();
    shell.folder = library.root().display().to_string();
    let effects = match options.start {
        Screen::Lab => shell.apply(UiAction::Start),
        // A page over a running experiment: start one, then open the page from its pause.
        page @ (Screen::ExperimentSettings | Screen::Retune | Screen::Refound) => {
            let mut effects = shell.apply(UiAction::Start);
            shell.screen = Screen::Pause;
            effects.extend(shell.apply(UiAction::Open(page)));
            effects
        }
        screen => shell.apply(UiAction::Open(screen)),
    };
    (shell, Pending(effects))
}

fn run_window(options: &Options) {
    let library = options
        .data_dir
        .clone()
        .map(Library::new)
        .or_else(Library::in_platform_folder)
        .unwrap_or_else(|| Library::new(FALLBACK_DATA_DIR));
    // Files of another version cannot be read: they go, before anything is listed.
    // If that fails they simply stay unlisted.
    drop(library.discard_outdated());
    let (shell, pending) = opening(options, &library);
    let (width, height) = shell.settings.resolution;
    let window = Window {
        title: "rEvolution".to_owned(),
        resolution: WindowResolution::new(width, height),
        mode: plugins::display::window_mode(shell.settings.display),
        resize_constraints: plugins::display::smallest_window(),
        ..default()
    };
    // Pictures, fonts and music are compiled into the binary: the game is one file.
    let assets = EmbeddedAssetPlugin { mode: PluginMode::ReplaceDefault };
    App::new()
        .add_plugins(assets)
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
        .insert_resource(shell)
        .insert_resource(pending)
        .insert_resource(Store(library))
        .init_resource::<Pointer>()
        .init_resource::<Playback>()
        .add_plugins((plugins::plugin, plugins::screenshot::plugin(options.screenshot.clone())))
        .run();
}

fn main() -> ExitCode {
    let outcome = match cli::parse(std::env::args().skip(1)) {
        Ok(options) => match options.mode {
            Mode::Help => writeln!(io::stdout(), "{}", cli::USAGE),
            Mode::Headless { generations } => headless::run(
                &options.config,
                Limit { generations, until_adapted: options.until_adapted },
                (options.from.as_deref(), options.save.as_deref()),
                &mut io::stdout().lock(),
            ),
            Mode::Window => {
                run_window(&options);
                Ok(())
            }
        },
        Err(message) => {
            // Best effort: if stderr is gone there is nobody left to tell.
            drop(writeln!(io::stderr(), "{message}\n\n{}", cli::USAGE));
            return ExitCode::from(2);
        }
    };
    if outcome.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
