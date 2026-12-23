//! The inspector's lines about descent: an Evoly's line, and its ancestors one by one.

use domain_ancestry::{Ancestor, Ancestry};
use domain_genetics::Genome;
use domain_i18n::{Locale, Msg};

use crate::lab::Lab;
use crate::texts::{arrow, number, percent};

/// Where an Evoly comes from: its line, and what its own birth changed.
pub(crate) fn note_lines(note: Ancestry, locale: Locale) -> Vec<String> {
    if note.is_start() {
        return note
            .founder_number()
            .map(|_| Msg::InspectFounder.text(locale).to_owned())
            .into_iter()
            .collect();
    }
    let mut changed: Vec<String> = note
        .changed_genes()
        .map(|locus| Msg::InspectChangedGene.with(locale, &[&locus.saturating_add(1).to_string()]))
        .collect();
    if note.changed_temperament() {
        changed.push(Msg::InspectChangedTemperament.text(locale).to_owned());
    }
    let birth = if note.gained() > 0 {
        Msg::InspectGained.with(locale, &[&note.gained().to_string()])
    } else if changed.is_empty() {
        Msg::InspectBirthCopy.text(locale).to_owned()
    } else {
        Msg::InspectBirthChanged.with(locale, &[&changed.join(", ")])
    };
    let line = note.founder_number().map(|founder| {
        Msg::InspectLineage.with(
            locale,
            &[&founder.to_string(), &note.generations().to_string(), &note.mutations().to_string()],
        )
    });
    line.into_iter().chain([birth]).collect()
}

/// Temperament and motor programme of `genome`; the gene at `active` is marked.
pub(crate) fn genome_lines(genome: &Genome, active: Option<usize>, locale: Locale) -> Vec<String> {
    let temperament = genome.temperament();
    let traits = [
        (Msg::TraitVigor, temperament.vigor),
        (Msg::TraitAggression, temperament.aggression),
        (Msg::TraitAltruism, temperament.altruism),
    ]
    .map(|(name, allele)| format!("{} {}", name.text(locale), number(allele.get())));
    let genes = genome.motor().iter().enumerate().map(|(locus, gene)| {
        Msg::InspectGene.with(
            locale,
            &[
                if active == Some(locus) { ">" } else { " " },
                &locus.saturating_add(1).to_string(),
                &number(gene.west.get()),
                &number(gene.east.get()),
                &number(gene.north.get()),
                &number(gene.south.get()),
                &percent(genome.span_share(locus)),
                arrow(gene.thrust()),
            ],
        )
    });
    traits.into_iter().chain(genes).collect()
}

/// Says that the selected Evoly's ancestors can be looked at, when a family tree is kept.
pub(crate) fn hint(lab: &Lab, index: usize, locale: Locale) -> Option<String> {
    let ancestors = lab.experiment().pedigree()?.line(index).count();
    (ancestors > 0).then(|| Msg::InspectAncestorsHint.with(locale, &[&ancestors.to_string()]))
}

/// Which ancestor this is and when it lived: one generation, or several in a row
/// through which its genome was copied unchanged.
fn lived(number: usize, of: usize, ancestor: Ancestor<'_>, locale: Locale) -> String {
    let (number, of) = (number.to_string(), of.to_string());
    let (from, until) = (ancestor.from.to_string(), ancestor.until.to_string());
    if ancestor.from == ancestor.until {
        Msg::InspectAncestor.with(locale, &[&number, &of, &from])
    } else {
        Msg::InspectAncestorCopies.with(locale, &[&number, &of, &from, &until])
    }
}

/// The ancestor of the Evoly born at `index` that the player stepped back to:
/// who it was, what its own birth changed, its whole genome. `None` while the
/// Evoly itself is looked at.
pub(crate) fn ancestor(lab: &Lab, index: usize, locale: Locale) -> Option<String> {
    let back = lab.ancestor().checked_sub(1)?;
    let line: Vec<_> = lab.experiment().pedigree()?.line(index).collect();
    let ancestor = line.get(back)?;
    let mut lines = vec![
        Msg::InspectTitle.with(locale, &[&index.saturating_add(1).to_string()]),
        lived(lab.ancestor(), line.len(), *ancestor, locale),
    ];
    // Compared with its own parent; the oldest one in a line is a founder.
    match back.checked_add(1).and_then(|parent| line.get(parent)) {
        Some(parent) => lines
            .extend(note_lines(Ancestry::UNKNOWN.child(parent.genome, ancestor.genome), locale)),
        None => lines.push(Msg::InspectFounder.text(locale).to_owned()),
    }
    lines.extend(genome_lines(ancestor.genome, None, locale));
    Some(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use domain_experiment::{AncestryRecord, ExperimentConfig};
    use domain_genetics::Allele;
    use domain_habitat::HabitatId;

    use super::*;
    use crate::texts::inspector;

    /// Long enough a lifespan for random founders to reach the refuge now and then.
    fn lab(ancestry: AncestryRecord) -> Lab {
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 30,
            ancestry,
            ..ExperimentConfig::default()
        };
        Lab::new(1, config)
    }

    /// Runs until the lineage on screen is at least `generations` old, then selects Evoly 1.
    fn aged(ancestry: AncestryRecord, generations: u32) -> Lab {
        let mut lab = lab(ancestry);
        for _ in 0..200 {
            if lab.generation_number() > generations {
                break;
            }
            lab.fast_forward(1);
        }
        assert!(lab.generation_number() > generations, "a lineage that lasts");
        let first = lab.generation().evolies()[0].position();
        lab.select_at(first, 1.0);
        lab
    }

    #[test]
    fn a_changed_birth_lists_what_changed() {
        let parent = lab(AncestryRecord::Note).generation().evolies()[0].genome().clone();
        let mut motor = parent.motor().to_vec();
        motor[1].east = Allele::new(motor[1].east.get() / 2.0 + 0.3);
        let mut temperament = parent.temperament();
        temperament.vigor = Allele::new(temperament.vigor.get() / 2.0 + 0.3);
        let child = Genome::new(motor, temperament);
        let note = Ancestry::founder(17).child(&parent, &child);
        assert_eq!(
            note_lines(note, Locale::En),
            [
                "line of founder #17: 1 generations, 1 of them with mutations",
                "changed at birth: gene 2, temperament"
            ],
            "line and birth"
        );
        assert_eq!(
            note_lines(note, Locale::De).last().map(String::as_str),
            Some("bei der Geburt verändert: Gen 2, Temperament"),
            "German"
        );
        assert_eq!(
            note_lines(Ancestry::UNKNOWN.child(&parent, &parent), Locale::En),
            ["at birth: an exact copy of its parent"],
            "an unknown founder is not made up"
        );
        assert_eq!(
            note_lines(Ancestry::UNKNOWN, Locale::En),
            Vec::<String>::new(),
            "nothing known"
        );
    }

    #[test]
    fn an_ancestor_says_when_it_lived() {
        let genome = lab(AncestryRecord::Note).generation().evolies()[0].genome().clone();
        let once = Ancestor { from: 7, until: 7, genome: &genome };
        let copied = Ancestor { from: 7, until: 31, genome: &genome };
        assert_eq!(lived(2, 5, once, Locale::En), "ancestor 2 of 5, lived in generation 7", "one");
        assert_eq!(
            lived(2, 5, copied, Locale::En),
            "ancestor 2 of 5: generations 7 to 31, copied unchanged",
            "a run of exact copies"
        );
        assert_eq!(
            lived(2, 5, copied, Locale::De),
            "Vorfahr 2 von 5: Generation 7 bis 31, unverändert kopiert",
            "in German"
        );
    }

    #[test]
    fn without_a_family_tree_there_is_nothing_to_step_through() {
        let mut lab = aged(AncestryRecord::Note, 3);
        assert_eq!(hint(&lab, 0, Locale::En), None, "no hint");
        lab.step_ancestor(true);
        assert_eq!(lab.ancestor(), 0, "and the keys do nothing");
        assert_eq!(ancestor(&lab, 0, Locale::En), None, "the Evoly itself stays on screen");
    }

    #[test]
    fn the_family_tree_can_be_walked_back_to_the_founder() {
        // Six generations: a child that happens to mutate nowhere is folded into its
        // parent's entry, so a line can be shorter than its age.
        let mut lab = aged(AncestryRecord::Tree, 6);
        let depth = lab.experiment().pedigree().unwrap().line(0).count();
        assert!(depth >= 3, "at least three ancestors: {depth}");
        let itself = inspector(&lab, Locale::En);
        assert!(
            itself.contains(&format!("↑ ↓ show its {depth} ancestors")),
            "the Evoly itself, with a hint: {itself}"
        );

        lab.step_ancestor(true);
        let parent = inspector(&lab, Locale::En);
        let last = lab.generation_number() - 1;
        assert!(
            parent.contains(&format!("ancestor 1 of {depth}, lived in generation {last}"))
                || parent.contains(&format!(" to {last}, copied unchanged")),
            "its parent lived in the last generation: {parent}"
        );
        assert!(
            parent.contains("at birth: an exact copy") || parent.contains("changed at birth: "),
            "what its birth changed: {parent}"
        );
        assert!(!parent.contains("position"), "an ancestor is not on the map: {parent}");
        assert_eq!(
            parent
                .lines()
                .filter(|line| line.contains("gene ") && line.contains("% of life"))
                .count(),
            lab.generation().evolies()[0].genome().motor().len(),
            "its whole genome: {parent}"
        );

        for _ in 0..depth + 5 {
            lab.step_ancestor(true);
        }
        assert_eq!(lab.ancestor(), depth, "stepping stops at the oldest one");
        let oldest = inspector(&lab, Locale::De);
        assert!(
            oldest.contains(&format!("Vorfahr {depth} von {depth}, lebte in Generation 1"))
                || oldest.contains(&format!("Vorfahr {depth} von {depth}: Generation 1 bis ")),
            "the oldest, in German: {oldest}"
        );
        assert!(oldest.contains("ein Gründer"), "it was a founder: {oldest}");

        for _ in 0..depth + 5 {
            lab.step_ancestor(false);
        }
        assert_eq!(lab.ancestor(), 0, "and back to the Evoly itself");
        assert_eq!(inspector(&lab, Locale::En), itself, "as before");
    }

    #[test]
    fn selecting_another_evoly_or_a_new_generation_starts_at_the_evoly_itself() {
        let mut lab = aged(AncestryRecord::Tree, 3);
        lab.step_ancestor(true);
        assert_eq!(lab.ancestor(), 1, "one step back");
        let second = lab.generation().evolies()[1].position();
        lab.select_at(second, 1.0);
        assert_eq!(lab.ancestor(), 0, "a new selection shows the Evoly itself");
        lab.step_ancestor(true);
        lab.fast_forward(1);
        assert_eq!(lab.ancestor(), 0, "so does a new generation");
    }

    #[test]
    fn a_gained_gene_is_named_in_the_note() {
        use domain_genetics::{Burst, Growth, LocusCount};
        use domain_prng::Prng;
        let parent = lab(AncestryRecord::Note).generation().evolies()[0].genome().clone();
        let growth = Growth { chance: 1.0, limit: LocusCount::MAX, burst: Burst::Several(2) };
        let child = parent.clone().grown(growth, &mut Prng::from_seed(1));
        let note = Ancestry::founder(4).child(&parent, &child);
        assert_eq!(
            note_lines(note, Locale::En).last().map(String::as_str),
            Some("gained at birth: 2 duplicated genes"),
            "English"
        );
        assert_eq!(
            note_lines(note, Locale::De).last().map(String::as_str),
            Some("bei der Geburt hinzugewonnen: 2 verdoppelte Gene"),
            "German"
        );
    }
}
