//! What the heads-up display says: pure functions from the lab to translated text.

use domain_census::{Census, Spread};
use domain_experiment::TICKS_PER_SECOND;
use domain_i18n::{Locale, Msg};
use domain_math::{Vec2, ratio};

use crate::lab::{Lab, Playback};
use crate::lineage;

/// Thrust below this on both axes counts as standing still.
const REST: f32 = 0.05;
/// tan(22.5 degrees): below this ratio the smaller axis does not make a diagonal.
const DIAGONAL: f32 = 0.414;

/// `ticks` as seconds of simulated time with one decimal, in the way `locale` writes numbers.
pub(crate) fn seconds(ticks: u32, locale: Locale) -> String {
    format!("{:.1}", ratio(ticks, TICKS_PER_SECOND)).replace('.', Msg::DecimalPoint.text(locale))
}

pub(crate) fn number(value: f32) -> String {
    format!("{value:.2}")
}

pub(crate) fn percent(share: f32) -> String {
    format!("{:.0}", share * 100.0)
}

/// The compass direction of a thrust; north is up (`+y`), east is right (`+x`).
pub(crate) fn heading(thrust: Vec2) -> Msg {
    let (x, y) = (thrust.x, thrust.y);
    let (wide, tall) = (x.abs(), y.abs());
    if wide < REST && tall < REST {
        return Msg::HeadingRest;
    }
    let east_west = if x > 0.0 { Msg::HeadingE } else { Msg::HeadingW };
    let north_south = if y > 0.0 { Msg::HeadingN } else { Msg::HeadingS };
    if tall < wide * DIAGONAL {
        east_west
    } else if wide < tall * DIAGONAL {
        north_south
    } else {
        match (y > 0.0, x > 0.0) {
            (true, true) => Msg::HeadingNE,
            (true, false) => Msg::HeadingNW,
            (false, true) => Msg::HeadingSE,
            (false, false) => Msg::HeadingSW,
        }
    }
}

/// Arrows pointing where a thrust goes, as drawn on screen; a dot for standing still.
///
/// Always two characters wide so columns line up. A diagonal is two straight arrows:
/// the system fonts have no diagonal ones and would fall back to an emoji.
pub(crate) fn arrow(thrust: Vec2) -> &'static str {
    match heading(thrust) {
        Msg::HeadingN => "↑ ",
        Msg::HeadingNE => "↑→",
        Msg::HeadingE => "→ ",
        Msg::HeadingSE => "↓→",
        Msg::HeadingS => "↓ ",
        Msg::HeadingSW => "↓←",
        Msg::HeadingW => "← ",
        Msg::HeadingNW => "↑←",
        _ => "· ",
    }
}

/// One axis of a motor gene across a group: an arrow for where the average points, and
/// the average and range as strengths in that direction.
fn axis_line(spread: Spread, forward: &str, backward: &str, locale: Locale) -> String {
    let (arrow, mean, low, high) = if spread.mean < 0.0 {
        (backward, -spread.mean, -spread.max, -spread.min)
    } else {
        (forward, spread.mean, spread.min, spread.max)
    };
    Msg::TraitLine.with(locale, &[arrow, &number(mean), &number(low), &number(high)])
}

/// The counters: generation, population, last and best result, totals, the goal.
pub(crate) fn stats(lab: &Lab, playback: Playback, locale: Locale) -> String {
    let generation = lab.generation();
    let pace = if playback.paused {
        Msg::Paused.text(locale).to_owned()
    } else {
        format!("{}x", playback.speed.ticks())
    };
    let header = Msg::HudGeneration.with(
        locale,
        &[
            &lab.generation_number().to_string(),
            &seconds(generation.tick(), locale),
            &seconds(generation.lifecycle().lifespan_ticks, locale),
            &pace,
        ],
    );
    let population = Msg::HudPopulation.with(
        locale,
        &[&generation.evolies().len().to_string(), &generation.sheltered().to_string()],
    );
    [header, population, results(lab, locale)].join("\n")
}

/// Last and best generation, totals and the goal: what fast-forward shows as well.
pub(crate) fn results(lab: &Lab, locale: Locale) -> String {
    let chronicle = lab.experiment().chronicle();
    let last = chronicle.latest().map_or_else(
        || Msg::HudLastNone.text(locale).to_owned(),
        |record| {
            Msg::HudLast
                .with(locale, &[&record.survivors.to_string(), &record.population.to_string()])
        },
    );
    let best = chronicle.best().map_or_else(
        || Msg::HudBestNone.text(locale).to_owned(),
        |record| {
            let parts = [
                record.survivors.to_string(),
                record.population.to_string(),
                record.generation.to_string(),
            ];
            Msg::HudBest.with(locale, &[&parts[0], &parts[1], &parts[2]])
        },
    );
    let totals = Msg::HudTotals.with(
        locale,
        &[
            &chronicle.extinctions().to_string(),
            &chronicle.generations().to_string(),
            &chronicle.total_deaths().to_string(),
        ],
    );
    let adaptation = chronicle.total_adaptation().map_or_else(
        || Msg::HudAdaptationNone.text(locale).to_owned(),
        |reached| {
            Msg::HudAdaptation
                .with(locale, &[&reached.generation.to_string(), &reached.deaths.to_string()])
        },
    );
    [last, best, totals, adaptation].join("\n")
}

fn trait_line(name: Msg, spread: Spread, locale: Locale) -> String {
    Msg::TraitLine.with(
        locale,
        &[name.text(locale), &number(spread.mean), &number(spread.min), &number(spread.max)],
    )
}

fn census_lines(census: &Census, locale: Locale) -> Vec<String> {
    let mut lines = vec![
        trait_line(Msg::TraitVigor, census.vigor, locale),
        trait_line(Msg::TraitAggression, census.aggression, locale),
        trait_line(Msg::TraitAltruism, census.altruism, locale),
    ];
    lines.extend(census.loci.iter().enumerate().map(|(index, locus)| {
        let line = Msg::LocusLine.with(
            locale,
            &[
                &index.saturating_add(1).to_string(),
                arrow(Vec2::new(locus.east.mean, locus.north.mean)),
                &axis_line(locus.east, "→", "←", locale),
                &axis_line(locus.north, "↑", "↓", locale),
                &percent(locus.share.mean),
            ],
        );
        // Genomes can differ in length: say so where not everybody has the gene.
        if locus.carriers == 0 || locus.carriers >= census.count {
            line
        } else {
            let carriers = [locus.carriers.to_string(), census.count.to_string()];
            line + &Msg::LocusCarriers.with(locale, &[&carriers[0], &carriers[1]])
        }
    }));
    lines
}

/// The overall state: what the living population looks like, and who survived the last cull.
pub(crate) fn census(lab: &Lab, locale: Locale) -> String {
    let mut lines = vec![Msg::CensusPopulation.text(locale).to_owned()];
    if let Some(population) = lab.population_census() {
        lines.extend(census_lines(population, locale));
    }
    lines.push(String::new());
    match lab.experiment().survivor_census() {
        Some(survivors) => {
            lines.push(Msg::CensusSurvivors.with(locale, &[&survivors.count.to_string()]));
            lines.extend(census_lines(survivors, locale));
        }
        None => lines.push(Msg::CensusNoSurvivors.text(locale).to_owned()),
    }
    lines.join("\n")
}

/// Everything about the selected Evoly: where it is, what it is doing, its whole genome.
pub(crate) fn inspector(lab: &Lab, locale: Locale) -> String {
    let Some((index, evoly)) = lab.selected() else {
        return Msg::InspectHint.text(locale).to_owned();
    };
    if let Some(ancestor) = lineage::ancestor(lab, index, locale) {
        return ancestor;
    }
    let generation = lab.generation();
    let genome = evoly.genome();
    let action =
        evoly.action(generation.tick(), generation.lifecycle(), lab.experiment().habitat());
    let status = evoly.arrival_tick().map_or_else(
        || Msg::StatusRoaming.text(locale).to_owned(),
        |tick| Msg::StatusSheltered.with(locale, &[&seconds(tick, locale)]),
    );
    let mut lines = vec![
        Msg::InspectTitle.with(locale, &[&index.saturating_add(1).to_string()]),
        Msg::InspectPosition.with(
            locale,
            &[&format!("{:.0}", evoly.position().x), &format!("{:.0}", evoly.position().y)],
        ),
        status,
        Msg::InspectAction.with(
            locale,
            &[
                &action.gene_index.saturating_add(1).to_string(),
                &genome.motor().len().to_string(),
                &format!(
                    "{} {}",
                    arrow(action.thrust).trim_end(),
                    heading(action.thrust).text(locale)
                ),
                // Shown per second, like every other time in the window.
                &format!("{:.0}", action.pace * ratio(TICKS_PER_SECOND, 1)),
            ],
        ),
    ];
    if action.impeded {
        lines.push(Msg::InspectImpeded.text(locale).to_owned());
    }
    if let Some(note) = lab.experiment().ancestry(index) {
        lines.extend(lineage::note_lines(note, locale));
    }
    lines.extend(lineage::hint(lab, index, locale));
    lines.extend(lineage::genome_lines(genome, Some(action.gene_index), locale));
    lines.join("\n")
}

/// The fast-forward display: only the counters.
pub(crate) fn fast(lab: &Lab, playback: Playback, locale: Locale) -> String {
    let title = playback.left.map_or_else(
        || Msg::FastTitle.text(locale).to_owned(),
        |left| Msg::FastTitleCounted.with(locale, &[&left.to_string()]),
    );
    let generation = Msg::FastGeneration.with(locale, &[&lab.generation_number().to_string()]);
    [title, String::new(), generation, results(lab, locale)].join("\n")
}

/// The line that asks how many generations to fast-forward, with what was typed so far.
pub(crate) fn entry(typed: u32, locale: Locale) -> String {
    let shown = if typed == 0 { String::new() } else { typed.to_string() };
    Msg::FastEntry.with(locale, &[&shown])
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;

    use super::*;
    use crate::lab::Speed;

    fn lab() -> Lab {
        Lab::new(
            1,
            ExperimentConfig {
                habitat: HabitatId::OpenPlain.into(),
                founders: 10,
                lifespan_seconds: 1,
                ..ExperimentConfig::default()
            },
        )
    }

    #[test]
    fn a_fresh_lab_shows_generation_one_and_no_history() {
        let text = stats(&lab(), Playback::default(), Locale::En);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "generation 1 | 0.0 of 1.0 s | 1x", "header line");
        assert_eq!(lines[1], "population 10 | in refuge 0", "population line");
        assert_eq!(lines[2], "last generation: -", "no finished generation yet");
        assert_eq!(lines[3], "most survivors: -", "no best yet");
        assert_eq!(lines[4], "extinctions 0 | generations overall 0 | deaths 0", "totals");
        assert_eq!(lines[5], "total adaptation: not yet", "goal not reached");
    }

    #[test]
    fn pause_and_speed_are_shown() {
        let fast = Playback { speed: Speed::X10, ..Playback::default() };
        assert!(stats(&lab(), fast, Locale::En).contains("| 10x\n"), "speed");
        let paused = Playback { paused: true, ..fast };
        assert!(stats(&lab(), paused, Locale::En).contains("| paused\n"), "pause");
        assert!(stats(&lab(), paused, Locale::De).contains("| pausiert\n"), "pause in German");
    }

    #[test]
    fn finished_generations_show_up_as_last_and_best() {
        let mut lab = lab();
        lab.fast_forward(3);
        let text = stats(&lab, Playback::default(), Locale::En);
        assert!(
            text.contains("last generation: ") && text.contains(" of 10 survived"),
            "last: {text}"
        );
        assert!(text.contains("most survivors: ") && text.contains("overall)"), "best: {text}");
        assert!(text.contains("generations overall 3"), "totals: {text}");
    }

    #[test]
    fn an_extinction_restarts_the_generation_count_and_is_counted() {
        // Nobody can reach the refuge in a lifespan of zero ticks.
        let config =
            ExperimentConfig { lifespan_seconds: 0, founders: 10, ..ExperimentConfig::default() };
        let mut lab = Lab::new(1, config);
        lab.fast_forward(3);
        let text = stats(&lab, Playback::default(), Locale::En);
        assert!(text.starts_with("generation 1 |"), "every lineage starts at 1 again: {text}");
        assert!(
            text.contains("extinctions 3 | generations overall 3"),
            "and the extinctions are counted: {text}"
        );
    }

    #[test]
    fn the_census_describes_population_and_survivors() {
        // Long enough a lifespan for random founders to reach the refuge now and then.
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 30,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        let before = census(&lab, Locale::En);
        assert!(before.starts_with("Population now"), "population block first: {before}");
        assert!(
            before.contains("vigor ") && before.contains("gene 4 "),
            "traits and all four loci: {before}"
        );
        let locus = before.lines().find(|line| line.starts_with("gene 1 ")).unwrap_or_default();
        assert!(
            (locus.contains("→ ") || locus.contains("← "))
                && (locus.contains("↑ ") || locus.contains("↓ ")),
            "each axis is shown as an arrow: {locus}"
        );
        assert!(!before.contains("east") && !before.contains("north"), "no words for it: {before}");
        assert!(
            before.ends_with("Survivors of the last generation: none"),
            "nobody culled yet: {before}"
        );
        let found = (0..40).any(|_| {
            lab.fast_forward(1);
            lab.experiment().survivor_census().is_some()
        });
        assert!(found, "somebody survives on the open plain within 40 generations");
        let after = census(&lab, Locale::De);
        assert!(
            after.contains("Überlebende der letzten Generation ("),
            "survivor block in German: {after}"
        );
        assert!(after.matches("Vitalität").count() == 2, "traits for both groups: {after}");
    }

    #[test]
    fn the_inspector_asks_for_a_click_until_an_evoly_is_selected() {
        assert_eq!(inspector(&lab(), Locale::En), "Click an Evoly to inspect it", "hint");
        assert_eq!(
            inspector(&lab(), Locale::De),
            "Evoly anklicken, um es zu untersuchen",
            "hint in German"
        );
    }

    #[test]
    fn the_inspector_shows_state_action_and_the_whole_genome() {
        let mut lab = lab();
        let target = lab.generation().evolies()[4].position();
        lab.select_at(target, 3.0);
        let text = inspector(&lab, Locale::En);
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[0].starts_with("Evoly #"), "title: {text}");
        assert!(lines[1].starts_with("position "), "position: {text}");
        assert_eq!(lines[2], "status: roaming", "newborns are in the nursery, not the refuge");
        assert!(lines[3].starts_with("now: gene 1 of 4, heading "), "current action: {text}");
        assert!(
            text.contains("vigor ") && text.contains("aggression ") && text.contains("altruism "),
            "traits: {text}"
        );
        assert_eq!(text.matches("% of life").count(), 4, "one line per motor gene: {text}");
        let gene =
            lines.iter().find(|line| line.starts_with("> gene")).copied().unwrap_or_default();
        for direction in ["← ", "→ ", "↑ ", "↓ "] {
            assert!(gene.contains(direction), "{direction} is shown with its strength: {gene}");
        }
        let thrust = lab.selected().map(|(_, evoly)| evoly.genome().motor()[0].thrust()).unwrap();
        assert!(
            lines[3].contains(&format!("heading {} ", arrow(thrust).trim_end())),
            "the current heading as an arrow: {text}"
        );
        assert_eq!(
            text.matches("> gene").count(),
            1,
            "exactly one gene is marked as active: {text}"
        );
    }

    #[test]
    fn fast_forward_shows_only_counters() {
        let mut lab = lab();
        lab.fast_forward(2);
        let text = fast(&lab, Playback::default(), Locale::En);
        assert!(text.starts_with("Fast-forward"), "title: {text}");
        let calculating = format!("\ngeneration {}\n", lab.generation_number());
        assert!(text.contains(&calculating), "the generation being calculated: {text}");
        assert!(text.contains("generations overall 2"), "two generations were simulated: {text}");
        assert!(
            text.contains("last generation: ") && text.contains("most survivors: "),
            "survivor counts: {text}"
        );
        assert!(!text.contains("tick"), "no per-tick detail: {text}");
    }

    #[test]
    fn headings_follow_the_compass() {
        let cases = [
            (0.0, 0.0, Msg::HeadingRest),
            (0.02, -0.03, Msg::HeadingRest),
            (1.0, 0.0, Msg::HeadingE),
            (-0.5, 0.1, Msg::HeadingW),
            (0.0, 0.8, Msg::HeadingN),
            (0.1, -0.9, Msg::HeadingS),
            (0.5, 0.5, Msg::HeadingNE),
            (-0.5, 0.6, Msg::HeadingNW),
            (0.7, -0.6, Msg::HeadingSE),
            (-0.3, -0.3, Msg::HeadingSW),
        ];
        for (x, y, expected) in cases {
            assert_eq!(heading(Vec2::new(x, y)), expected, "thrust ({x}, {y})");
        }
    }

    #[test]
    fn arrows_point_where_the_thrust_goes() {
        let cases = [
            (0.0, 0.0, "· "),
            (1.0, 0.0, "→ "),
            (-0.5, 0.1, "← "),
            (0.0, 0.8, "↑ "),
            (0.1, -0.9, "↓ "),
            (0.5, 0.5, "↑→"),
            (-0.5, 0.6, "↑←"),
            (0.7, -0.6, "↓→"),
            (-0.3, -0.3, "↓←"),
        ];
        for (x, y, expected) in cases {
            let shown = arrow(Vec2::new(x, y));
            assert_eq!(shown, expected, "thrust ({x}, {y})");
            assert_eq!(shown.chars().count(), 2, "always two characters wide: {shown:?}");
            assert!(
                shown.chars().all(|sign| "↑↓←→· ".contains(sign)),
                "only signs the system fonts have: {shown:?}"
            );
        }
    }

    #[test]
    fn an_axis_points_where_the_average_goes_and_gives_strengths_in_that_direction() {
        let eastward = Spread { min: 0.5, mean: 0.63, max: 0.72 };
        assert_eq!(
            axis_line(eastward, "→", "←", Locale::En),
            "→ 0.63 (0.50 - 0.72)",
            "a positive average keeps its numbers"
        );
        let southward = Spread { min: -0.62, mean: -0.55, max: -0.47 };
        assert_eq!(
            axis_line(southward, "↑", "↓", Locale::En),
            "↓ 0.55 (0.47 - 0.62)",
            "a negative average turns the arrow and the range around"
        );
        let mixed = Spread { min: -0.14, mean: -0.02, max: 0.06 };
        assert_eq!(
            axis_line(mixed, "→", "←", Locale::En),
            "← 0.02 (-0.06 - 0.14)",
            "a range across zero keeps the sign of those going the other way"
        );
    }

    #[test]
    fn the_inspector_tells_where_an_evoly_comes_from() {
        // Long enough a lifespan for random founders to reach the refuge now and then.
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 30,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        let first = lab.generation().evolies()[0].position();
        lab.select_at(first, 1.0);
        let founder = inspector(&lab, Locale::En);
        assert!(founder.contains("a founder: its genome is random"), "generation 1: {founder}");

        let survived = (0..40).any(|_| {
            lab.fast_forward(1);
            lab.experiment().survivor_census().is_some()
        });
        assert!(survived, "somebody survives on the open plain within 40 generations");
        // The first child of a survivor mutates; its second is the exact copy.
        let heir_at = lab.generation().evolies()[1].position();
        lab.select_at(heir_at, 1.0);
        let heir = inspector(&lab, Locale::En);
        assert!(heir.contains("line of founder #"), "the line is named: {heir}");
        assert!(heir.contains(": 1 generations, 0 of them with mutations"), "its length: {heir}");
        assert!(heir.contains("at birth: an exact copy of its parent"), "the second child: {heir}");
        let german = inspector(&lab, Locale::De);
        assert!(german.contains("Linie von Gründer #"), "in German: {german}");
    }

    #[test]
    fn the_census_says_how_many_carry_a_gene_when_genomes_differ_in_length() {
        use domain_genetics::{Genome, LocusCount};
        use domain_prng::Prng;
        let mut prng = Prng::from_seed(3);
        let short = Genome::random(LocusCount::new(1), &mut prng);
        let long = Genome::random(LocusCount::new(2), &mut prng);
        let census = Census::of([&short, &long, &short]).unwrap();
        let lines = census_lines(&census, Locale::En);
        assert!(!lines[3].contains("have it"), "everybody has gene 1: {}", lines[3]);
        assert!(lines[4].ends_with("% of life (1 of 3 have it)"), "gene 2: {}", lines[4]);
        let german = census_lines(&census, Locale::De);
        assert!(german[4].ends_with("(1 von 3 haben es)"), "in German: {}", german[4]);
    }

    #[test]
    fn time_is_shown_in_seconds_not_ticks() {
        assert_eq!(seconds(0, Locale::En), "0.0", "the start");
        assert_eq!(seconds(45, Locale::En), "1.5", "thirty ticks are one second");
        assert_eq!(seconds(600, Locale::En), "20.0", "a whole lifespan");
        assert_eq!(seconds(45, Locale::De), "1,5", "German writes a decimal comma");
        let mut lab = lab();
        for _ in 0..15 {
            lab.tick();
        }
        let header = stats(&lab, Playback::default(), Locale::De);
        assert!(header.starts_with("Generation 1 | 0,5 von "), "half a second in: {header}");
        assert!(!header.to_lowercase().contains("tick"), "no ticks on screen: {header}");
    }

    #[test]
    fn a_counted_fast_forward_says_how_many_generations_are_left() {
        let lab = lab();
        let counted = Playback { fast: true, left: Some(73), ..Playback::default() };
        let text = fast(&lab, counted, Locale::En);
        assert!(
            text.starts_with("Fast-forward: 73 more generations"),
            "the title counts down: {text}"
        );
        assert_eq!(
            entry(0, Locale::En),
            "Fast-forward how many generations? _ | Enter starts | Esc or 7 cancels",
            "nothing typed yet"
        );
        assert!(
            entry(250, Locale::De).starts_with("Wie viele Generationen vorspulen? 250_"),
            "what was typed is shown: {}",
            entry(250, Locale::De)
        );
    }
}
