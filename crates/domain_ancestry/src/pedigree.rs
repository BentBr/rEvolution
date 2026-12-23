//! The family tree of everyone alive.

use std::collections::BTreeMap;

use domain_genetics::Genome;
use serde::{Deserialize, Serialize};

/// One ancestor in the line of a living Evoly: an Evoly that survived and had
/// children - and, folded into the same entry, its descendants in that line for
/// as long as they were exact copies of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ancestor<'a> {
    /// 1-based generation of the lineage in which the first bearer of this genome lived.
    pub from: u32,
    /// The last generation in which this line still carried it unchanged.
    pub until: u32,
    pub genome: &'a Genome,
}

/// A genome that survived and was handed on, as the tree stores it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    /// 1-based generation of its lineage in which its first bearer lived.
    generation: u32,
    /// The last generation in which an unchanged copy of it reproduced, in any line.
    until: u32,
    genome: Genome,
    parent: Option<u64>,
    /// How many children and living Evolies still lead back to it.
    heirs: u32,
}

/// Every ancestor of the Evolies alive now, back to their founders.
///
/// A line that dies out is dropped at once, so the tree holds the living lines
/// only, and a run of exact copies is one entry. It grows with every change
/// that survives: in a population that still adapts, by some entries per
/// generation; in one whose gene pool is frozen, not at all.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Pedigree {
    ancestors: BTreeMap<u64, Entry>,
    /// The parent of each living Evoly, in birth order; `None` for a founder.
    living: Vec<Option<u64>>,
    next: u64,
}

impl Pedigree {
    /// The tree of a founding population of `founders`: nobody has an ancestor yet.
    #[must_use]
    pub fn founded(founders: usize) -> Self {
        Self { ancestors: BTreeMap::new(), living: vec![None; founders], next: 0 }
    }

    /// How many ancestors are remembered.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.ancestors.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ancestors.is_empty()
    }

    /// Lets go of one reference to `id`; an ancestor nobody leads back to is
    /// forgotten, and so on up its line.
    fn release(&mut self, first: Option<u64>) {
        let mut current = first;
        while let Some(id) = current {
            let Some(ancestor) = self.ancestors.get_mut(&id) else { return };
            ancestor.heirs = ancestor.heirs.saturating_sub(1);
            if ancestor.heirs > 0 {
                return;
            }
            current = self.ancestors.remove(&id).and_then(|gone| gone.parent);
        }
    }

    fn hold(&mut self, held: Option<u64>) {
        if let Some(ancestor) = held.and_then(|id| self.ancestors.get_mut(&id)) {
            ancestor.heirs = ancestor.heirs.saturating_add(1);
        }
    }

    /// Moves on by one generation.
    ///
    /// `parents` are the survivors that reproduce: for each its place in the birth
    /// order of the generation that just ended, and its genome. `children` names
    /// the parent of every newborn as an index into `parents`. `generation` is the
    /// generation of the lineage the parents lived in.
    pub fn succeed(&mut self, parents: &[(usize, &Genome)], children: &[usize], generation: u32) {
        let ids: Vec<u64> = parents
            .iter()
            .map(|(index, genome)| {
                let parent = self.living.get(*index).copied().flatten();
                // An exact copy of its parent is the same entry, one generation on.
                let same = parent.zip(parent.and_then(|id| self.ancestors.get_mut(&id)));
                if let Some((id, original)) = same
                    && original.genome == **genome
                {
                    original.until = generation;
                    original.heirs = original.heirs.saturating_add(1);
                    return id;
                }
                let id = self.next;
                self.next = self.next.saturating_add(1);
                self.hold(parent);
                // Held by itself until its children are counted, so it is not dropped early.
                let ancestor = Entry {
                    generation,
                    until: generation,
                    genome: (*genome).clone(),
                    parent,
                    heirs: 1,
                };
                self.ancestors.insert(id, ancestor);
                id
            })
            .collect();
        let born: Vec<Option<u64>> = children.iter().map(|rank| ids.get(*rank).copied()).collect();
        for parent in &born {
            self.hold(*parent);
        }
        for id in ids {
            self.release(Some(id));
        }
        for gone in std::mem::replace(&mut self.living, born) {
            self.release(gone);
        }
    }

    /// The ancestors of the living Evoly born at `index`, newest first, back to the
    /// founder of its line. Each entry stands for the generations
    /// `generation..=until`, in which its genome was handed on unchanged.
    pub fn line(&self, index: usize) -> impl Iterator<Item = Ancestor<'_>> {
        let mut next = self.living.get(index).copied().flatten();
        // Another line may have carried an entry further than this one did: in this
        // line it ends where the next change begins.
        let mut changed_in = None;
        std::iter::from_fn(move || {
            let entry = self.ancestors.get(&next?)?;
            let until =
                changed_in.map_or(entry.until, |generation: u32| generation.saturating_sub(1));
            next = entry.parent;
            changed_in = Some(entry.generation);
            Some(Ancestor { from: entry.generation, until, genome: &entry.genome })
        })
    }
}

#[cfg(test)]
mod tests {
    use domain_genetics::LocusCount;
    use domain_prng::Prng;

    use super::*;

    fn genomes(count: usize) -> Vec<Genome> {
        let mut prng = Prng::from_seed(11);
        (0..count).map(|_| Genome::random(LocusCount::new(2), &mut prng)).collect()
    }

    fn generations(pedigree: &Pedigree, index: usize) -> Vec<u32> {
        pedigree.line(index).map(|ancestor| ancestor.from).collect()
    }

    #[test]
    fn founders_have_no_ancestors() {
        let pedigree = Pedigree::founded(3);
        assert!(pedigree.is_empty(), "nothing to remember yet");
        assert_eq!(pedigree.line(0).count(), 0, "a founder has no parent");
        assert_eq!(pedigree.line(9).count(), 0, "nor has somebody who does not exist");
    }

    #[test]
    fn a_line_leads_from_the_parent_back_to_the_founder() {
        let pool = genomes(4);
        let mut pedigree = Pedigree::founded(4);
        // Founders 1 and 3 survive; 1 gets two children, 3 gets one.
        pedigree.succeed(&[(1, &pool[1]), (3, &pool[3])], &[0, 0, 1], 1);
        assert_eq!(pedigree.len(), 2, "the two parents");
        assert_eq!(pedigree.line(0).next().map(|parent| parent.genome), Some(&pool[1]), "child 0");
        assert_eq!(pedigree.line(2).next().map(|parent| parent.genome), Some(&pool[3]), "child 2");
        // Of the three children only the one born third survives and has two children.
        pedigree.succeed(&[(2, &pool[0])], &[0, 0], 2);
        assert_eq!(generations(&pedigree, 0), [2, 1], "parent, then grandparent");
        assert_eq!(
            pedigree.line(1).map(|ancestor| ancestor.genome).collect::<Vec<_>>(),
            [&pool[0], &pool[3]],
            "the genomes along the line"
        );
    }

    #[test]
    fn a_line_that_dies_out_is_forgotten() {
        let pool = genomes(4);
        let mut pedigree = Pedigree::founded(4);
        pedigree.succeed(&[(1, &pool[1]), (3, &pool[3])], &[0, 0, 1], 1);
        pedigree.succeed(&[(2, &pool[0])], &[0, 0], 2);
        assert_eq!(pedigree.len(), 2, "founder 1's line died out: only founder 3 and its child");
        // Nobody survives: the lineage ends, and with it every memory.
        pedigree.succeed(&[], &[], 3);
        assert!(pedigree.is_empty(), "no one alive, no ancestors kept");
    }

    #[test]
    fn a_survivor_without_children_is_not_kept() {
        let pool = genomes(2);
        let mut pedigree = Pedigree::founded(2);
        pedigree.succeed(&[(0, &pool[0]), (1, &pool[1])], &[0], 1);
        assert_eq!(pedigree.len(), 1, "only the one that has a child");
        assert_eq!(generations(&pedigree, 0), [1], "and it is that child's parent");
    }

    #[test]
    fn a_long_changing_line_keeps_one_ancestor_per_generation() {
        let pool = genomes(50);
        let mut pedigree = Pedigree::founded(5);
        for generation in 1..=50_u32 {
            // Always the Evoly born second survives, with a new genome, and has five children.
            let genome = &pool[usize::try_from(generation - 1).unwrap()];
            pedigree.succeed(&[(1, genome)], &[0; 5], generation);
        }
        assert_eq!(pedigree.len(), 50, "the trunk, nothing else");
        assert_eq!(pedigree.line(4).count(), 50, "every living Evoly sees the whole line");
        assert_eq!(generations(&pedigree, 0).first(), Some(&50), "newest first");
        assert_eq!(generations(&pedigree, 0).last(), Some(&1), "the founder's child last");
    }

    #[test]
    fn the_tree_reads_back_from_a_save() {
        let pool = genomes(4);
        let mut pedigree = Pedigree::founded(4);
        pedigree.succeed(&[(1, &pool[1]), (3, &pool[3])], &[0, 0, 1], 1);
        let json = serde_json::to_string(&pedigree).unwrap();
        let mut back: Pedigree = serde_json::from_str(&json).unwrap();
        assert_eq!(back, pedigree, "round trip");
        back.succeed(&[(2, &pool[0])], &[0, 0], 2);
        assert_eq!(generations(&back, 0), [2, 1], "and it goes on from there");
    }

    #[test]
    fn exact_copies_in_a_row_are_one_entry() {
        let pool = genomes(3);
        let mut pedigree = Pedigree::founded(3);
        for generation in 1..=40 {
            // Everybody survives and has one child that is an exact copy.
            let parents: Vec<_> = pool.iter().enumerate().collect();
            pedigree.succeed(&parents, &[0, 1, 2], generation);
        }
        assert_eq!(pedigree.len(), 3, "three lines that never changed: three entries");
        let line: Vec<_> = pedigree.line(1).collect();
        assert_eq!(line.len(), 1, "one entry for forty generations");
        assert_eq!((line[0].from, line[0].until), (1, 40), "and it says so");
        assert_eq!(line[0].genome, &pool[1], "with the genome they all shared");

        // Now the second line changes: a new entry, the old one stays as its parent.
        let changed = genomes(4).pop().unwrap();
        pedigree.succeed(&[(0, &pool[0]), (1, &changed), (2, &pool[2])], &[0, 1, 2], 41);
        let spans: Vec<_> = pedigree.line(1).map(|entry| (entry.from, entry.until)).collect();
        assert_eq!(spans, [(41, 41), (1, 40)], "the change, then the forty unchanged generations");
        assert_eq!(
            pedigree.line(0).map(|entry| entry.until).collect::<Vec<_>>(),
            [41],
            "unchanged"
        );
        assert_eq!(pedigree.len(), 4, "one entry more");
    }

    #[test]
    fn two_copies_of_one_parent_share_its_entry_until_one_line_ends() {
        let pool = genomes(1);
        let mut pedigree = Pedigree::founded(1);
        pedigree.succeed(&[(0, &pool[0])], &[0, 0], 1);
        pedigree.succeed(&[(0, &pool[0]), (1, &pool[0])], &[0, 1], 2);
        assert_eq!(pedigree.len(), 1, "both children are copies: still one entry");
        pedigree.succeed(&[(1, &pool[0])], &[0], 3);
        assert_eq!(pedigree.len(), 1, "one of them dies: the entry stays for the other");
        assert_eq!(
            pedigree.line(0).map(|entry| entry.until).collect::<Vec<_>>(),
            [3],
            "up to date"
        );
        pedigree.succeed(&[], &[], 4);
        assert!(pedigree.is_empty(), "nobody left");
    }

    #[test]
    fn a_line_that_branches_off_ends_its_parent_entry_where_it_changed() {
        let pool = genomes(2);
        let mut pedigree = Pedigree::founded(1);
        // The founder has two children; both survive. One stays a copy, one changes.
        pedigree.succeed(&[(0, &pool[0])], &[0, 0], 1);
        pedigree.succeed(&[(0, &pool[0]), (1, &pool[1])], &[0, 1], 2);
        pedigree.succeed(&[(0, &pool[0]), (1, &pool[1])], &[0, 1], 3);
        let copy: Vec<_> = pedigree.line(0).map(|entry| (entry.from, entry.until)).collect();
        let changed: Vec<_> = pedigree.line(1).map(|entry| (entry.from, entry.until)).collect();
        assert_eq!(copy, [(1, 3)], "the unchanged line: one entry up to now");
        assert_eq!(
            changed,
            [(2, 3), (1, 1)],
            "the other left the shared genome after generation 1"
        );
    }
}
