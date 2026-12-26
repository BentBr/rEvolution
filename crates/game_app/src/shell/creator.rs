//! The habitat creator: a draft, the selected tool and the drag in progress.

use domain_habitat::{Habitat, HabitatDraft, HabitatId, PieceId, PieceKind};
use domain_i18n::Msg;
use domain_math::{Rect, Vec2};

use super::{Screen, Shell};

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
    pub(crate) const ALL: [Self; 7] = [
        Self::Nursery,
        Self::Refuge,
        Self::Barrier,
        Self::Impediment,
        Self::TarPit,
        Self::Move,
        Self::Erase,
    ];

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
}

impl Creator {
    /// Back to the blank canvas; the selected tool stays.
    pub(crate) fn clear(&mut self) {
        self.draft = HabitatDraft::default();
        self.name = None;
        self.description.clear();
        self.drag = None;
    }

    /// Puts `habitat` on the canvas to be changed, with its name and description if
    /// it is a saved one; the selected tool stays.
    pub(crate) fn load(&mut self, saved: Option<(String, String)>, habitat: &Habitat) {
        self.draft = HabitatDraft::from(habitat);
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
                    self.draft.remove(piece);
                }
                None
            }
            Tool::Move => self.draft.pick(point).map(|piece| Drag::Moving { piece, last: point }),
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
        if let Some(Drag::Drawing { kind, from, to }) = self.drag.take() {
            self.draft.place(kind, from, to);
        }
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
