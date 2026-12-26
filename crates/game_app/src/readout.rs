//! What the bars around a running experiment say: the counters on top, the survival
//! chart, and the summary shown while fast-forwarding. Pure: no engine.

use domain_chronicle::GenerationRecord;
use domain_experiment::{HabitatChoice, seed_text};
use domain_i18n::{Locale, Msg};
use domain_math::ratio;

use crate::lab::{Lab, Playback};
use crate::shell::preset_name;
use crate::texts::seconds;

/// The most columns the survival chart has; more generations share a column.
pub(crate) const COLUMNS: usize = 110;

/// A number with what it counts, as the bar on top shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tile {
    pub(crate) value: String,
    pub(crate) label: String,
}

/// The counters of the bar on top: habitat and seed, generation, who is in the
/// refuge, extinctions, deaths.
pub(crate) fn tiles(lab: &Lab, locale: Locale) -> [Tile; 5] {
    let experiment = lab.experiment();
    let chronicle = experiment.chronicle();
    let generation = lab.generation();
    let habitat = match &experiment.config().habitat {
        HabitatChoice::Preset(id) => preset_name(*id).text(locale).to_owned(),
        HabitatChoice::Custom { name, .. } => name.clone(),
    };
    let tile = |value: String, label: String| Tile { value, label };
    [
        tile(habitat, Msg::TopSeed.with(locale, &[&seed_text(experiment.config().seed)])),
        tile(
            Msg::TopGeneration.with(locale, &[&lab.generation_number().to_string()]),
            Msg::TopOverall.with(locale, &[&chronicle.generations().saturating_add(1).to_string()]),
        ),
        tile(
            Msg::TopRefuge.with(
                locale,
                &[&generation.sheltered().to_string(), &generation.evolies().len().to_string()],
            ),
            Msg::TopRefugeLabel.text(locale).to_owned(),
        ),
        tile(chronicle.extinctions().to_string(), Msg::TopExtinctions.text(locale).to_owned()),
        tile(chronicle.total_deaths().to_string(), Msg::TopDeaths.text(locale).to_owned()),
    ]
}

/// How far the generation is, and how fast it is played: "18.9 of 20.0 s | 3x".
pub(crate) fn life(lab: &Lab, playback: Playback, locale: Locale) -> String {
    let generation = lab.generation();
    let pace = if playback.paused {
        Msg::Paused.text(locale).to_owned()
    } else {
        format!("{}x", playback.speed.ticks())
    };
    let time = Msg::TopLife.with(
        locale,
        &[
            &seconds(generation.tick(), locale),
            &seconds(generation.lifecycle().lifespan_ticks, locale),
        ],
    );
    format!("{time} | {pace}")
}

/// How much of the lifespan is over, from 0 to 1.
pub(crate) fn life_share(lab: &Lab) -> f32 {
    let generation = lab.generation();
    ratio(generation.tick(), generation.lifecycle().lifespan_ticks.max(1)).clamp(0.0, 1.0)
}

/// The last and the best generation and whether total adaptation was reached.
pub(crate) fn results(lab: &Lab, locale: Locale) -> Vec<String> {
    let chronicle = lab.experiment().chronicle();
    let last = lab.last().map_or_else(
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
    let adaptation = chronicle.total_adaptation().map_or_else(
        || Msg::HudAdaptationNone.text(locale).to_owned(),
        |reached| {
            Msg::HudAdaptation
                .with(locale, &[&reached.generation.to_string(), &reached.deaths.to_string()])
        },
    );
    let mut lines = vec![last, best, adaptation];
    // What the survivors of the last generation carry; nothing to say after an extinction.
    if let (Some(census), Some(record)) = (lab.experiment().survivor_census(), lab.last()) {
        let average =
            format!("{:.1}", census.average_genes()).replace('.', Msg::DecimalPoint.text(locale));
        lines.push(Msg::HudGenes.with(locale, &[&average, &record.longest_genome.to_string()]));
    }
    lines
}

/// One column of the survival chart: the generations it stands for, added up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bar {
    pub(crate) survivors: u64,
    pub(crate) capacity: u64,
    /// The worst generation of the column: its survivors and its capacity. An average
    /// alone would hide a crash.
    pub(crate) worst: (u32, u32),
}

impl Bar {
    /// How much of the capacity survived, from 0 to 1.
    pub(crate) fn share(self) -> f32 {
        let clamp = |count: u64| u32::try_from(count).unwrap_or(u32::MAX);
        // Scaled down together, so that large sums keep their proportion.
        let scale = (self.capacity >> 31).saturating_add(1);
        let part = |count: u64| count.checked_div(scale).unwrap_or(0);
        let (survivors, capacity) = (part(self.survivors), part(self.capacity).max(1));
        ratio(clamp(survivors), clamp(capacity)).clamp(0.0, 1.0)
    }

    /// How much of the capacity survived in the worst generation of the column.
    pub(crate) fn low(self) -> f32 {
        ratio(self.worst.0, self.worst.1.max(1)).clamp(0.0, 1.0)
    }
}

/// The whole history in at most `columns` columns, oldest first: every generation
/// stands in exactly one column, so a long plateau stays a plateau and the climb
/// before it stays visible.
pub(crate) fn chart(records: &[GenerationRecord], columns: usize) -> Vec<Bar> {
    let columns = columns.max(1);
    let per_column = records.len().div_ceil(columns).max(1);
    records
        .chunks(per_column)
        .map(|chunk| Bar {
            survivors: chunk.iter().map(|record| u64::from(record.survivors)).sum(),
            capacity: chunk.iter().map(|record| u64::from(record.capacity)).sum(),
            worst: worst(chunk),
        })
        .collect()
}

/// The generation of `chunk` with the smallest share of survivors.
fn worst(chunk: &[GenerationRecord]) -> (u32, u32) {
    let share = |record: &&GenerationRecord| ratio(record.survivors, record.capacity.max(1));
    chunk
        .iter()
        .min_by(|a, b| share(a).total_cmp(&share(b)))
        .map_or((0, 0), |record| (record.survivors, record.capacity))
}

/// What stands above the chart: how many generations it shows, and the last result.
pub(crate) fn captions(lab: &Lab, locale: Locale) -> (String, String) {
    let chronicle = lab.experiment().chronicle();
    let caption = Msg::ChartCaption.with(locale, &[&chronicle.generations().to_string()]);
    let last = lab.last().map_or_default(|record| {
        Msg::ChartLast
            .with(locale, &[&record.survivors.to_string(), &record.population.to_string()])
    });
    (caption, last)
}

/// Everything the fast-forward screen shows. The lab is away with the worker then,
/// so this travels in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Summary {
    /// What is going on and how to stop it.
    pub(crate) title: String,
    /// The generation being run, as a headline.
    pub(crate) generation: String,
    pub(crate) lines: Vec<String>,
    pub(crate) tiles: Vec<Tile>,
    pub(crate) chart: Vec<Bar>,
    pub(crate) captions: (String, String),
}

/// The state of `lab` for the fast-forward screen; `left` generations are still to
/// run when it is a counted one.
pub(crate) fn summary(lab: &Lab, left: Option<u32>, locale: Locale) -> Summary {
    let title = left.map_or_else(
        || Msg::FastTitle.text(locale).to_owned(),
        |left| Msg::FastTitleCounted.with(locale, &[&left.to_string()]),
    );
    let [_, _, _, extinctions, deaths] = tiles(lab, locale);
    Summary {
        title,
        generation: Msg::FastGeneration.with(locale, &[&lab.generation_number().to_string()]),
        lines: results(lab, locale),
        tiles: vec![extinctions, deaths],
        chart: chart(lab.experiment().chronicle().records(), COLUMNS),
        captions: captions(lab, locale),
    }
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
                seed: 7,
                habitat: HabitatId::OpenPlain.into(),
                founders: 10,
                lifespan_seconds: 1,
                ..ExperimentConfig::default()
            },
        )
    }

    fn record(generation: u32, survivors: u32) -> GenerationRecord {
        GenerationRecord {
            mired: 0,
            longest_genome: 4,
            generation,
            population: 100,
            capacity: 100,
            survivors,
            perished: 100_u32.saturating_sub(survivors),
            eaten: 0,
        }
    }

    fn pairs(tiles: &[Tile]) -> Vec<(&str, &str)> {
        tiles.iter().map(|tile| (tile.value.as_str(), tile.label.as_str())).collect()
    }

    #[test]
    fn a_fresh_lab_shows_its_habitat_generation_one_and_no_history() {
        let lab = lab();
        assert_eq!(
            pairs(&tiles(&lab, Locale::En)),
            [
                ("Open Plain", "Seed 0000000007"),
                ("Generation 1", "1 overall"),
                ("0 of 10", "in the refuge"),
                ("0", "extinctions"),
                ("0", "deaths"),
            ],
            "the bar on top"
        );
        assert_eq!(
            results(&lab, Locale::En),
            ["last generation: -", "most survivors: -", "total adaptation: not yet"],
            "nothing happened yet"
        );
        assert_eq!(tiles(&lab, Locale::De)[2].label, "in der Zuflucht", "in German too");
    }

    #[test]
    fn finished_generations_and_extinctions_are_counted() {
        let mut lab = lab();
        lab.skip(2);
        let shown = tiles(&lab, Locale::En);
        let chronicle = lab.experiment().chronicle();
        assert_eq!(shown[1].label, "3 overall", "the third generation since the start");
        assert_eq!(shown[3].value, chronicle.extinctions().to_string(), "extinctions");
        assert_eq!(shown[4].value, chronicle.total_deaths().to_string(), "deaths");
        assert!(results(&lab, Locale::En)[0].ends_with("of 10 survived"), "the last result");
        let (caption, last) = captions(&lab, Locale::En);
        assert_eq!(caption, "Survivors, all 2 generations", "what the chart covers");
        assert!(last.ends_with("of 10 last time"), "and how the last one went: {last}");
    }

    #[test]
    fn time_and_pace_stand_beside_the_lifespan_bar() {
        let mut lab = lab();
        for _ in 0..15 {
            lab.tick();
        }
        let playback = Playback { speed: Speed::X3, ..Playback::default() };
        assert_eq!(life(&lab, playback, Locale::En), "0.5 of 1.0 s | 3x", "seconds, not ticks");
        assert_eq!(life(&lab, playback, Locale::De), "0,5 von 1,0 s | 3x", "German decimals");
        let paused = Playback { paused: true, ..playback };
        assert!(life(&lab, paused, Locale::En).ends_with("| paused"), "a pause is named");
        assert!((life_share(&lab) - 0.5).abs() < 0.01, "half of the lifespan is over");
    }

    #[test]
    fn a_short_history_gets_one_column_per_generation() {
        let records = [record(1, 0), record(2, 50), record(3, 100)];
        let bars = chart(&records, 110);
        assert_eq!(bars.len(), 3, "one column each");
        let shares: Vec<f32> = bars.iter().map(|bar| bar.share()).collect();
        assert!(shares[0] < 0.01 && (shares[1] - 0.5).abs() < 0.01, "as they went: {shares:?}");
        assert!((shares[2] - 1.0).abs() < 0.01, "all survived: {shares:?}");
        assert!(chart(&[], 110).is_empty(), "no history, no chart");
    }

    #[test]
    fn a_long_history_is_squeezed_and_keeps_its_climb_and_its_plateau() {
        // 100 generations climbing from nothing, then 1900 on a plateau near the top.
        let records: Vec<GenerationRecord> =
            (1..=2000).map(|n| record(n, if n <= 100 { n - 1 } else { 96 })).collect();
        let bars = chart(&records, 110);
        assert!(bars.len() <= 110, "never more columns than fit: {}", bars.len());
        let counted: u64 = bars.iter().map(|bar| bar.capacity).sum();
        assert_eq!(counted, 200_000, "every generation stands in exactly one column");
        let (first, last) = (bars[0].share(), bars[bars.len() - 1].share());
        assert!(first < 0.2, "the climb at the start is still there: {first}");
        assert!((last - 0.96).abs() < 0.01, "the plateau stands at its height: {last}");
        let flat = bars.iter().filter(|bar| (bar.share() - 0.96).abs() < 0.01).count();
        assert!(flat > 90, "and most columns are the plateau: {flat}");
    }

    #[test]
    fn a_column_of_very_many_generations_keeps_its_proportion() {
        let bar = Bar { survivors: 3 << 40, capacity: 4 << 40, worst: (3, 4) };
        assert!((bar.share() - 0.75).abs() < 0.001, "three quarters: {}", bar.share());
        let empty = Bar { survivors: 0, capacity: 0, worst: (0, 0) };
        assert!(empty.share().abs() < f32::EPSILON && empty.low().abs() < f32::EPSILON, "nothing");
    }

    #[test]
    fn a_crash_inside_a_column_is_not_hidden_by_the_average() {
        // 400 generations on a plateau, one extinction among them.
        let records: Vec<GenerationRecord> =
            (1..=400).map(|n| record(n, if n == 250 { 0 } else { 90 })).collect();
        let bars = chart(&records, 100);
        let crashed: Vec<&Bar> = bars.iter().filter(|bar| bar.low() < 0.01).collect();
        assert_eq!(crashed.len(), 1, "exactly the column with the extinction shows it");
        assert!(crashed[0].share() > 0.6, "though its average is high: {}", crashed[0].share());
        let calm = bars.iter().filter(|bar| (bar.low() - 0.9).abs() < 0.01).count();
        assert_eq!(calm, bars.len() - 1, "the others stay at the plateau");
    }

    #[test]
    fn the_fast_forward_summary_carries_what_the_screen_shows() {
        let mut lab = lab();
        lab.skip(3);
        let counted = summary(&lab, Some(40), Locale::En);
        assert!(counted.title.contains("40 more generations"), "what is left: {}", counted.title);
        assert_eq!(counted.generation, format!("generation {}", lab.generation_number()));
        assert_eq!(counted.lines, results(&lab, Locale::En), "the results so far");
        assert_eq!(pairs(&counted.tiles).len(), 2, "extinctions and deaths");
        assert_eq!(counted.chart.len(), 3, "the history so far");
        let open = summary(&lab, None, Locale::De);
        assert!(open.title.starts_with("Vorspulen: stoppt"), "until all survive: {}", open.title);
    }

    #[test]
    fn the_results_say_how_many_motor_genes_the_survivors_carry() {
        // A life long enough to cross the open plain.
        let roomy = ExperimentConfig {
            seed: 7,
            habitat: HabitatId::OpenPlain.into(),
            founders: 30,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, roomy);
        assert_eq!(results(&lab, Locale::En).len(), 3, "nobody survived anything yet");
        let mut tries = 0_u8;
        while lab.experiment().survivor_census().is_none() && tries < 60 {
            lab.skip(1);
            tries += 1;
        }
        let census = lab.experiment().survivor_census().cloned().unwrap();
        let longest = lab.experiment().chronicle().latest().unwrap().longest_genome;
        let average = format!("{:.1}", census.average_genes());
        assert_eq!(
            results(&lab, Locale::En).get(3),
            Some(&format!("motor genes of the survivors: {average} on average, {longest} at most")),
            "the fourth line, from the survivors of the last generation"
        );
        let german = results(&lab, Locale::De);
        assert!(
            german[3].contains(&average.replace('.', ",")),
            "with a decimal comma in German: {}",
            german[3]
        );
    }

    #[test]
    fn a_preserved_generation_is_the_last_one_the_panel_speaks_of() {
        // No temperament: the open plain is learnt, and mutation soon breaks it again.
        let calm = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            traits: domain_genetics::TraitImpact::NONE,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, calm);
        let full = (0..400).filter_map(|_| lab.skip(1)).find(GenerationRecord::is_total_adaptation);
        assert!(full.is_some(), "the open plain is adapted to within 400 generations");
        let lost = (0..300).filter_map(|_| lab.skip(1)).find(|record| !record.is_flawless());
        let lost = lost.expect("mutation breaks a full house within 300 generations");
        // Preserved while the next generation is already on screen: that one still
        // counts, then the full house is born again.
        lab.preserve(true);
        lab.skip(1);
        let again = lab.skip(1).expect("a generation");
        assert!(again.is_total_adaptation(), "the full house is back");
        let recorded = *lab.experiment().chronicle().latest().expect("recorded");
        assert_eq!(recorded.generation, lost.generation + 1, "the chronicle stands still");
        let all = again.population.to_string();
        assert_eq!(
            results(&lab, Locale::En).first().map(String::as_str),
            Some(format!("last generation: {all} of {all} survived").as_str()),
            "the panel names the generation just seen, not the last one recorded"
        );
        assert_eq!(
            captions(&lab, Locale::En).1,
            format!("{all} of {all} last time"),
            "the chart too"
        );
    }
}
