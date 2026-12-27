//! Command line parsing. Pure: takes the arguments, returns the options.

use std::path::PathBuf;

use domain_experiment::{ExperimentConfig, seed_from_text};
use domain_genetics::{LocusCount, MutationConfig, TraitImpact};
use domain_habitat::HabitatId;
use domain_i18n::Locale;

use crate::shell::Screen;

pub(crate) const USAGE: &str = "\
rEvolution - evolution simulator

USAGE: game_app [OPTIONS]

The window opens on the main menu. The experiment flags below preset the
New experiment form there, and define the experiment for --headless.

  --seed <SEED>      up to 10 letters and digits (default 0000000001); the same seed
                     replays the same evolution
  --habitat <NAME>   open-plain | the-mire | the-wall | chicane | the-island | the-maze |
                     tar-fields | the-gauntlet | the-labyrinth |
                     the-warren | the-catacombs | the-minotaur (default the-wall)
  --loci <N>         motor genes per Evoly, 1-100: the degrees of freedom (default 4)
  --lifespan <SECS>  length of one generation in seconds (default 20)
  --capacity <N>     carrying capacity: the largest population (default 100)
  --founders <N>     size of the founder population (default 100)
  --unlocked         (window) everything is open for this start, whatever was reached so
                     far: the game otherwise opens step by step (not stored)
  --mutation <R,S>   mutation rate and mutation step in percent (default 10,5)
  --traits <V,E,C,A> how much vitality, erraticism, community and aggression count, each
                     0-100 percent (default 100,100,100,100); 0,0,0,0 switches them off

  --headless <N>     simulate N generations without a window, print the chronicle
  --until-adapted    (headless) stop as soon as every Evoly of a full population survives;
                     N is then the most generations to try
  --save <FILE>      (headless) write the experiment to FILE; it can be loaded in the game
  --from <FILE>      (headless) found the experiment with the population of the saved
                     experiment FILE instead of random genomes
  --locale <CODE>    (window) en | de | fr | es | it | pt | nl | sv | pl | uk; default: the
                     language chosen in the settings
  --data-dir <DIR>   (window) folder for saves, habitats and settings
  --start <SCREEN>   (window) open on menu | setup | picker | load | lab | creator |
                     habitats | achievements | settings | credits (default menu);
                     pause | overview | founders: over a running experiment;
                     extinct: the question after an extinction (needs a save);
                     lose | staged: the questions before unsaved generations
                     are lost and before changed settings are left;
                     unsaved: the creator's question before unsaved changes are left
  --screenshot <FILE> (window) save a PNG of the window after a few seconds, then exit
  --achievement-table  print every achievement as a store lists it (JSON): its fixed
                     name, its pictures, title and description in every language
  --help             show this text

KEYS (experiment): Space pause | 1 2 3 4 5 8 9 = speed 1x 3x 5x 10x 20x 50x 100x
                   6 fast-forward until every Evoly survives
                   7 fast-forward a number of generations (type it, Enter starts)
                   click an Evoly | Up/Down its ancestors (with a family tree) | Esc menu";

/// What the process should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Window,
    Headless {
        generations: u32,
    },
    /// Print the achievements as a store wants them listed.
    AchievementTable,
    Help,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Options {
    pub(crate) mode: Mode,
    pub(crate) config: ExperimentConfig,
    /// Whether `--seed` was given: the setup form then keeps it.
    pub(crate) seed_given: bool,
    /// Whether a headless run stops as soon as every Evoly survives.
    pub(crate) until_adapted: bool,
    /// Where a headless run writes its save file, if anywhere.
    pub(crate) save: Option<PathBuf>,
    /// Whether everything is open in the window, whatever the player has done.
    pub(crate) unlocked: bool,
    /// The saved experiment whose population founds a headless run, if any.
    pub(crate) from: Option<PathBuf>,
    /// Where the windowed app writes one screenshot before exiting, if anywhere.
    pub(crate) screenshot: Option<PathBuf>,
    /// The language to show, overriding the stored setting.
    pub(crate) locale: Option<Locale>,
    /// Where saves, habitats and settings live, overriding the platform folder.
    pub(crate) data_dir: Option<PathBuf>,
    /// The screen the window opens on.
    pub(crate) start: Screen,
}

fn screen(name: &str) -> Option<Screen> {
    match name {
        "menu" => Some(Screen::MainMenu),
        "setup" => Some(Screen::Setup),
        "load" => Some(Screen::Load),
        "lab" => Some(Screen::Lab),
        "creator" => Some(Screen::Creator),
        "picker" => Some(Screen::HabitatPicker),
        "habitats" => Some(Screen::HabitatList),
        "achievements" => Some(Screen::Achievements),
        "settings" => Some(Screen::Settings),
        "credits" => Some(Screen::Credits),
        "overview" => Some(Screen::ExperimentSettings),
        "pause" => Some(Screen::Pause),
        "founders" => Some(Screen::Refound),
        "extinct" => Some(Screen::Extinct),
        "lose" => Some(Screen::Lose(crate::shell::Going::Menu)),
        "staged" => Some(Screen::Staged(crate::shell::Onward::Back)),
        "unsaved" => Some(Screen::Unsaved(crate::shell::Leaving::Back)),
        _ => None,
    }
}

fn number<T: std::str::FromStr>(flag: &str, value: Option<String>) -> Result<T, String> {
    let text = value.ok_or_else(|| format!("{flag} needs a value"))?;
    text.parse().map_err(|_| format!("{flag}: '{text}' is not a valid number"))
}

/// Four percentages from 0 to 100, separated by commas: how much vitality,
/// erraticism, community and aggression count.
/// Percentages from 0 to 100, separated by commas.
fn shares(text: &str) -> Option<Vec<f32>> {
    text.split(',')
        .map(|part| part.trim().parse::<f32>().ok().filter(|share| (0.0..=100.0).contains(share)))
        .collect()
}

fn trait_impact(text: &str) -> Option<TraitImpact> {
    let shares = shares(text)?;
    let [vitality, erraticism, community, aggression] = <[f32; 4]>::try_from(shares).ok()?;
    Some(TraitImpact {
        vitality: vitality / 100.0,
        erraticism: erraticism / 100.0,
        community: community / 100.0,
        aggression: aggression / 100.0,
    })
}

/// Parses the arguments after the program name.
pub(crate) fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        mode: Mode::Window,
        config: ExperimentConfig::default(),
        seed_given: false,
        save: None,
        from: None,
        unlocked: false,
        until_adapted: false,
        screenshot: None,
        locale: None,
        data_dir: None,
        start: Screen::MainMenu,
    };
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--help" | "-h" => options.mode = Mode::Help,
            "--achievement-table" => options.mode = Mode::AchievementTable,
            "--headless" => {
                options.mode = Mode::Headless { generations: number(&flag, args.next())? }
            }
            "--until-adapted" => options.until_adapted = true,
            "--unlocked" => options.unlocked = true,
            "--save" => {
                options.save = Some(PathBuf::from(args.next().ok_or("--save needs a value")?));
            }
            "--from" => {
                options.from = Some(PathBuf::from(args.next().ok_or("--from needs a value")?));
            }
            "--screenshot" => {
                options.screenshot =
                    Some(PathBuf::from(args.next().ok_or("--screenshot needs a value")?));
            }
            "--seed" => {
                let text = args.next().ok_or("--seed needs a value")?;
                options.config.seed = seed_from_text(&text).ok_or_else(|| {
                    format!("--seed: '{text}' is not a seed (up to 10 letters and digits)")
                })?;
                options.seed_given = true;
            }
            "--loci" => options.config.loci = LocusCount::new(number(&flag, args.next())?),
            "--lifespan" => options.config.lifespan_seconds = number(&flag, args.next())?,
            "--capacity" => {
                options.config.reproduction.carrying_capacity = number(&flag, args.next())?;
            }
            "--founders" => options.config.founders = number(&flag, args.next())?,
            "--traits" => {
                let text = args.next().ok_or("--traits needs a value")?;
                let traits = trait_impact(&text).ok_or_else(|| {
                    format!(
                        "--traits: '{text}' is not four numbers from 0 to 100, like 100,50,0,25"
                    )
                })?;
                options.config.traits = traits;
                options.config.reproduction.erraticism = traits.erraticism;
            }
            "--mutation" => {
                let text = args.next().ok_or("--mutation needs a value")?;
                let [rate, step] = shares(&text)
                    .and_then(|both| <[f32; 2]>::try_from(both).ok())
                    .ok_or_else(|| {
                    format!("--mutation: '{text}' is not two numbers from 0 to 100, like 10,5")
                })?;
                options.config.reproduction.mutation =
                    MutationConfig { rate: rate / 100.0, step: step / 100.0 };
            }
            "--habitat" => {
                let slug = args.next().ok_or("--habitat needs a value")?;
                options.config.habitat = HabitatId::from_slug(&slug)
                    .ok_or_else(|| format!("--habitat: unknown habitat '{slug}'"))?
                    .into();
            }
            "--locale" => {
                let code = args.next().ok_or("--locale needs a value")?;
                options.locale = Some(
                    Locale::from_code(&code)
                        .ok_or_else(|| format!("--locale: unknown language '{code}'"))?,
                );
            }
            "--data-dir" => {
                options.data_dir =
                    Some(PathBuf::from(args.next().ok_or("--data-dir needs a value")?));
            }
            "--start" => {
                let name = args.next().ok_or("--start needs a value")?;
                options.start =
                    screen(&name).ok_or_else(|| format!("--start: unknown screen '{name}'"))?;
            }
            unknown => return Err(format!("unknown argument '{unknown}'")),
        }
    }
    // The same bounds as in the setup: no flag asks for an experiment the game cannot be
    // set to (a lifespan of days, a population of millions).
    options.config.check().map_err(|flaw| flaw.to_string())?;
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(args: &[&str]) -> Result<Options, String> {
        parse(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn no_arguments_opens_the_window_with_defaults() {
        let options = parse_str(&[]).unwrap();
        assert_eq!(options.mode, Mode::Window, "default mode");
        assert_eq!(options.config, ExperimentConfig::default(), "default experiment");
        assert_eq!(options.save, None, "no save file unless asked");
        assert_eq!(options.start, Screen::MainMenu, "the window opens on the main menu");
        assert_eq!(
            (options.locale, options.data_dir),
            (None, None),
            "stored language, platform folder"
        );
    }

    #[test]
    fn every_flag_reaches_the_config() {
        let options = parse_str(&[
            "--headless",
            "500",
            "--seed",
            "42",
            "--habitat",
            "chicane",
            "--loci",
            "6",
            "--lifespan",
            "30",
            "--capacity",
            "250",
            "--founders",
            "50",
        ])
        .unwrap();
        assert_eq!(options.mode, Mode::Headless { generations: 500 }, "headless with a count");
        assert_eq!(options.config.seed, 4 * 36 + 2, "the seed as written: base 36");
        assert!(options.seed_given, "and the form will keep it");
        assert_eq!(options.config.habitat, HabitatId::Chicane.into(), "habitat");
        assert_eq!(options.config.loci, LocusCount::new(6), "loci");
        assert_eq!(options.config.lifespan_seconds, 30, "lifespan");
        assert_eq!(options.config.reproduction.carrying_capacity, 250, "capacity");
        assert_eq!(options.config.founders, 50, "founders");
    }

    #[test]
    fn traits_takes_four_percentages() {
        let options = parse_str(&["--traits", "100, 50,0,12.5"]).unwrap();
        let traits = options.config.traits;
        assert!((traits.vitality - 1.0).abs() < f32::EPSILON, "vitality");
        assert!((traits.erraticism - 0.5).abs() < f32::EPSILON, "erraticism");
        assert!(traits.community.abs() < f32::EPSILON, "community");
        assert!((traits.aggression - 0.125).abs() < f32::EPSILON, "aggression");
        assert!(
            (options.config.reproduction.erraticism - 0.5).abs() < f32::EPSILON,
            "erraticism also counts for mutation"
        );
        for wrong in ["1,2,3", "1,2,3,4,5", "1,2,3,101", "-1,2,3,4", "a,b,c,d", ""] {
            assert!(
                parse_str(&["--traits", wrong]).unwrap_err().starts_with("--traits: "),
                "'{wrong}' is refused"
            );
        }
        assert_eq!(parse_str(&["--traits"]).unwrap_err(), "--traits needs a value", "no value");
    }

    #[test]
    fn save_takes_a_path_and_needs_one() {
        let options = parse_str(&["--headless", "5", "--save", "out/run.revo"]).unwrap();
        assert_eq!(options.save, Some(PathBuf::from("out/run.revo")), "save path");
        assert_eq!(
            parse_str(&["--save"]).unwrap_err(),
            "--save needs a value",
            "save without value"
        );
    }

    #[test]
    fn screenshot_takes_a_path_and_needs_one() {
        let options = parse_str(&["--screenshot", "shot.png"]).unwrap();
        assert_eq!(options.screenshot, Some(PathBuf::from("shot.png")), "screenshot path");
        assert_eq!(
            parse_str(&["--screenshot"]).unwrap_err(),
            "--screenshot needs a value",
            "missing value"
        );
    }

    #[test]
    fn window_flags_select_language_folder_and_start_screen() {
        let options =
            parse_str(&["--locale", "de", "--data-dir", "tmp/data", "--start", "creator"]).unwrap();
        assert_eq!(options.locale, Some(Locale::De), "language");
        assert_eq!(options.data_dir, Some(PathBuf::from("tmp/data")), "data folder");
        assert_eq!(options.start, Screen::Creator, "start screen");
        for (name, expected) in [
            ("menu", Screen::MainMenu),
            ("setup", Screen::Setup),
            ("load", Screen::Load),
            ("lab", Screen::Lab),
            ("habitats", Screen::HabitatList),
            ("achievements", Screen::Achievements),
            ("settings", Screen::Settings),
            ("credits", Screen::Credits),
            ("overview", Screen::ExperimentSettings),
            ("pause", Screen::Pause),
            ("founders", Screen::Refound),
            ("extinct", Screen::Extinct),
            ("lose", Screen::Lose(crate::shell::Going::Menu)),
            ("staged", Screen::Staged(crate::shell::Onward::Back)),
            ("unsaved", Screen::Unsaved(crate::shell::Leaving::Back)),
        ] {
            assert_eq!(parse_str(&["--start", name]).unwrap().start, expected, "--start {name}");
        }
        assert_eq!(
            parse_str(&["--locale", "xx"]).unwrap_err(),
            "--locale: unknown language 'xx'",
            "language"
        );
        assert_eq!(
            parse_str(&["--start", "moon"]).unwrap_err(),
            "--start: unknown screen 'moon'",
            "screen"
        );
        assert_eq!(
            parse_str(&["--start"]).unwrap_err(),
            "--start needs a value",
            "screen without value"
        );
        assert_eq!(
            parse_str(&["--locale"]).unwrap_err(),
            "--locale needs a value",
            "language without value"
        );
        assert_eq!(
            parse_str(&["--data-dir"]).unwrap_err(),
            "--data-dir needs a value",
            "folder without value"
        );
    }

    #[test]
    fn the_mire_is_a_habitat_on_the_command_line() {
        let options = parse_str(&["--habitat", "the-mire"]).unwrap();
        assert_eq!(options.config.habitat, HabitatId::TheMire.into(), "the-mire");
    }

    #[test]
    fn the_achievement_table_is_a_mode_and_the_help_names_it() {
        let mode = parse_str(&["--achievement-table"]).unwrap().mode;
        assert_eq!(mode, Mode::AchievementTable, "--achievement-table");
        assert!(USAGE.contains("--achievement-table"), "the help knows the flag");
    }

    #[test]
    fn help_is_a_mode() {
        assert_eq!(parse_str(&["--help"]).unwrap().mode, Mode::Help, "--help");
        assert_eq!(parse_str(&["-h"]).unwrap().mode, Mode::Help, "-h");
    }

    #[test]
    fn bad_input_is_rejected_with_a_reason() {
        assert_eq!(
            parse_str(&["--warp"]).unwrap_err(),
            "unknown argument '--warp'",
            "unknown flag"
        );
        assert_eq!(parse_str(&["--seed"]).unwrap_err(), "--seed needs a value", "missing value");
        assert_eq!(
            parse_str(&["--seed", "x-1"]).unwrap_err(),
            "--seed: 'x-1' is not a seed (up to 10 letters and digits)",
            "not a seed"
        );
        assert_eq!(
            parse_str(&["--seed", "ABCDEFGHIJK"]).unwrap_err(),
            "--seed: 'ABCDEFGHIJK' is not a seed (up to 10 letters and digits)",
            "too long"
        );
        assert_eq!(
            parse_str(&["--seed", "k3x9q2m7ab"]).map(|options| options.config.seed),
            Ok(seed_from_text("K3X9Q2M7AB").unwrap()),
            "letters and digits, any case"
        );
        assert!(!parse_str(&[]).unwrap().seed_given, "no seed asked for: the form picks one");
        assert_eq!(
            parse_str(&["--headless", "-3"]).unwrap_err(),
            "--headless: '-3' is not a valid number",
            "negative"
        );
        assert_eq!(
            parse_str(&["--habitat", "moon"]).unwrap_err(),
            "--habitat: unknown habitat 'moon'",
            "habitat"
        );
        assert_eq!(
            parse_str(&["--habitat"]).unwrap_err(),
            "--habitat needs a value",
            "habitat without value"
        );
    }

    #[test]
    fn out_of_range_loci_are_clamped() {
        assert_eq!(
            parse_str(&["--loci", "200"]).unwrap().config.loci,
            LocusCount::MAX,
            "clamped to the maximum"
        );
    }

    #[test]
    fn until_adapted_is_off_unless_asked_for() {
        assert!(!parse_str(&["--headless", "5"]).unwrap().until_adapted, "off by default");
        let options = parse_str(&["--headless", "900", "--until-adapted"]).unwrap();
        assert!(options.until_adapted, "switched on by the flag");
        assert_eq!(options.mode, Mode::Headless { generations: 900 }, "with its limit");
    }

    #[test]
    fn the_help_lists_every_key_on_an_aligned_line() {
        let keys: Vec<&str> =
            USAGE.lines().skip_while(|line| !line.starts_with("KEYS")).skip(1).collect();
        assert_eq!(keys.len(), 3, "three more lines of keys:\n{USAGE}");
        assert!(
            keys.iter().all(|line| line.starts_with("                   ")),
            "all indented under the first: {keys:?}"
        );
        assert!(USAGE.contains("7 fast-forward a number of generations"), "key 7 is explained");
        assert!(USAGE.contains("--until-adapted"), "and so is the headless option");
    }

    #[test]
    fn mutation_takes_a_rate_and_a_step_in_percent() {
        let mutation = parse_str(&["--mutation", "3, 1.5"]).unwrap().config.reproduction.mutation;
        assert!((mutation.rate - 0.03).abs() < 1e-6, "the rate: {}", mutation.rate);
        assert!((mutation.step - 0.015).abs() < 1e-6, "the step: {}", mutation.step);
        for wrong in ["3", "3,1,2", "3,x", "101,1", "-1,1"] {
            let error = parse_str(&["--mutation", wrong]).unwrap_err();
            assert!(error.contains("--mutation"), "'{wrong}' is refused by name: {error}");
        }
        assert!(parse_str(&["--mutation"]).is_err(), "it needs a value");
    }

    #[test]
    fn founders_from_a_save_and_the_open_game_are_asked_for_by_flag() {
        let plain = parse_str(&[]).unwrap();
        assert_eq!((plain.from, plain.unlocked), (None, false), "neither unless asked");
        let options = parse_str(&["--from", "old.revo", "--unlocked"]).unwrap();
        assert_eq!(options.from, Some(PathBuf::from("old.revo")), "the save to found from");
        assert!(options.unlocked, "everything open for this start");
        assert!(parse_str(&["--from"]).is_err(), "--from needs a file");
        for flag in ["--from", "--mutation", "--unlocked", "the-island", "tar-fields"] {
            assert!(USAGE.contains(flag), "the help names {flag}");
        }
        // Bug: The Minotaur could be asked for and was not in the help.
        for habitat in HabitatId::ALL {
            assert!(USAGE.contains(habitat.slug()), "the help names {}", habitat.slug());
        }
    }

    #[test]
    fn a_flag_cannot_ask_for_more_than_the_setup_allows() {
        for wrong in [["--lifespan", "100000"], ["--capacity", "5000000"], ["--founders", "3"]] {
            let error = parse_str(&wrong).unwrap_err();
            assert!(error.contains("out of range"), "{wrong:?} is refused: {error}");
        }
        assert!(parse_str(&["--lifespan", "120", "--capacity", "2000"]).is_ok(), "the bounds");
    }
}
