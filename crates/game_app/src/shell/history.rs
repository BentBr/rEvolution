//! The steps of a drawing that can be taken back and done again.

use domain_habitat::HabitatDraft;

/// How many steps are kept; the oldest goes when another comes.
pub(crate) const STEPS: usize = 50;

/// What the drawing was before each finished action, and what it was before each one
/// taken back.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct History {
    past: Vec<HabitatDraft>,
    future: Vec<HabitatDraft>,
}

impl History {
    /// An action is finished: `before` is what the drawing was. Whatever was taken back
    /// can no longer be done again.
    pub(crate) fn note(&mut self, before: HabitatDraft) {
        if self.past.len() >= STEPS {
            self.past.remove(0);
        }
        self.past.push(before);
        self.future.clear();
    }

    /// Takes the last action back. Returns whether there was one.
    pub(crate) fn back(&mut self, drawing: &mut HabitatDraft) -> bool {
        let Some(earlier) = self.past.pop() else { return false };
        self.future.push(std::mem::replace(drawing, earlier));
        true
    }

    /// Does again what was last taken back. Returns whether there was something.
    pub(crate) fn forth(&mut self, drawing: &mut HabitatDraft) -> bool {
        let Some(later) = self.future.pop() else { return false };
        self.past.push(std::mem::replace(drawing, later));
        true
    }

    /// Another drawing is on the canvas: the steps of the old one mean nothing to it.
    pub(crate) fn forget(&mut self) {
        self.past.clear();
        self.future.clear();
    }

    pub(crate) const fn has_past(&self) -> bool {
        !self.past.is_empty()
    }

    pub(crate) const fn has_future(&self) -> bool {
        !self.future.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use domain_habitat::PieceKind;
    use domain_math::Vec2;

    use super::*;

    /// A drawing with `count` barriers.
    fn drawing(count: u16) -> HabitatDraft {
        let mut draft = HabitatDraft::default();
        for index in 0..count {
            let west = f32::from(index).mul_add(12.0, 300.0);
            draft.place(PieceKind::Barrier, Vec2::new(west, 100.0), Vec2::new(west + 60.0, 300.0));
        }
        draft
    }

    #[test]
    fn a_step_is_taken_back_and_done_again() {
        let mut history = History::default();
        let mut now = drawing(0);
        assert!(!history.has_past() && !history.has_future(), "nothing done yet");
        assert!(!history.back(&mut now) && !history.forth(&mut now), "so nothing to take back");
        history.note(now.clone());
        now = drawing(1);
        history.note(now.clone());
        now = drawing(2);

        assert!(history.back(&mut now), "the second barrier goes");
        assert_eq!(now, drawing(1), "one is left");
        assert!(history.has_past() && history.has_future(), "both ways are open");
        assert!(history.back(&mut now) && now == drawing(0), "and the first");
        assert!(!history.back(&mut now), "no further");
        assert!(history.forth(&mut now) && now == drawing(1), "done again");
        assert!(history.forth(&mut now) && now == drawing(2), "and the second");
        assert!(!history.forth(&mut now), "nothing more to do again");
    }

    #[test]
    fn a_new_action_empties_what_could_be_done_again() {
        let mut history = History::default();
        let mut now = drawing(1);
        history.note(drawing(0));
        history.back(&mut now);
        assert!(history.has_future(), "one step to do again");
        history.note(now.clone());
        assert!(!history.has_future(), "a new action: the old future is gone");
        history.forget();
        assert!(!history.has_past(), "another drawing: no steps at all");
    }

    #[test]
    fn fifty_steps_are_kept_and_the_oldest_goes_first() {
        let mut history = History::default();
        for count in 0..60 {
            history.note(drawing(count));
        }
        let mut now = drawing(60);
        let mut taken = 0;
        while history.back(&mut now) {
            taken += 1;
        }
        assert_eq!(taken, STEPS, "fifty steps back");
        assert_eq!(now, drawing(10), "the ten oldest were let go");
    }
}
