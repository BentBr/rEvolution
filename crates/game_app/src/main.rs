//! rEvolution: watch a population of Evolies adapt, generation after generation.
//!
//! This crate is the only one that knows Bevy. It owns the window, the menus,
//! playback, the HUD and the habitat creator, and a headless mode that
//! fast-forwards generations on the command line. All rules of evolution live
//! in the `domain_*` crates.

// A release build on Windows is a program with a window and no console: started by a
// double click or from Steam, no terminal opens beside the game. A debug build keeps
// the console, for what the engine logs. What a release build prints (`--headless`,
// `--help`) is then only seen where its output is sent on, to a file or another program.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cli;
mod headless;
mod keep;
mod lab;
mod language;
mod lineage;
mod plugins;
mod reachable;
mod readout;
mod session;
mod shell;
mod sidebar;
mod soundtrack;
mod table;
mod texts;
mod trade;
mod turning;
mod worker;

use std::io::{self, Write};
use std::process::ExitCode;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use domain_i18n::Locale;
use infra_persistence::Library;

use crate::cli::{Mode, Options};
use crate::headless::Limit;
use crate::lab::Playback;
use crate::plugins::awards::Shop;
use crate::plugins::effects::Store;
use crate::plugins::menu::Pending;
use crate::plugins::pointer::Pointer;
use crate::shell::{Asked, Carrier, Screen, Shell, UiAction};

/// Where files go when the platform offers no data folder.
const FALLBACK_DATA_DIR: &str = "savegame";

/// The shell on its start screen, and the effects opening that screen asks for.
fn opening(options: &Options, library: &Library, system: Option<Locale>) -> (Shell, Pending) {
    let settings = language::settled(library.settings(), system);
    let locale = options.locale.unwrap_or(settings.locale);
    let mut shell = Shell::new(locale, &options.config);
    shell.settings = settings;
    shell.system = system;
    shell.asked = Asked { seed: options.seed_given, everything: options.unlocked };
    shell.achievements = library.achievements();
    shell.career = library.career();
    shell.customs = library.habitats().unwrap_or_default();
    shell.folder = library.root().display().to_string();
    let effects = match options.start {
        Screen::Lab => shell.apply(UiAction::Start),
        // A page over a running experiment: start one, then open the page from its pause.
        page @ (Screen::Pause | Screen::ExperimentSettings | Screen::Refound) => {
            let mut effects = shell.apply(UiAction::Start);
            shell.screen = Screen::Pause;
            if page != Screen::Pause {
                effects.extend(shell.apply(UiAction::Open(page)));
            }
            effects
        }
        // The two questions of a paused experiment, as the game would ask them: after
        // twelve generations nobody saved, and with one setting changed and not applied.
        Screen::Lose(_) => {
            let effects = shell.apply(UiAction::Start);
            shell.screen = Screen::Pause;
            shell.progress.see(12, 14);
            shell.apply(UiAction::Open(Screen::MainMenu));
            effects
        }
        Screen::Staged(_) => {
            let effects = shell.apply(UiAction::Start);
            shell.screen = Screen::Pause;
            shell.apply(UiAction::Open(Screen::ExperimentSettings));
            shell.apply(UiAction::Adjust(shell::Field::Lifespan, shell::Step::Up));
            shell.apply(UiAction::Cancel);
            effects
        }
        // The question after an extinction, as the lab would ask it: only with a save.
        Screen::Extinct => {
            let effects = shell.apply(UiAction::Start);
            shell.died_out(shell::ASK_FROM, library.latest_game());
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
    let (mut shell, pending) = opening(options, &library, language::of_the_system());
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
    // Steam, in a build for Steam that was started from it; otherwise no store.
    let shop = infra_store::connect();
    if shop.shares_habitats() {
        shell.carrier = Carrier::Store;
    }
    App::new()
        .add_plugins(assets)
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
        .insert_resource(shell)
        .insert_resource(pending)
        .insert_resource(Store(library))
        .insert_resource(Shop(shop))
        .init_resource::<Pointer>()
        .init_resource::<Playback>()
        .add_plugins((plugins::plugin, plugins::screenshot::plugin(options.screenshot.clone())))
        .run();
}

fn main() -> ExitCode {
    let outcome = match cli::parse(std::env::args().skip(1)) {
        Ok(options) => match options.mode {
            Mode::Help => writeln!(io::stdout(), "{}", cli::USAGE),
            Mode::AchievementTable => table::write(&mut io::stdout().lock()),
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
    if told(&outcome, &mut io::stderr()) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Whether all went well. What went wrong is written to `complaints`: a run without a
/// window has nowhere else to say why it stopped.
fn told(outcome: &io::Result<()>, complaints: &mut impl Write) -> bool {
    // A reader that has heard enough (`| head`) is no failure worth a word.
    if let Err(error) = outcome.as_ref().map_err(|error| (error.kind(), error))
        && error.0 != io::ErrorKind::BrokenPipe
    {
        // Best effort: if stderr is gone there is nobody left to tell.
        drop(writeln!(complaints, "{}", error.1));
    }
    outcome.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_build_on_windows_opens_no_terminal_and_a_debug_build_keeps_it() {
        // Bug: the released game opened a terminal window beside its own on Windows.
        let source = include_str!("main.rs");
        let wanted = concat!(
            "#![cfg_attr(all(windows, not(debug_assertions)), ",
            "windows_subsystem = \"windows\")]"
        );
        let lines: Vec<&str> = source.lines().filter(|line| line.starts_with("#![")).collect();
        assert_eq!(lines, [wanted], "the one attribute of the program, for release only");
    }

    #[test]
    fn the_questions_of_a_paused_experiment_open_from_the_command_line() {
        let root = std::env::temp_dir().join(format!("revo-asked-{}", std::process::id()));
        let library = Library::new(&root);
        for (name, wanted) in [
            ("lose", Screen::Lose(shell::Going::Menu)),
            ("staged", Screen::Staged(shell::Onward::Back)),
        ] {
            let options = cli::parse(["--unlocked", "--start", name].map(String::from).into_iter())
                .expect("flags");
            let (asked, _) = opening(&options, &library, None);
            assert_eq!(asked.screen, wanted, "--start {name} asks its question");
        }
        // A new player cannot save yet and is not asked: the menu is simply opened.
        let early = cli::parse(["--start", "lose"].map(String::from).into_iter()).expect("flags");
        let (unasked, _) = opening(&early, &library, None);
        assert_eq!(unasked.screen, Screen::MainMenu, "nothing to save, nothing to ask");
    }

    #[test]
    fn the_question_after_an_extinction_opens_from_the_command_line_only_with_a_save() {
        let root = std::env::temp_dir().join(format!("revo-extinct-{}", std::process::id()));
        let library = Library::new(&root);
        let options =
            cli::parse(["--unlocked", "--start", "extinct"].map(String::from).into_iter())
                .expect("flags");
        let (alone, _) = opening(&options, &library, Some(Locale::De));
        assert_eq!(alone.locale, Locale::De, "a first start speaks the language of the system");
        assert!(alone.settings.language_from_system, "and knows that nobody chose it");
        assert_eq!(alone.screen, Screen::Lab, "no save, nothing to ask: the experiment runs");
        let lab = lab::Lab::new(1, options.config.clone());
        let saved = session::save_lab(&library, "Trained", &lab);
        assert!(matches!(saved, shell::Notice::Saved(..)), "a save to take over: {saved:?}");
        let (asked, _) = opening(&options, &library, None);
        assert_eq!(asked.screen, Screen::Extinct, "with a save the question is asked");
        std::fs::remove_dir_all(&root).expect("clean up");
    }

    #[test]
    fn a_run_that_fails_says_why() {
        // Bug: a headless run that could not read or write its save ended with exit
        // code 1 and not a word.
        let mut said = Vec::new();
        let failed = Err(io::Error::new(io::ErrorKind::NotFound, "no such save: gone.revo"));
        assert!(!told(&failed, &mut said), "a failure stays a failure");
        assert_eq!(String::from_utf8_lossy(&said), "no such save: gone.revo\n", "and is named");
        let mut quiet = Vec::new();
        assert!(told(&Ok(()), &mut quiet), "a run that went well");
        assert!(quiet.is_empty(), "has nothing to complain about");
        let closed = Err(io::Error::from(io::ErrorKind::BrokenPipe));
        assert!(!told(&closed, &mut quiet), "a reader that stopped listening ends the run");
        assert!(quiet.is_empty(), "without a word: that is how pipes work");
    }
}
