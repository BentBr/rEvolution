//! rEvolution: watch a population of Evolies adapt, generation after generation.
//!
//! This crate is the only one that knows Bevy. It owns the window, playback
//! speed and HUD, and a headless mode that fast-forwards generations on the
//! command line. All rules of evolution live in the `domain_*` crates.

mod cli;
mod headless;
mod lab;
mod plugins;

use std::io::{self, Write};
use std::process::ExitCode;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use crate::cli::{Mode, Options};

const WINDOW_WIDTH: u32 = 1600;
const WINDOW_HEIGHT: u32 = 900;

fn run_window(options: &Options) {
    let window = Window {
        title: format!("rEvolution - {}", options.config.habitat.name()),
        resolution: WindowResolution::new(WINDOW_WIDTH, WINDOW_HEIGHT),
        ..default()
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
        .add_plugins((
            plugins::playback::plugin(options.config),
            plugins::view::plugin,
            plugins::hud::plugin,
            plugins::screenshot::plugin(options.screenshot.clone()),
        ))
        .run();
}

fn main() -> ExitCode {
    let outcome = match cli::parse(std::env::args().skip(1)) {
        Ok(options) => match options.mode {
            Mode::Help => writeln!(io::stdout(), "{}", cli::USAGE),
            Mode::Headless { generations } => headless::run(
                options.config,
                generations,
                options.save.as_deref(),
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
