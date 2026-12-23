//! An editable habitat: what the habitat creator works on.
//!
//! A [`HabitatDraft`] always has a nursery and a refuge and any number of
//! barriers and impediments. Pieces are placed by dragging out a rectangle,
//! moved, or removed; [`HabitatDraft::build`] turns the draft into a validated
//! [`Habitat`].

use domain_math::{Rect, Vec2};

use crate::{Habitat, HabitatFlaw};

/// Width of every habitat, in habitat units.
pub const STANDARD_WIDTH: f32 = 1600.0;
/// Height of every habitat, in habitat units.
pub const STANDARD_HEIGHT: f32 = 900.0;
/// Drags shorter than this on either axis are treated as slips and place nothing.
pub const MIN_PIECE_SIDE: f32 = 10.0;

/// What a piece of a habitat is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Nursery,
    Refuge,
    Barrier,
    Impediment,
    /// An impediment that also kills whoever stays too long.
    TarPit,
}

/// Names one piece of a draft. `index` counts within its kind; zones use `0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PieceId {
    pub kind: PieceKind,
    pub index: usize,
}

/// A habitat being edited.
#[derive(Debug, Clone, PartialEq)]
pub struct HabitatDraft {
    bounds: Rect,
    nursery: Rect,
    refuge: Rect,
    barriers: Vec<Rect>,
    impediments: Vec<Rect>,
    tar_pits: Vec<Rect>,
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
}

impl Default for HabitatDraft {
    /// An open plain: nursery in the west, refuge reaching the east edge, nothing in between.
    fn default() -> Self {
        Self {
            bounds: rect(0.0, 0.0, STANDARD_WIDTH, STANDARD_HEIGHT),
            nursery: rect(40.0, 100.0, 200.0, 800.0),
            refuge: rect(1400.0, 100.0, STANDARD_WIDTH, 800.0),
            barriers: Vec::new(),
            impediments: Vec::new(),
            tar_pits: Vec::new(),
        }
    }
}

impl From<&Habitat> for HabitatDraft {
    fn from(habitat: &Habitat) -> Self {
        Self {
            bounds: habitat.bounds(),
            nursery: habitat.nursery(),
            refuge: habitat.refuge(),
            barriers: habitat.barriers().to_vec(),
            impediments: habitat.impediments().to_vec(),
            tar_pits: habitat.tar_pits().to_vec(),
        }
    }
}

impl HabitatDraft {
    #[must_use]
    pub const fn bounds(&self) -> Rect {
        self.bounds
    }

    const fn clamped(&self, point: Vec2) -> Vec2 {
        let (low, high) = (self.bounds.min(), self.bounds.max());
        Vec2::new(point.x.max(low.x).min(high.x), point.y.max(low.y).min(high.y))
    }

    /// Places a piece spanning the two dragged corners, cut off at the bounds.
    ///
    /// A nursery or refuge replaces the existing one; barriers and impediments
    /// are added. Returns `None` (and changes nothing) when the drag was too small.
    pub fn place(&mut self, kind: PieceKind, from: Vec2, to: Vec2) -> Option<PieceId> {
        let (a, b) = (self.clamped(from), self.clamped(to));
        let area = rect(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
        if area.width() < MIN_PIECE_SIDE || area.height() < MIN_PIECE_SIDE {
            return None;
        }
        let index = match kind {
            PieceKind::Nursery => {
                self.nursery = area;
                0
            }
            PieceKind::Refuge => {
                self.refuge = area;
                0
            }
            PieceKind::Barrier => {
                self.barriers.push(area);
                self.barriers.len().saturating_sub(1)
            }
            PieceKind::Impediment => {
                self.impediments.push(area);
                self.impediments.len().saturating_sub(1)
            }
            PieceKind::TarPit => {
                self.tar_pits.push(area);
                self.tar_pits.len().saturating_sub(1)
            }
        };
        Some(PieceId { kind, index })
    }

    /// All pieces in drawing order: impediments, tar pits, zones, then barriers on top.
    #[must_use]
    pub fn pieces(&self) -> Vec<(PieceId, Rect)> {
        let listed = |kind, areas: &[Rect]| -> Vec<(PieceId, Rect)> {
            areas.iter().enumerate().map(|(index, area)| (PieceId { kind, index }, *area)).collect()
        };
        let mut pieces = listed(PieceKind::Impediment, &self.impediments);
        pieces.extend(listed(PieceKind::TarPit, &self.tar_pits));
        pieces.push((PieceId { kind: PieceKind::Nursery, index: 0 }, self.nursery));
        pieces.push((PieceId { kind: PieceKind::Refuge, index: 0 }, self.refuge));
        pieces.extend(listed(PieceKind::Barrier, &self.barriers));
        pieces
    }

    /// The topmost piece under `point`, if any.
    #[must_use]
    pub fn pick(&self, point: Vec2) -> Option<PieceId> {
        self.pieces().into_iter().rev().find(|(_, area)| area.contains(point)).map(|(id, _)| id)
    }

    fn slot(&mut self, id: PieceId) -> Option<&mut Rect> {
        match id.kind {
            PieceKind::Nursery => Some(&mut self.nursery),
            PieceKind::Refuge => Some(&mut self.refuge),
            PieceKind::Barrier => self.barriers.get_mut(id.index),
            PieceKind::Impediment => self.impediments.get_mut(id.index),
            PieceKind::TarPit => self.tar_pits.get_mut(id.index),
        }
    }

    /// Shifts a piece by `delta`, stopping at the bounds. Returns whether the piece exists.
    pub fn move_by(&mut self, id: PieceId, delta: Vec2) -> bool {
        let (low, high) = (self.bounds.min(), self.bounds.max());
        let Some(area) = self.slot(id) else { return false };
        let (min, max) = (area.min(), area.max());
        let dx = delta.x.min(high.x - max.x).max(low.x - min.x);
        let dy = delta.y.min(high.y - max.y).max(low.y - min.y);
        let shift = Vec2::new(dx, dy);
        *area = Rect::new(min.plus(shift), max.plus(shift));
        true
    }

    /// Removes a barrier, impediment or tar pit. Zones cannot be removed, only replaced.
    pub fn remove(&mut self, id: PieceId) -> bool {
        let list = match id.kind {
            PieceKind::Barrier => &mut self.barriers,
            PieceKind::Impediment => &mut self.impediments,
            PieceKind::TarPit => &mut self.tar_pits,
            PieceKind::Nursery | PieceKind::Refuge => return false,
        };
        if id.index < list.len() {
            list.remove(id.index);
            true
        } else {
            false
        }
    }

    /// The finished habitat, if the draft meets every rule.
    ///
    /// # Errors
    /// The first [`HabitatFlaw`] found by [`Habitat::validate`].
    pub fn build(&self) -> Result<Habitat, HabitatFlaw> {
        let habitat = Habitat::new(
            self.bounds,
            self.nursery,
            self.refuge,
            self.barriers.clone(),
            self.impediments.clone(),
        )
        .with_tar_pits(self.tar_pits.clone());
        habitat.validate().map(|()| habitat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HabitatId;

    const BARRIER: PieceKind = PieceKind::Barrier;

    fn p(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn the_default_draft_builds_an_open_plain() {
        let habitat = HabitatDraft::default().build().unwrap();
        assert_eq!(habitat, HabitatId::OpenPlain.build(), "the blank canvas is the open plain");
    }

    #[test]
    fn a_draft_from_a_habitat_builds_the_same_habitat() {
        let mire = HabitatId::TheMire.build();
        assert_eq!(HabitatDraft::from(&mire).build().unwrap(), mire, "round trip");
    }

    #[test]
    fn dragging_in_any_direction_places_the_same_piece() {
        let mut draft = HabitatDraft::default();
        let id = draft.place(BARRIER, p(700.0, 600.0), p(600.0, 200.0)).unwrap();
        assert_eq!(id, PieceId { kind: BARRIER, index: 0 }, "first barrier");
        let habitat = draft.build().unwrap();
        assert_eq!(
            habitat.barriers(),
            &[rect(600.0, 200.0, 700.0, 600.0)],
            "corners are normalised"
        );
    }

    #[test]
    fn pieces_are_cut_off_at_the_bounds() {
        let mut draft = HabitatDraft::default();
        draft.place(PieceKind::Impediment, p(1500.0, 850.0), p(1700.0, 990.0)).unwrap();
        let habitat = draft.build().unwrap();
        assert_eq!(
            habitat.impediments(),
            &[rect(1500.0, 850.0, 1600.0, 900.0)],
            "clamped to the habitat"
        );
    }

    #[test]
    fn a_slip_places_nothing() {
        let mut draft = HabitatDraft::default();
        assert_eq!(draft.place(BARRIER, p(500.0, 500.0), p(503.0, 700.0)), None, "3 units wide");
        assert_eq!(draft, HabitatDraft::default(), "the draft is unchanged");
    }

    #[test]
    fn placing_a_zone_replaces_it() {
        let mut draft = HabitatDraft::default();
        draft.place(PieceKind::Refuge, p(1000.0, 300.0), p(1200.0, 600.0)).unwrap();
        assert_eq!(
            draft.build().unwrap().refuge(),
            rect(1000.0, 300.0, 1200.0, 600.0),
            "new refuge"
        );
        assert_eq!(draft.pieces().len(), 2, "still exactly one nursery and one refuge");
    }

    #[test]
    fn pick_prefers_what_is_drawn_on_top() {
        let mut draft = HabitatDraft::default();
        draft.place(PieceKind::Impediment, p(500.0, 100.0), p(900.0, 800.0));
        let barrier = draft.place(BARRIER, p(600.0, 200.0), p(700.0, 700.0)).unwrap();
        assert_eq!(draft.pick(p(650.0, 400.0)), Some(barrier), "barrier lies on the impediment");
        assert_eq!(
            draft.pick(p(520.0, 400.0)).map(|id| id.kind),
            Some(PieceKind::Impediment),
            "bog only"
        );
        assert_eq!(
            draft.pick(p(100.0, 400.0)).map(|id| id.kind),
            Some(PieceKind::Nursery),
            "nursery"
        );
        assert_eq!(draft.pick(p(300.0, 50.0)), None, "open ground");
    }

    #[test]
    fn moving_stops_at_the_bounds() {
        let mut draft = HabitatDraft::default();
        let id = draft.place(BARRIER, p(600.0, 200.0), p(700.0, 600.0)).unwrap();
        assert!(draft.move_by(id, p(50.0, -500.0)), "the piece exists");
        assert_eq!(
            draft.build().unwrap().barriers(),
            &[rect(650.0, 0.0, 750.0, 400.0)],
            "stopped at the south edge"
        );
        assert!(!draft.move_by(PieceId { kind: BARRIER, index: 7 }, p(1.0, 1.0)), "no such piece");
    }

    #[test]
    fn a_tar_pit_is_placed_built_loaded_and_removed_like_an_impediment() {
        let mut draft = HabitatDraft::default();
        let pit = draft.place(PieceKind::TarPit, p(500.0, 100.0), p(900.0, 800.0)).unwrap();
        assert_eq!(pit, PieceId { kind: PieceKind::TarPit, index: 0 }, "the first tar pit");
        assert_eq!(draft.pick(p(650.0, 400.0)), Some(pit), "it can be picked up");
        let habitat = draft.build().expect("a tar pit breaks no rule");
        assert_eq!(habitat.tar_pits().len(), 1, "it is in the habitat");
        assert!(habitat.impediments().is_empty(), "and it is not a plain impediment");
        assert_eq!(HabitatDraft::from(&habitat), draft, "a loaded habitat keeps it");
        assert!(draft.remove(pit), "it can be removed");
        assert!(draft.build().unwrap().tar_pits().is_empty(), "then it is gone");
    }

    #[test]
    fn only_barriers_and_impediments_can_be_removed() {
        let mut draft = HabitatDraft::default();
        let id = draft.place(BARRIER, p(600.0, 200.0), p(700.0, 600.0)).unwrap();
        assert!(!draft.remove(PieceId { kind: PieceKind::Nursery, index: 0 }), "zones stay");
        assert!(draft.remove(id), "barrier removed");
        assert!(!draft.remove(id), "already gone");
        assert_eq!(draft, HabitatDraft::default(), "back to the blank canvas");
    }

    #[test]
    fn build_reports_a_flawed_draft() {
        let mut draft = HabitatDraft::default();
        draft.place(BARRIER, p(600.0, 200.0), p(620.0, 600.0)).unwrap();
        assert_eq!(draft.build(), Err(HabitatFlaw::BarrierTooThin), "20 wide can be tunnelled");
    }
}
