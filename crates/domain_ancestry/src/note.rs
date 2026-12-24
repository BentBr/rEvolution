//! Where an Evoly comes from, as a note small enough to carry on every one.
//!
//! Reproduction is clonal, so every Evoly has exactly one parent and its line
//! leads back to exactly one founder. The note does not remember the ancestors
//! themselves - only who the founder was and how the line got here - so it
//! stays the same few bytes however long an experiment runs.

use domain_genetics::Genome;
use serde::{Deserialize, Serialize};

/// The line of one Evoly back to its founder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Ancestry {
    /// 1-based number of the founder this line started with; `0` when unknown.
    founder: u32,
    /// Births between the founder and this Evoly.
    generations: u32,
    /// How many of those births changed the genome.
    mutations: u32,
    /// Motor genes that differ from the parent's: bit `n` stands for gene `n`.
    changed_genes: u128,
    /// Whether the temperament differs from the parent's.
    changed_temperament: bool,
    /// How many more motor genes than the parent it has (gene duplication). The
    /// genes then no longer line up, so `changed_genes` stays empty.
    #[serde(default)]
    gained: u8,
    /// How many fewer motor genes than the parent it has (gene deletion). The
    /// genes then no longer line up either.
    #[serde(default)]
    lost: u8,
}

impl Ancestry {
    /// A line whose founder was never recorded (an experiment saved before
    /// ancestry existed). Everything from here on is still counted.
    pub const UNKNOWN: Self = Self {
        founder: 0,
        generations: 0,
        mutations: 0,
        changed_genes: 0,
        changed_temperament: false,
        gained: 0,
        lost: 0,
    };

    /// The founder with this 1-based `number`: the start of a line.
    #[must_use]
    pub const fn founder(number: u32) -> Self {
        Self { founder: number, ..Self::UNKNOWN }
    }

    /// The note of a `child` born to the bearer of this note, whose genome is `parent`.
    #[must_use]
    pub fn child(self, parent: &Genome, child: &Genome) -> Self {
        let longer = child.motor().len().saturating_sub(parent.motor().len());
        let gained = u8::try_from(longer).unwrap_or(u8::MAX);
        let shorter = parent.motor().len().saturating_sub(child.motor().len());
        let lost = u8::try_from(shorter).unwrap_or(u8::MAX);
        let aligned = if gained == 0 && lost == 0 { parent.motor() } else { &[] };
        let changed_genes = aligned
            .iter()
            .zip(child.motor())
            .enumerate()
            .filter(|(_, (before, after))| before != after)
            .filter_map(|(locus, _)| u32::try_from(locus).ok())
            .filter_map(|locus| 1_u128.checked_shl(locus))
            .fold(0, |mask, bit| mask | bit);
        let changed_temperament = parent.temperament() != child.temperament();
        let resized = gained != 0 || lost != 0;
        let mutated = u32::from(changed_genes != 0 || changed_temperament || resized);
        Self {
            founder: self.founder,
            generations: self.generations.saturating_add(1),
            mutations: self.mutations.saturating_add(mutated),
            changed_genes,
            changed_temperament,
            gained,
            lost,
        }
    }

    /// 1-based number of the founder of this line; `None` when it was never recorded.
    #[must_use]
    pub const fn founder_number(self) -> Option<u32> {
        if self.founder == 0 { None } else { Some(self.founder) }
    }

    /// Births between the founder (or the start of the record) and this Evoly.
    #[must_use]
    pub const fn generations(self) -> u32 {
        self.generations
    }

    /// How many births in this line changed the genome.
    #[must_use]
    pub const fn mutations(self) -> u32 {
        self.mutations
    }

    /// Whether this Evoly was born at all, or is the start of its line.
    #[must_use]
    pub const fn is_start(self) -> bool {
        self.generations == 0
    }

    /// 0-based loci of the motor genes that differ from the parent's, in order.
    pub fn changed_genes(self) -> impl Iterator<Item = usize> {
        (0..u128::BITS)
            .filter(move |locus| {
                1_u128.checked_shl(*locus).is_some_and(|bit| self.changed_genes & bit != 0)
            })
            .filter_map(|locus| usize::try_from(locus).ok())
    }

    /// How many motor genes its birth added to the parent's genome.
    #[must_use]
    pub const fn gained(self) -> u8 {
        self.gained
    }

    /// How many motor genes of the parent's genome its birth left out.
    #[must_use]
    pub const fn lost(self) -> u8 {
        self.lost
    }

    /// Whether the temperament differs from the parent's.
    #[must_use]
    pub const fn changed_temperament(self) -> bool {
        self.changed_temperament
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::{Allele, LocusCount, MutationConfig, Temperament};
    use domain_prng::Prng;

    use super::*;

    fn genome() -> Genome {
        Genome::random(LocusCount::new(4), &mut Prng::from_seed(7))
    }

    #[test]
    fn a_founder_starts_a_line() {
        let founder = Ancestry::founder(17);
        assert_eq!(founder.founder_number(), Some(17), "its own number");
        assert_eq!(founder.generations(), 0, "no births yet");
        assert!(founder.is_start(), "the start of a line");
        assert_eq!(founder.changed_genes().count(), 0, "nothing changed: it has no parent");
    }

    #[test]
    fn an_exact_copy_adds_a_generation_but_no_mutation() {
        let parent = genome();
        let heir = Ancestry::founder(3).child(&parent, &parent.clone());
        assert_eq!(heir.founder_number(), Some(3), "the founder stays");
        assert_eq!((heir.generations(), heir.mutations()), (1, 0), "one birth, nothing changed");
        assert!(!heir.is_start(), "it was born");
        assert_eq!(heir.changed_genes().count(), 0, "no gene differs");
        assert!(!heir.changed_temperament(), "nor the temperament");
    }

    #[test]
    fn a_changed_child_names_exactly_what_differs() {
        let parent = genome();
        let mut motor = parent.motor().to_vec();
        motor[1].east = Allele::new(motor[1].east.get() / 2.0 + 0.3);
        motor[3].span = Allele::new(motor[3].span.get() / 2.0 + 0.3);
        let child = Genome::new(motor, parent.temperament());
        let note = Ancestry::founder(3).child(&parent, &parent).child(&parent, &child);
        assert_eq!(note.changed_genes().collect::<Vec<_>>(), [1, 3], "the two genes, in order");
        assert!(!note.changed_temperament(), "the temperament was copied");
        assert_eq!((note.generations(), note.mutations()), (2, 1), "two births, one changed");

        let moody = Genome::new(
            parent.motor().to_vec(),
            Temperament {
                vitality: Allele::new(parent.temperament().vitality.get() / 2.0 + 0.3),
                ..parent.temperament()
            },
        );
        let note = note.child(&child, &moody);
        assert_eq!(note.changed_genes().count(), 4 - 2, "genes 1 and 3 are back to the parent's");
        assert!(note.changed_temperament(), "the temperament changed");
        assert_eq!(note.mutations(), 2, "that birth counts as well");
    }

    #[test]
    fn only_the_latest_birth_is_remembered_in_detail() {
        let parent = genome();
        let child =
            parent.mutated(MutationConfig { rate: 1.0, step: 0.2 }, &mut Prng::from_seed(1));
        let changed = Ancestry::founder(1).child(&parent, &child);
        assert_eq!(changed.changed_genes().count(), 4, "every gene moved");
        let copy = changed.child(&child, &child);
        assert_eq!(copy.changed_genes().count(), 0, "the copy changed nothing itself");
        assert_eq!(copy.mutations(), 1, "but its line still has that one mutation");
    }

    #[test]
    fn an_unrecorded_line_keeps_counting_and_reads_back() {
        assert_eq!(Ancestry::default(), Ancestry::UNKNOWN, "the default is the unknown line");
        let parent = genome();
        let note = Ancestry::UNKNOWN.child(&parent, &parent);
        assert_eq!(note.founder_number(), None, "the founder stays unknown");
        assert_eq!(note.generations(), 1, "births are counted from here on");
        let json = serde_json::to_string(&note).unwrap();
        assert_eq!(serde_json::from_str::<Ancestry>(&json).unwrap(), note, "round trip");
    }

    #[test]
    fn the_largest_genome_fits() {
        let parent = Genome::random(LocusCount::MAX, &mut Prng::from_seed(2));
        let child =
            parent.mutated(MutationConfig { rate: 1.0, step: 0.2 }, &mut Prng::from_seed(3));
        let note = Ancestry::founder(1).child(&parent, &child);
        assert_eq!(
            note.changed_genes().collect::<Vec<_>>(),
            (0..usize::from(LocusCount::MAX.get())).collect::<Vec<_>>(),
            "every locus of the longest genome can be marked"
        );
        assert!(size_of::<Ancestry>() <= 48, "the note stays small: {}", size_of::<Ancestry>());
    }

    #[test]
    fn a_gained_gene_is_noted_as_such() {
        use domain_genetics::{Burst, Growth};
        let parent = genome();
        let growth = Growth { chance: 1.0, limit: LocusCount::MAX, burst: Burst::Several(2) };
        let child = parent.clone().grown(growth, &mut Prng::from_seed(5));
        let note = Ancestry::founder(1).child(&parent, &child);
        assert_eq!(note.gained(), 2, "two genes more than the parent");
        assert_eq!(note.changed_genes().count(), 0, "positions no longer line up: none is named");
        assert_eq!(note.mutations(), 1, "gaining genes is a change");
        assert_eq!(
            Ancestry::founder(1).child(&parent, &parent).gained(),
            0,
            "a copy gains nothing"
        );
        let old = r#"{"founder":1,"generations":2,"mutations":1,"changed_genes":4,"changed_temperament":false}"#;
        assert_eq!(serde_json::from_str::<Ancestry>(old).unwrap().gained(), 0, "an older save");
    }

    #[test]
    fn a_lost_gene_is_noted_as_such() {
        let parent = genome();
        // Whichever gene goes - the last one included - the birth counts as a change.
        for seed in 0..20 {
            let child = parent.clone().pruned(1.0, &mut Prng::from_seed(seed));
            let note = Ancestry::founder(1).child(&parent, &child);
            assert_eq!(note.lost(), 1, "seed {seed}: one gene fewer than the parent");
            assert_eq!(note.gained(), 0, "seed {seed}: none gained");
            assert_eq!(note.changed_genes().count(), 0, "seed {seed}: no locus is named");
            assert_eq!(note.mutations(), 1, "seed {seed}: losing a gene is a change");
        }
        assert_eq!(Ancestry::founder(1).child(&parent, &parent).lost(), 0, "a copy lost nothing");
    }
}
