//! The habitat creator: a draft, the selected tool and the drag in progress.

use domain_habitat::{Habitat, HabitatDraft, HabitatId, PieceId, PieceKind};
use domain_i18n::Msg;
use domain_math::{Rect, Vec2};

use super::history::History;
use super::{Leaving, Screen, Shell};

/// What a drag on the canvas does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Tool {
    Nursery,
    Refuge,
    #[default]
    Barrier,
    Impediment,
    TarPit,
    Move,
    Erase,
}

impl Tool {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 7] = [
        Self::Nursery,
        Self::Refuge,
        Self::Barrier,
        Self::Impediment,
        Self::TarPit,
        Self::Move,
        Self::Erase,
    ];

    /// The tools that draw a piece, and the ones that change what is drawn.
    pub(crate) const DRAW: [Self; 5] =
        [Self::Nursery, Self::Refuge, Self::Barrier, Self::Impediment, Self::TarPit];
    pub(crate) const CHANGE: [Self; 2] = [Self::Move, Self::Erase];

    /// One sentence on what the tool does, for the bar below the habitat.
    pub(crate) const fn hint(self) -> Msg {
        match self {
            Self::Nursery => Msg::ToolNurseryHint,
            Self::Refuge => Msg::ToolRefugeHint,
            Self::Barrier => Msg::ToolBarrierHint,
            Self::Impediment => Msg::ToolImpedimentHint,
            Self::TarPit => Msg::ToolTarPitHint,
            Self::Move => Msg::ToolMoveHint,
            Self::Erase => Msg::ToolEraseHint,
        }
    }

    pub(crate) const fn label(self) -> Msg {
        match self {
            Self::Nursery => Msg::ToolNursery,
            Self::Refuge => Msg::ToolRefuge,
            Self::Barrier => Msg::ToolBarrier,
            Self::Impediment => Msg::ToolImpediment,
            Self::TarPit => Msg::ToolTarPit,
            Self::Move => Msg::ToolMove,
            Self::Erase => Msg::ToolErase,
        }
    }

    /// The piece this tool draws, if it is a drawing tool.
    const fn draws(self) -> Option<PieceKind> {
        match self {
            Self::Nursery => Some(PieceKind::Nursery),
            Self::Refuge => Some(PieceKind::Refuge),
            Self::Barrier => Some(PieceKind::Barrier),
            Self::Impediment => Some(PieceKind::Impediment),
            Self::TarPit => Some(PieceKind::TarPit),
            Self::Move | Self::Erase => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Drag {
    /// Drawing a new piece from `from` to `to`.
    Drawing { kind: PieceKind, from: Vec2, to: Vec2 },
    /// Moving an existing piece; `last` is where the pointer was at the previous step.
    Moving { piece: PieceId, last: Vec2 },
}

/// How the drawing stands against what was last saved or loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Standing {
    /// A new habitat, or a built-in one, that nothing was done to yet.
    Fresh,
    /// The drawing differs from what was last saved or loaded.
    Unsaved,
    /// The drawing is what lies on disk under its name.
    Saved,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Creator {
    pub(crate) draft: HabitatDraft,
    pub(crate) tool: Tool,
    /// The saved habitat being edited; saving offers this name again. `None` for a new
    /// habitat and for one loaded from a built-in habitat.
    pub(crate) name: Option<String>,
    /// What the player wrote about the habitat; saved with it.
    pub(crate) description: String,
    drag: Option<Drag>,
    /// The drawing as it was last saved or loaded.
    kept: HabitatDraft,
    /// Whether `kept` lies on disk, as one of the player's habitats.
    stored: bool,
    /// The finished actions, to take back and do again.
    history: History,
    /// The drawing as it was when a piece was picked up to be moved.
    grabbed: Option<HabitatDraft>,
    /// Where the player was going when the name of the habitat had to be asked first.
    pub(crate) then: Option<Leaving>,
}

impl Creator {
    /// A new, empty habitat: nothing drawn, no name, nothing to take back. The
    /// selected tool stays.
    pub(crate) fn clear(&mut self) {
        self.draft = HabitatDraft::default();
        self.name = None;
        self.description.clear();
        self.drag = None;
        self.kept = HabitatDraft::default();
        self.stored = false;
        self.history.forget();
        self.grabbed = None;
        self.then = None;
    }

    /// One finished action: noted when it changed the drawing, and only then.
    fn finish(&mut self, before: HabitatDraft) {
        if before != self.draft {
            self.history.note(before);
        }
    }

    /// Empties the drawing. Name and description stay: it is a step like any other and
    /// can be taken back.
    pub(crate) fn reset(&mut self) {
        let before = std::mem::take(&mut self.draft);
        self.drag = None;
        self.grabbed = None;
        self.finish(before);
    }

    /// Takes the last finished action back; a drag in progress comes first.
    pub(crate) fn undo(&mut self) -> bool {
        !self.is_dragging() && self.history.back(&mut self.draft)
    }

    /// Does again what was last taken back.
    pub(crate) fn redo(&mut self) -> bool {
        !self.is_dragging() && self.history.forth(&mut self.draft)
    }

    pub(crate) const fn can_undo(&self) -> bool {
        self.history.has_past()
    }

    pub(crate) const fn can_redo(&self) -> bool {
        self.history.has_future()
    }

    /// Gives up what was drawn since the habitat was last saved or loaded.
    pub(crate) fn revert(&mut self) {
        self.draft = self.kept.clone();
        self.drag = None;
        self.grabbed = None;
        self.history.forget();
    }

    /// How the drawing stands against what was last saved or loaded.
    pub(crate) fn standing(&self) -> Standing {
        if self.draft != self.kept {
            Standing::Unsaved
        } else if self.stored {
            Standing::Saved
        } else {
            Standing::Fresh
        }
    }

    /// The drawing was written to disk as it is.
    pub(crate) fn mark_saved(&mut self) {
        self.kept = self.draft.clone();
        self.stored = true;
    }

    /// Puts `habitat` on the canvas to be changed, with its name and description if
    /// it is a saved one; the selected tool stays.
    pub(crate) fn load(&mut self, saved: Option<(String, String)>, habitat: &Habitat) {
        self.draft = HabitatDraft::from(habitat);
        self.kept = self.draft.clone();
        self.stored = saved.is_some();
        self.history.forget();
        self.grabbed = None;
        let (name, description) = saved.unzip();
        self.name = name;
        self.description = description.unwrap_or_default();
        self.drag = None;
    }

    /// The mouse button went down on the canvas at `point`.
    pub(crate) fn press(&mut self, point: Vec2) {
        self.drag = match self.tool {
            Tool::Erase => {
                if let Some(piece) = self.draft.pick(point) {
                    let before = self.draft.clone();
                    self.draft.remove(piece);
                    self.finish(before);
                }
                None
            }
            Tool::Move => {
                let picked = self.draft.pick(point);
                self.grabbed = picked.map(|_| self.draft.clone());
                picked.map(|piece| Drag::Moving { piece, last: point })
            }
            tool => tool.draws().map(|kind| Drag::Drawing { kind, from: point, to: point }),
        };
    }

    /// The pointer moved to `point` with the button held. Returns whether anything changed.
    pub(crate) fn drag_to(&mut self, point: Vec2) -> bool {
        match self.drag {
            Some(Drag::Drawing { kind, from, to }) if to != point => {
                self.drag = Some(Drag::Drawing { kind, from, to: point });
                true
            }
            Some(Drag::Moving { piece, last }) if last != point => {
                self.draft.move_by(piece, Vec2::new(point.x - last.x, point.y - last.y));
                self.drag = Some(Drag::Moving { piece, last: point });
                true
            }
            _ => false,
        }
    }

    /// The mouse button was released: a drawn piece is placed.
    pub(crate) fn release(&mut self) {
        let before = self.grabbed.take().unwrap_or_else(|| self.draft.clone());
        if let Some(Drag::Drawing { kind, from, to }) = self.drag.take() {
            self.draft.place(kind, from, to);
        }
        self.finish(before);
    }

    pub(crate) const fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The piece being drawn, to show while the button is still held.
    pub(crate) const fn preview(&self) -> Option<(PieceKind, Rect)> {
        match self.drag {
            Some(Drag::Drawing { kind, from, to }) => Some((kind, Rect::new(from, to))),
            _ => None,
        }
    }
}

impl Shell {
    /// Puts habitat number `index` of the list (built-in ones, then saved ones) on the canvas.
    pub(super) fn load_habitat(&mut self, index: usize) {
        let presets = HabitatId::ALL;
        let chosen = presets.get(index).map(|id| (None, id.build())).or_else(|| {
            let saved = self.customs.get(index.checked_sub(presets.len())?)?;
            Some((Some((saved.name.clone(), saved.description.clone())), saved.habitat.clone()))
        });
        if let Some((saved, habitat)) = chosen {
            self.creator.load(saved, &habitat);
            self.screen = Screen::Creator;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y)
    }

    fn creator(tool: Tool) -> Creator {
        Creator { tool, ..Creator::default() }
    }

    fn draw(creator: &mut Creator, from: Vec2, to: Vec2) {
        creator.press(from);
        creator.drag_to(to);
        creator.release();
    }

    #[test]
    fn every_tool_has_a_label() {
        for tool in Tool::ALL {
            assert!(!tool.label().text(domain_i18n::Locale::En).is_empty(), "{tool:?}");
        }
        assert_eq!(Tool::default(), Tool::Barrier, "the creator opens ready to draw barriers");
    }

    #[test]
    fn the_tools_are_sorted_into_drawing_and_changing_and_each_explains_itself() {
        let sorted: Vec<Tool> = Tool::DRAW.into_iter().chain(Tool::CHANGE).collect();
        assert_eq!(sorted, Tool::ALL, "every tool is in one of the two groups, in order");
        for tool in Tool::ALL {
            assert_eq!(tool.draws().is_some(), Tool::DRAW.contains(&tool), "{tool:?}");
            let hint = tool.hint().text(domain_i18n::Locale::En);
            assert!(hint.ends_with('.') && hint.len() > 20, "a whole sentence: {tool:?}");
        }
    }

    #[test]
    fn the_drawing_is_unsaved_as_soon_as_it_differs_from_what_was_saved_or_loaded() {
        let mut creator = creator(Tool::Barrier);
        assert_eq!(creator.standing(), Standing::Fresh, "a new habitat says nothing");
        creator.press(p(600.0, 200.0));
        creator.release();
        assert_eq!(creator.standing(), Standing::Fresh, "a click that changes nothing");
        draw(&mut creator, p(600.0, 200.0), p(700.0, 600.0));
        assert_eq!(creator.standing(), Standing::Unsaved, "a piece was drawn");
        creator.mark_saved();
        assert_eq!(creator.standing(), Standing::Saved, "it is on disk as it is");
        creator.tool = Tool::Erase;
        creator.press(p(650.0, 400.0));
        assert_eq!(creator.standing(), Standing::Unsaved, "changed again");

        let wall = HabitatId::TheWall.build();
        creator.load(None, &wall);
        assert_eq!(creator.standing(), Standing::Fresh, "a built-in one is nobody's yet");
        creator.load(Some(("Bog".to_owned(), String::new())), &wall);
        assert_eq!(creator.standing(), Standing::Saved, "one of the player's, untouched");
        creator.tool = Tool::Barrier;
        draw(&mut creator, p(900.0, 100.0), p(1000.0, 300.0));
        assert_eq!(creator.standing(), Standing::Unsaved, "and touched");
        creator.clear();
        assert_eq!(creator.standing(), Standing::Fresh, "reset starts a new one");
    }

    #[test]
    fn every_finished_action_is_one_step_to_take_back() {
        let mut creator = creator(Tool::Barrier);
        let blank = creator.draft.clone();
        creator.press(p(600.0, 200.0));
        creator.release();
        assert!(!creator.can_undo(), "a click that changes nothing is no step");

        draw(&mut creator, p(600.0, 200.0), p(700.0, 600.0));
        let drawn = creator.draft.clone();
        creator.tool = Tool::Move;
        creator.press(p(650.0, 400.0));
        creator.drag_to(p(680.0, 420.0));
        assert!(!creator.undo(), "not in the middle of a drag");
        creator.drag_to(p(750.0, 450.0));
        creator.release();
        let moved = creator.draft.clone();
        creator.press(p(300.0, 50.0));
        creator.release();
        creator.tool = Tool::Erase;
        creator.press(p(750.0, 450.0));
        assert_eq!(creator.draft, blank, "drawn, moved, erased");

        assert!(creator.undo() && creator.draft == moved, "the erasing is taken back");
        assert!(creator.undo() && creator.draft == drawn, "the whole move is one step");
        assert!(creator.undo() && creator.draft == blank, "then the drawing");
        assert!(!creator.undo() && !creator.can_undo(), "three actions, three steps");
        assert!(creator.redo() && creator.draft == drawn, "done again");
        assert!(creator.can_redo(), "two more could follow");
        creator.reset();
        assert!(!creator.can_redo(), "a new action empties redo");
        assert_eq!(creator.draft, blank, "reset empties the drawing");
        assert!(creator.undo() && creator.draft == drawn, "and can be taken back");
    }

    #[test]
    fn steps_belong_to_one_drawing_and_saving_keeps_them() {
        let mut creator = creator(Tool::Barrier);
        creator.load(Some(("Bog".to_owned(), "wet".to_owned())), &HabitatId::TheMire.build());
        let loaded = creator.draft.clone();
        draw(&mut creator, p(600.0, 100.0), p(700.0, 300.0));
        creator.mark_saved();
        let saved = creator.draft.clone();
        assert!(creator.can_undo(), "saving empties nothing");
        assert!(creator.undo(), "back to before the save");
        assert_eq!(creator.standing(), Standing::Unsaved, "which is not what is on disk");
        assert!(creator.redo(), "and forward again");
        assert_eq!(creator.standing(), Standing::Saved, "undone back to what was saved");

        creator.reset();
        assert_eq!(creator.name.as_deref(), Some("Bog"), "reset keeps the name");
        assert_eq!(creator.description, "wet", "and the description");
        assert_eq!(creator.standing(), Standing::Unsaved, "an empty drawing is a change");
        creator.revert();
        assert_eq!(creator.draft, saved, "given up: back to what was saved");
        assert_ne!(creator.draft, loaded, "not to what was loaded before that");
        assert!(!creator.can_undo() && !creator.can_redo(), "and no steps are left");

        draw(&mut creator, p(600.0, 100.0), p(700.0, 300.0));
        creator.load(None, &HabitatId::TheWall.build());
        assert!(!creator.can_undo(), "loading empties both");
        draw(&mut creator, p(900.0, 100.0), p(1000.0, 300.0));
        creator.clear();
        assert!(!creator.can_undo() && creator.name.is_none(), "a new habitat has no past");
    }

    #[test]
    fn dragging_with_a_drawing_tool_places_a_piece_on_release() {
        let mut creator = creator(Tool::Barrier);
        creator.press(p(600.0, 200.0));
        assert!(creator.is_dragging(), "the drag has started");
        assert!(creator.drag_to(p(700.0, 600.0)), "the preview grows");
        assert!(!creator.drag_to(p(700.0, 600.0)), "no movement, no change");
        let (kind, area) = creator.preview().expect("a preview while dragging");
        assert_eq!(
            (kind, area.width(), area.height()),
            (PieceKind::Barrier, 100.0, 400.0),
            "preview of the barrier"
        );
        assert!(
            creator.draft.build().unwrap().barriers().is_empty(),
            "nothing placed before the release"
        );
        creator.release();
        assert_eq!(creator.draft.build().unwrap().barriers().len(), 1, "placed on release");
        assert!(!creator.is_dragging() && creator.preview().is_none(), "the drag is over");
    }

    #[test]
    fn each_drawing_tool_draws_its_own_kind() {
        let mut creator = creator(Tool::Impediment);
        draw(&mut creator, p(500.0, 300.0), p(900.0, 700.0));
        creator.tool = Tool::Refuge;
        draw(&mut creator, p(1300.0, 200.0), p(1500.0, 700.0));
        creator.tool = Tool::Nursery;
        draw(&mut creator, p(50.0, 300.0), p(250.0, 600.0));
        let habitat = creator.draft.build().unwrap();
        assert_eq!(habitat.impediments().len(), 1, "one impediment");
        assert_eq!(habitat.refuge().min(), p(1300.0, 200.0), "the refuge was replaced");
        assert_eq!(habitat.nursery().max(), p(250.0, 600.0), "the nursery was replaced");
    }

    #[test]
    fn a_click_without_a_drag_places_nothing() {
        let mut creator = creator(Tool::Barrier);
        creator.press(p(600.0, 200.0));
        creator.release();
        assert_eq!(creator.draft, HabitatDraft::default(), "a mere click is a slip");
    }

    #[test]
    fn the_move_tool_drags_the_piece_under_the_pointer() {
        let mut creator = creator(Tool::Barrier);
        draw(&mut creator, p(600.0, 200.0), p(700.0, 600.0));
        creator.tool = Tool::Move;
        creator.press(p(650.0, 400.0));
        assert!(creator.preview().is_none(), "moving shows the piece itself, not a preview");
        creator.drag_to(p(680.0, 420.0));
        creator.drag_to(p(750.0, 450.0));
        creator.release();
        let habitat = creator.draft.build().unwrap();
        assert_eq!(
            habitat.barriers()[0].min(),
            p(700.0, 250.0),
            "moved by the total pointer travel"
        );
        creator.press(p(300.0, 50.0));
        assert!(!creator.is_dragging(), "nothing to move on open ground");
    }

    #[test]
    fn the_erase_tool_removes_what_is_clicked() {
        let mut creator = creator(Tool::Barrier);
        draw(&mut creator, p(600.0, 200.0), p(700.0, 600.0));
        creator.tool = Tool::Erase;
        creator.press(p(100.0, 400.0));
        assert_eq!(creator.draft.pieces().len(), 3, "the nursery cannot be erased");
        creator.press(p(650.0, 400.0));
        assert_eq!(creator.draft, HabitatDraft::default(), "the barrier is gone");
        assert!(!creator.is_dragging(), "erasing is a click, not a drag");
    }
}
