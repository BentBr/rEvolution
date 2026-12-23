//! Command line parsing. Pure: takes the arguments, returns the options.

use std::path::PathBuf;

use domain_experiment::ExperimentConfig;
use domain_genetics::LocusCount;
use domain_habitat::HabitatId;

pub(crate) const USAGE: &str = "\
rEvolution - evolution simulator

USAGE: game_app [OPTIONS]

  --headless <N>     simulate N generations without a window, print the chronicle
  --save <FILE>      (headless) write chronicle and earned achievements to FILE as JSON
  --screenshot <FILE> (window) save a PNG of the window after a few seconds, then exit
  --seed <N>         random seed (default 1); the same seed replays the same evolution
  --habitat <NAME>   open-plain | the-wall | chicane (default the-wall)
  --loci <N>         motor genes per Evoly, 1-16: the degrees of freedom (default 4)
  --lifespan <SECS>  length of one generation in seconds (default 20)
  --capacity <N>     carrying capacity: the largest population (default 1000)
  --founders <N>     size of the founder population (default 100)
  --help             show this text

KEYS (window): Space pause | 1 2 3 4 5 = speed 1x 3x 5x 10x 20x";

/// What the process should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Window,
    Headless { generations: u32 },
    Help,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Options {
    pub(crate) mode: Mode,
    pub(crate) config: ExperimentConfig,
    /// Where a headless run writes its save file, if anywhere.
    pub(crate) save: Option<PathBuf>,
    /// Where the windowed app writes one screenshot before exiting, if anywhere.
    pub(crate) screenshot: Option<PathBuf>,
}

fn number<T: std::str::FromStr>(flag: &str, value: Option<String>) -> Result<T, String> {
    let text = value.ok_or_else(|| format!("{flag} needs a value"))?;
    text.parse().map_err(|_| format!("{flag}: '{text}' is not a valid number"))
}

/// Parses the arguments after the program name.
pub(crate) fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        mode: Mode::Window,
        config: ExperimentConfig::default(),
        save: None,
        screenshot: None,
    };
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--help" | "-h" => options.mode = Mode::Help,
            "--headless" => {
                options.mode = Mode::Headless { generations: number(&flag, args.next())? }
            }
            "--save" => {
                options.save = Some(PathBuf::from(args.next().ok_or("--save needs a value")?));
            }
            "--screenshot" => {
                options.screenshot =
                    Some(PathBuf::from(args.next().ok_or("--screenshot needs a value")?));
            }
            "--seed" => options.config.seed = number(&flag, args.next())?,
            "--loci" => options.config.loci = LocusCount::new(number(&flag, args.next())?),
            "--lifespan" => options.config.lifespan_seconds = number(&flag, args.next())?,
            "--capacity" => {
                options.config.reproduction.carrying_capacity = number(&flag, args.next())?;
            }
            "--founders" => options.config.founders = number(&flag, args.next())?,
            "--habitat" => {
                let slug = args.next().ok_or("--habitat needs a value")?;
                options.config.habitat = HabitatId::from_slug(&slug)
                    .ok_or_else(|| format!("--habitat: unknown habitat '{slug}'"))?;
            }
            unknown => return Err(format!("unknown argument '{unknown}'")),
        }
    }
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
        assert_eq!(options.config.seed, 42, "seed");
        assert_eq!(options.config.habitat, HabitatId::Chicane, "habitat");
        assert_eq!(options.config.loci, LocusCount::new(6), "loci");
        assert_eq!(options.config.lifespan_seconds, 30, "lifespan");
        assert_eq!(options.config.reproduction.carrying_capacity, 250, "capacity");
        assert_eq!(options.config.founders, 50, "founders");
    }

    #[test]
    fn save_takes_a_path_and_needs_one() {
        let options = parse_str(&["--headless", "5", "--save", "out/run.json"]).unwrap();
        assert_eq!(options.save, Some(PathBuf::from("out/run.json")), "save path");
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
            parse_str(&["--seed", "x"]).unwrap_err(),
            "--seed: 'x' is not a valid number",
            "not a number"
        );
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
            parse_str(&["--loci", "99"]).unwrap().config.loci,
            LocusCount::MAX,
            "clamped to the maximum"
        );
    }
}
