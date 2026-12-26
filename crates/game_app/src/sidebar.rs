//! What the sidebar of a running experiment shows: the population as a whole, the
//! selected Evoly, or one of its ancestors. Pure: the panel only draws this.

use domain_census::{Census, LocusSpread};
use domain_experiment::TICKS_PER_SECOND;
use domain_genetics::Genome;
use domain_i18n::{Locale, Msg};
use domain_math::{Vec2, ratio};
use domain_opening::{Feature, Step};

use crate::keep::{Keep, keep};
use crate::lab::Lab;
use crate::lineage;
use crate::readout::results;
use crate::texts::{heading, number, percent, seconds};

/// How hard a gene pushes west, east, north and south, each from 0 to 1.
pub(crate) type Pushes = [f32; 4];

/// One motor gene: of one Evoly, or the average of a group.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GeneRow {
    pub(crate) name: String,
    /// Its share of the lifespan, and whether it is the one steering right now.
    pub(crate) note: String,
    /// Where it pushes on balance: east and north.
    pub(crate) thrust: Vec2,
    pub(crate) pushes: Pushes,
    /// The same for the survivors of the last generation, in the population view.
    pub(crate) survivors: Option<Pushes>,
    pub(crate) active: bool,
    /// What the tooltip says about the row.
    pub(crate) hint: String,
}

/// One trait of the temperament, from 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TraitRow {
    pub(crate) name: String,
    pub(crate) value: f32,
    pub(crate) survivors: Option<f32>,
    /// What the tooltip says: what the trait does, and what the bar shows.
    pub(crate) hint: String,
}

/// The four traits in the order they are shown, each with what it does.
const TRAITS: [(Msg, Msg); 4] = [
    (Msg::TraitVitality, Msg::HintVitality),
    (Msg::TraitAggression, Msg::HintAggression),
    (Msg::TraitCommunity, Msg::HintCommunity),
    (Msg::TraitErraticism, Msg::HintErraticism),
];

/// The rows of the four traits from their values and, in the population view, those
/// of the last survivors. `bars` says what the bars of this view show.
fn trait_rows(values: [(f32, Option<f32>); 4], bars: Msg, locale: Locale) -> Vec<TraitRow> {
    TRAITS
        .into_iter()
        .zip(values)
        .map(|((name, does), (value, survivors))| TraitRow {
            name: name.text(locale).to_owned(),
            value,
            survivors,
            hint: format!("{} {}", does.text(locale), bars.text(locale)),
        })
        .collect()
}

/// The selected Evoly at a glance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Portrait {
    pub(crate) sheltered: bool,
    /// How many motor genes it has: its form follows from them.
    pub(crate) genes: usize,
    pub(crate) state: String,
    pub(crate) lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sidebar {
    pub(crate) title: String,
    /// An Evoly is selected: the sidebar can be closed back to the population.
    pub(crate) selected: bool,
    pub(crate) portrait: Option<Portrait>,
    pub(crate) lines: Vec<String>,
    pub(crate) genes: Vec<GeneRow>,
    pub(crate) traits: Vec<TraitRow>,
    /// What the bars and lines of the population view mean.
    pub(crate) legend: Option<String>,
    /// The letters above the four pushes of a gene: west, east, north, south.
    pub(crate) compass: [String; 4],
    pub(crate) family_title: String,
    /// Where the Evoly comes from, or how to select one.
    pub(crate) family: Vec<String>,
    /// Its ancestors can be stepped through.
    pub(crate) steps: bool,
    /// The switch that preserves a generation, where it is open.
    pub(crate) keep: Option<Keep>,
}

/// A net push east and north as the four directions of a gene.
fn net(east: f32, north: f32) -> Pushes {
    [(-east).clamp(0.0, 1.0), east.clamp(0.0, 1.0), north.clamp(0.0, 1.0), (-north).clamp(0.0, 1.0)]
}

fn compass(locale: Locale) -> [String; 4] {
    [Msg::HeadingW, Msg::HeadingE, Msg::HeadingN, Msg::HeadingS]
        .map(|direction| direction.text(locale).to_owned())
}

fn gene_name(locus: usize, locale: Locale) -> String {
    Msg::GeneName.with(locale, &[&locus.saturating_add(1).to_string()])
}

/// The motor genes and the temperament of one genome; the gene at `active` steers.
fn of_genome(
    genome: &Genome,
    active: Option<usize>,
    locale: Locale,
) -> (Vec<GeneRow>, Vec<TraitRow>) {
    let genes = genome
        .motor()
        .iter()
        .enumerate()
        .map(|(locus, gene)| {
            let share = percent(genome.span_share(locus));
            let steering = active == Some(locus);
            let note = if steering { Msg::GeneActive } else { Msg::GeneShare };
            GeneRow {
                name: gene_name(locus, locale),
                note: note.with(locale, &[&share]),
                thrust: gene.thrust(),
                pushes: [gene.west.get(), gene.east.get(), gene.north.get(), gene.south.get()],
                survivors: None,
                active: steering,
                hint: Msg::HintGene.text(locale).to_owned(),
            }
        })
        .collect();
    let temperament = genome.temperament();
    let own = [
        temperament.vitality,
        temperament.aggression,
        temperament.community,
        temperament.erraticism,
    ]
    .map(|allele| (allele.get(), None));
    let traits = trait_rows(own, Msg::HintTraitOne, locale);
    (genes, traits)
}

/// The averages of the living, with those of the last survivors beside them.
fn of_census(
    living: &Census,
    survivors: Option<&Census>,
    locale: Locale,
) -> (Vec<GeneRow>, Vec<TraitRow>) {
    let pushes = |locus: &LocusSpread| net(locus.east.mean, locus.north.mean);
    let genes = living
        .loci
        .iter()
        .enumerate()
        .map(|(index, locus)| {
            let mut note = Msg::GeneShare.with(locale, &[&percent(locus.share.mean)]);
            // Genomes can differ in length: say so where not everybody has the gene.
            if locus.carriers > 0 && locus.carriers < living.count {
                let carriers = [locus.carriers.to_string(), living.count.to_string()];
                note.push_str(&Msg::LocusCarriers.with(locale, &[&carriers[0], &carriers[1]]));
            }
            GeneRow {
                name: gene_name(index, locale),
                note,
                thrust: Vec2::new(locus.east.mean, locus.north.mean),
                pushes: pushes(locus),
                survivors: survivors.and_then(|census| census.loci.get(index)).map(pushes),
                active: false,
                hint: format!("{} {}", Msg::HintGene.text(locale), Msg::HintGeneAll.text(locale)),
            }
        })
        .collect();
    let means = [
        (living.vitality.mean, survivors.map(|census| census.vitality.mean)),
        (living.aggression.mean, survivors.map(|census| census.aggression.mean)),
        (living.community.mean, survivors.map(|census| census.community.mean)),
        (living.erraticism.mean, survivors.map(|census| census.erraticism.mean)),
    ];
    let traits = trait_rows(means, Msg::HintTraitAll, locale);
    (genes, traits)
}

fn population(lab: &Lab, locale: Locale) -> Sidebar {
    let survivors = lab.experiment().survivor_census();
    let (genes, traits) =
        lab.population_census().map_or_default(|living| of_census(living, survivors, locale));
    Sidebar {
        title: Msg::SidePopulation.text(locale).to_owned(),
        selected: false,
        portrait: None,
        lines: results(lab, locale),
        genes,
        traits,
        legend: survivors.map(|_| Msg::SideLegend.text(locale).to_owned()),
        compass: compass(locale),
        family_title: String::new(),
        family: vec![Msg::InspectHint.text(locale).to_owned()],
        steps: false,
        keep: Some(keep(lab, locale)),
    }
}

/// The sidebar for what is looked at right now.
pub(crate) fn sidebar(lab: &Lab, locale: Locale) -> Sidebar {
    let Some((index, evoly)) = lab.selected() else {
        return population(lab, locale);
    };
    let title = Msg::InspectTitle.with(locale, &[&index.saturating_add(1).to_string()]);
    let steps = lab.experiment().pedigree().is_some_and(|tree| tree.line(index).count() > 0);
    if let Some((lines, genome)) = lineage::ancestor(lab, index, locale) {
        let (genes, traits) = of_genome(genome, None, locale);
        return Sidebar {
            title,
            selected: true,
            portrait: None,
            lines: Vec::new(),
            genes,
            traits,
            legend: None,
            compass: compass(locale),
            family_title: Msg::FamilyLine.text(locale).to_owned(),
            family: lines,
            steps,
            keep: Some(keep(lab, locale)),
        };
    }
    let generation = lab.generation();
    let action =
        evoly.action(generation.tick(), generation.lifecycle(), lab.experiment().habitat());
    // Shown per second, like every other time in the window.
    let pace = format!("{:.0}", action.pace * ratio(TICKS_PER_SECOND, 1));
    let since = |tick: u32| Msg::StateSince.with(locale, &[&seconds(tick, locale)]);
    let sheltered = evoly.arrival_tick().is_some();
    let alive = || {
        let mut lines =
            vec![Msg::StateHeading.with(locale, &[heading(action.thrust).text(locale), &pace])];
        lines.extend(evoly.arrival_tick().map(since));
        if action.impeded {
            lines.push(Msg::InspectImpeded.text(locale).to_owned());
        }
        (if sheltered { Msg::StateRefuge } else { Msg::StateRoaming }, lines)
    };
    // Dead in the tar or killed: it goes nowhere any more.
    let (state, mut lines) = match (evoly.mired_tick(), evoly.slain_tick()) {
        (Some(tick), _) => (Msg::StateMired, vec![since(tick)]),
        (None, Some(tick)) => (Msg::StateSlain, vec![since(tick)]),
        (None, None) => alive(),
    };
    let energy = format!("{:.0}", evoly.energy() * 100.0);
    lines.push(Msg::InspectEnergy.with(locale, &[&energy, &evoly.kills().to_string()]));
    let (genes, traits) = of_genome(evoly.genome(), Some(action.gene_index), locale);
    let mut family =
        lab.experiment().ancestry(index).map_or_default(|note| lineage::note_lines(note, locale));
    family.extend(lineage::hint(lab, index, locale));
    Sidebar {
        title,
        selected: true,
        portrait: Some(Portrait {
            sheltered,
            genes: evoly.genome().motor().len(),
            state: state.text(locale).to_owned(),
            lines,
        }),
        lines: Vec::new(),
        genes,
        traits,
        legend: None,
        compass: compass(locale),
        family_title: Msg::FamilyLine.text(locale).to_owned(),
        family,
        steps,
        keep: Some(keep(lab, locale)),
    }
}

/// `sidebar` as far as the game has opened at `step`: before an Evoly can be looked
/// into there are no genes and no word about clicking one, and before the temperament
/// counts there are no traits. What is left is how the generations went.
pub(crate) fn opened(sidebar: Sidebar, step: Step) -> Sidebar {
    let inspector = step.opens(Feature::Inspector);
    let temperament = step.opens(Feature::Traits);
    Sidebar {
        genes: if inspector { sidebar.genes } else { Vec::new() },
        family: if inspector { sidebar.family } else { Vec::new() },
        legend: sidebar.legend.filter(|_| inspector),
        traits: if temperament { sidebar.traits } else { Vec::new() },
        keep: sidebar.keep.filter(|_| step.opens(Feature::ChangeHabitat)),
        ..sidebar
    }
}

/// A value from 0 to 1 with two decimals, as the trait rows show it.
pub(crate) fn shown(value: f32) -> String {
    number(value)
}

#[cfg(test)]
mod tests {
    use domain_experiment::{ExperimentConfig, HabitatChoice};
    use domain_genetics::TraitImpact;
    use domain_habitat::HabitatId;
    use domain_math::{Rect, Vec2};

    use super::*;

    fn lab(founders: u32, lifespan_seconds: u32) -> Lab {
        Lab::new(
            1,
            ExperimentConfig {
                habitat: HabitatId::OpenPlain.into(),
                founders,
                lifespan_seconds,
                ..ExperimentConfig::default()
            },
        )
    }

    /// A lab in which somebody survived the last generation.
    fn with_survivors() -> Lab {
        // Long enough a lifespan for random founders to reach the refuge now and then.
        let mut lab = lab(30, 20);
        let found = (0..40).any(|_| {
            lab.skip(1);
            lab.experiment().survivor_census().is_some()
        });
        assert!(found, "somebody survives on the open plain within 40 generations");
        lab
    }

    #[test]
    fn an_evoly_that_died_in_the_tar_says_so_and_since_when() {
        let everywhere = Rect::new(Vec2::new(0.0, 0.0), Vec2::new(1600.0, 900.0));
        let habitat = HabitatId::OpenPlain.build().with_tar_pits(vec![everywhere]);
        let config = ExperimentConfig {
            habitat: HabitatChoice::Custom { name: "Tar".to_owned(), habitat },
            founders: 5,
            // Without weight on vitality everybody lasts the same two seconds.
            traits: TraitImpact::NONE,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        let place = lab.generation().evolies()[0].position();
        lab.select_at(place, 1.0);
        let alive = sidebar(&lab, Locale::En).portrait.expect("somebody is selected");
        assert_eq!(alive.state, "Roaming", "alive at birth");
        for _ in 0..60 {
            lab.tick();
        }
        let dead = sidebar(&lab, Locale::En).portrait.expect("still selected");
        assert_eq!(dead.state, "Dead in a tar pit", "two seconds of tar");
        assert_eq!(
            dead.lines,
            ["since second 2.0", "Energy 100%, kills: 0"],
            "and nothing about where it is heading"
        );
    }

    #[test]
    fn without_a_selection_the_sidebar_describes_the_population() {
        let lab = lab(30, 20);
        let shown = sidebar(&lab, Locale::En);
        assert_eq!(shown.title, "Population now", "the title");
        assert!(!shown.selected && shown.portrait.is_none(), "nobody is selected");
        assert_eq!(shown.lines.len(), 3, "last, best and total adaptation: {:?}", shown.lines);
        assert_eq!(shown.genes.len(), 4, "all four loci");
        assert_eq!(shown.genes[0].name, "Gene 1", "numbered from one");
        assert!(shown.genes[0].note.ends_with("% of life"), "its share: {}", shown.genes[0].note);
        let names: Vec<&str> = shown.traits.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["vitality", "aggression", "community", "erraticism"], "the temperament");
        assert!(shown.genes.iter().all(|gene| !gene.active && gene.survivors.is_none()));
        assert!(shown.legend.is_none(), "nobody was culled yet: no second group to explain");
        assert_eq!(shown.family, ["Click an Evoly to inspect it"], "how to get further");
    }

    #[test]
    fn survivors_of_the_last_generation_stand_beside_the_living() {
        let lab = with_survivors();
        let shown = sidebar(&lab, Locale::De);
        assert!(shown.legend.is_some_and(|legend| legend.contains("Überlebende")), "explained");
        assert!(shown.genes.iter().all(|gene| gene.survivors.is_some()), "for every gene");
        assert!(shown.traits.iter().all(|row| row.survivors.is_some()), "and every trait");
        assert_eq!(shown.traits[0].name, "Vitalität", "in German");
        assert_eq!(shown.compass, ["W", "O", "N", "S"], "east is Ost");
    }

    #[test]
    fn a_group_average_is_a_push_in_one_direction_per_axis() {
        assert_eq!(net(0.4, -0.25), [0.0, 0.4, 0.0, 0.25], "east and south");
        assert_eq!(net(-0.5, 0.75), [0.5, 0.0, 0.75, 0.0], "west and north");
        assert_eq!(net(0.0, 0.0), [0.0; 4], "nowhere");
    }

    #[test]
    fn the_census_says_how_many_carry_a_gene_when_genomes_differ_in_length() {
        use domain_genetics::LocusCount;
        use domain_prng::Prng;
        let mut prng = Prng::from_seed(3);
        let short = Genome::random(LocusCount::new(1), &mut prng);
        let long = Genome::random(LocusCount::new(2), &mut prng);
        let census = Census::of([&short, &long, &short]).unwrap();
        let (genes, _) = of_census(&census, None, Locale::En);
        assert!(!genes[0].note.contains("have it"), "everybody has gene 1: {}", genes[0].note);
        assert!(genes[1].note.ends_with("% of life (1 of 3 have it)"), "gene 2: {}", genes[1].note);
        let (german, _) = of_census(&census, None, Locale::De);
        assert!(german[1].note.ends_with("(1 von 3 haben es)"), "in German: {}", german[1].note);
    }

    #[test]
    fn a_selected_evoly_shows_its_state_and_its_whole_genome() {
        let mut lab = lab(10, 1);
        let target = lab.generation().evolies()[4].position();
        lab.select_at(target, 3.0);
        let shown = sidebar(&lab, Locale::En);
        assert!(shown.title.starts_with("Evoly #") && shown.selected, "title: {}", shown.title);
        let portrait = shown.portrait.unwrap();
        assert!(!portrait.sheltered, "newborns are in the nursery, not the refuge");
        assert_eq!(portrait.state, "Roaming", "its state");
        assert!(portrait.lines[0].starts_with("Heading "), "what it does: {:?}", portrait.lines);
        assert!(portrait.lines[0].ends_with(" units/s"), "and how fast: {:?}", portrait.lines);
        assert_eq!(shown.genes.len(), 4, "one row per motor gene");
        let active: Vec<&GeneRow> = shown.genes.iter().filter(|gene| gene.active).collect();
        assert_eq!(active.len(), 1, "exactly one gene steers");
        assert_eq!(active[0].name, "Gene 1", "a life starts with the first gene");
        assert!(active[0].note.starts_with("active, "), "and says so: {}", active[0].note);
        let gene = lab.selected().map(|(_, evoly)| evoly.genome().motor()[0]).unwrap();
        assert_eq!(
            active[0].pushes,
            [gene.west.get(), gene.east.get(), gene.north.get(), gene.south.get()],
            "west, east, north, south as inherited"
        );
        assert_eq!(shown.traits.len(), 4, "the temperament");
        assert!(
            shown.traits.iter().all(|row| row.hint.ends_with("from 0 to 1.")),
            "every trait explains itself and its bar"
        );
        assert!(active[0].hint.starts_with("A motor gene steers"), "and so does a gene");
        assert!(shown.legend.is_none() && shown.lines.is_empty(), "nothing about the group");
        lab.deselect();
        assert!(!sidebar(&lab, Locale::En).selected, "closing it shows the population again");
    }

    #[test]
    fn the_family_line_tells_where_an_evoly_comes_from() {
        let mut fresh = lab(30, 20);
        let first = fresh.generation().evolies()[0].position();
        fresh.select_at(first, 1.0);
        let founder = sidebar(&fresh, Locale::En);
        assert_eq!(founder.family, ["a founder: its genome is random"], "generation 1");
        assert!(!founder.steps, "no family tree is kept: nothing to step through");

        let mut lab = with_survivors();
        // The first child of a survivor mutates; its second is the exact copy.
        let heir_at = lab.generation().evolies()[1].position();
        lab.select_at(heir_at, 1.0);
        let heir = sidebar(&lab, Locale::En).family.join("\n");
        assert!(heir.contains("line of founder #"), "the line is named: {heir}");
        assert!(heir.contains(": 1 generations, 0 of them with mutations"), "its length: {heir}");
        assert!(heir.contains("at birth: an exact copy of its parent"), "the second child: {heir}");
        let german = sidebar(&lab, Locale::De).family.join("\n");
        assert!(german.contains("Linie von Gründer #"), "in German: {german}");
    }

    #[test]
    fn an_ancestor_is_shown_with_its_genome_and_when_it_lived() {
        use domain_experiment::AncestryRecord;
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 30,
            ancestry: AncestryRecord::Tree,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        let found = (0..60).any(|_| {
            lab.skip(1);
            lab.experiment().pedigree().is_some_and(|tree| tree.line(0).count() > 0)
        });
        assert!(found, "a line with an ancestor within 60 generations");
        let at = lab.generation().evolies()[0].position();
        lab.select_at(at, 1.0);
        let itself = sidebar(&lab, Locale::En);
        assert!(itself.steps && itself.portrait.is_some(), "its ancestors can be looked at");
        assert!(itself.family.join("\n").contains("ancestors"), "and it says so");
        lab.step_ancestor(true);
        let ancestor = sidebar(&lab, Locale::En);
        assert!(ancestor.portrait.is_none(), "an ancestor is not on screen");
        assert!(ancestor.family[0].starts_with("ancestor 1 of "), "which: {:?}", ancestor.family);
        assert!(!ancestor.genes.is_empty(), "its genome is shown");
        assert!(ancestor.genes.iter().all(|gene| !gene.active), "none of its genes steers");
    }

    #[test]
    fn the_sidebar_grows_with_the_opening() {
        let lab = Lab::new(1, ExperimentConfig::default());
        let full = sidebar(&lab, Locale::En);
        assert!(!full.genes.is_empty() && !full.traits.is_empty(), "the whole sidebar has both");
        let first = opened(full.clone(), Step::Start);
        assert!(first.genes.is_empty() && first.traits.is_empty(), "neither at the start");
        assert!(first.family.is_empty(), "and no word about clicking an Evoly");
        assert_eq!(first.lines, full.lines, "how the generations went is always there");
        let looking = opened(full.clone(), Step::Genes);
        assert_eq!(looking.genes, full.genes, "genes with the inspector");
        assert_eq!(looking.family, full.family, "and how to use it");
        assert!(looking.traits.is_empty(), "the temperament waits for the last step");
        assert_eq!(opened(full.clone(), Step::LAST), full, "in the end everything");
    }
}
