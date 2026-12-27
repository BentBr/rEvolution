//! What the habitat creator shows around its canvas: what is open, the tools, the hint
//! of the tool in the hand, and whether the drawing can be used.

use domain_i18n::Msg;

use super::creator::Standing;
use super::panel::Row;
use super::{Effect, Leaving, Notice, Screen, Shell, Tool, UiAction, flaw_text};

impl Shell {
    /// The rows of the creator, in the order top bar, tool rail, bottom bar.
    pub(super) fn creator_rows(&self) -> Vec<Row> {
        let creator = &self.creator;
        let flaw = creator.draft.build().err();
        let unnamed = || self.label(Msg::CreatorUnnamed);
        let mut rows = vec![
            self.back(),
            Row::Named {
                label: self.label(Msg::CreatorEditingLabel),
                name: creator.name.clone().unwrap_or_else(unnamed),
            },
        ];
        match creator.standing() {
            Standing::Fresh => {}
            Standing::Unsaved => {
                rows.push(Row::State { saved: false, text: self.label(Msg::CreatorUnsaved) });
            }
            Standing::Saved => {
                rows.push(Row::State { saved: true, text: self.label(Msg::CreatorSaved) });
            }
        }
        rows.push(self.button(Msg::CreatorLoad, UiAction::Open(Screen::HabitatList)));
        // Only a saved habitat can go out to others.
        if creator.name.is_some() {
            let share = if self.at_a_store() { Msg::CreatorPublish } else { Msg::CreatorShare };
            rows.push(self.button(share, UiAction::ShareHabitat));
        }
        // What is on disk can be removed from it.
        if let Some(place) = self.open_habitat() {
            let saved = self.customs.get(place);
            let named = if saved.is_some_and(|saved| self.subscribed_to(saved)) {
                Msg::HabitatUnsubscribeYes
            } else {
                Msg::CreatorDelete
            };
            rows.push(Row::Pictured(self.label(named), UiAction::AskDelete(place)));
        }
        // A drawing with a flaw cannot be saved: the button is there, switched off.
        let save = (self.label(Msg::CreatorSave), UiAction::Open(Screen::HabitatNameDialog));
        rows.push(if flaw.is_some() {
            Row::Idle(save.0, save.1)
        } else {
            Row::Button(save.0, save.1)
        });

        let groups: [(Msg, &[Tool]); 2] =
            [(Msg::CreatorGroupDraw, &Tool::DRAW), (Msg::CreatorGroupChange, &Tool::CHANGE)];
        for (heading, tools) in groups {
            rows.push(Row::Group(self.label(heading)));
            rows.extend(tools.iter().map(|tool| Row::Tool {
                caption: self.label(tool.label()),
                action: UiAction::Tool(*tool),
                chosen: *tool == creator.tool,
            }));
        }
        rows.push(Row::Icons(vec![
            (self.label(Msg::CreatorUndo), UiAction::Undo, creator.can_undo()),
            (self.label(Msg::CreatorRedo), UiAction::Redo, creator.can_redo()),
        ]));
        rows.push(self.button(Msg::CreatorClear, UiAction::ClearDraft));

        rows.push(Row::Hint {
            action: UiAction::Tool(creator.tool),
            name: self.label(creator.tool.label()),
            text: self.label(creator.tool.hint()),
        });
        rows.push(Row::Verdict {
            usable: flaw.is_none(),
            text: self.label(flaw.map_or(Msg::CreatorValid, flaw_text)),
        });
        rows
    }

    /// What is done to the drawing in the creator, or with it.
    pub(super) fn at_the_workbench(&mut self, action: UiAction) -> Vec<Effect> {
        let drawing = self.screen == Screen::Creator;
        match action {
            UiAction::Tool(tool) => self.creator.tool = tool,
            UiAction::ClearDraft => self.creator.reset(),
            UiAction::Undo if drawing => drop(self.creator.undo()),
            UiAction::Redo if drawing => drop(self.creator.redo()),
            UiAction::Discard => return self.discard(),
            UiAction::SaveAnd => return self.save_and(),
            // What goes out is the habitat as it was saved, not the canvas.
            UiAction::ShareHabitat if drawing => {
                return self.creator.name.clone().map(Effect::ShareHabitat).into_iter().collect();
            }
            _ => {}
        }
        Vec::new()
    }

    /// What saving the drawing came to: `said` is shown, and a habitat that is on disk
    /// now counts as saved.
    pub(crate) fn habitat_saved(&mut self, said: Notice) {
        let bound = self.bound.take();
        let Notice::HabitatSaved(name) = &said else {
            // Not saved: the drawing stays where it is, under the name it had, and so
            // does the player.
            self.waiting = None;
            self.notice = Some(said);
            return;
        };
        // Only now is it called that: a name that could not be saved is not its name.
        let name = name.clone();
        self.creator.name = Some(name.clone());
        self.creator.mark_saved();
        match bound {
            // Saved on the way to a habitat that was dropped: now that one takes the
            // canvas, and what is said is that it came.
            Some(Leaving::Drop) => self.open_dropped_after(name),
            // Saved on the way somewhere: on to there. The lists are read again by
            // whoever saved.
            Some(leaving) => {
                drop(self.leave_creator(leaving));
                self.notice = Some(said);
            }
            None => self.notice = Some(said),
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::PieceKind;
    use domain_i18n::Locale;
    use domain_math::Vec2;

    use super::super::panel::Layout;
    use super::super::{Carrier, Fault};
    use super::*;

    fn creator() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Creator;
        shell
    }

    fn buttons(shell: &Shell) -> Vec<String> {
        let rows = shell.panel().rows.into_iter();
        rows.filter_map(|row| match row {
            Row::Button(caption, _) => Some(caption),
            _ => None,
        })
        .collect()
    }

    fn overlap(shell: &mut Shell) {
        let (from, to) = (Vec2::new(100.0, 200.0), Vec2::new(300.0, 700.0));
        shell.creator.draft.place(PieceKind::Refuge, from, to);
    }

    #[test]
    fn the_creator_is_a_workbench_with_one_tool_in_the_hand() {
        let mut shell = creator();
        let panel = shell.panel();
        assert_eq!(panel.layout, Layout::Workbench, "the canvas stays free");
        let tools: Vec<(String, bool)> = panel
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Tool { caption, chosen, .. } => Some((caption.clone(), *chosen)),
                _ => None,
            })
            .collect();
        assert_eq!(tools.len(), 7, "every tool: {tools:?}");
        let chosen: Vec<&str> =
            tools.iter().filter(|tool| tool.1).map(|tool| tool.0.as_str()).collect();
        assert_eq!(chosen, ["Barrier"], "one tool is in the hand, said without brackets");
        let groups: Vec<&Row> =
            panel.rows.iter().filter(|row| matches!(row, Row::Group(_))).collect();
        assert_eq!(
            groups,
            [&Row::Group("Draw".to_owned()), &Row::Group("Change".to_owned())],
            "drawing apart from changing"
        );
        let hint =
            |of: &Shell| of.panel().rows.into_iter().find(|row| matches!(row, Row::Hint { .. }));
        assert_eq!(
            hint(&shell),
            Some(Row::Hint {
                action: UiAction::Tool(Tool::Barrier),
                name: "Barrier".to_owned(),
                text: "Drag a rectangle of solid ground. Evolies slide along it.".to_owned(),
            }),
            "the hint of the tool in the hand, and of no other"
        );
        shell.apply(UiAction::Tool(Tool::Erase));
        assert!(
            matches!(hint(&shell), Some(Row::Hint { name, .. }) if name == "Erase"),
            "it follows the tool"
        );
    }

    #[test]
    fn a_drawing_with_a_flaw_says_so_and_cannot_be_saved() {
        let mut shell = creator();
        let save = UiAction::Open(Screen::HabitatNameDialog);
        let rows = shell.panel().rows;
        let fine = Row::Verdict { usable: true, text: "This habitat can be used".to_owned() };
        assert!(rows.contains(&fine), "a usable drawing: {rows:?}");
        assert!(rows.contains(&Row::Button("Save habitat".to_owned(), save)), "can be saved");

        overlap(&mut shell);
        let after = shell.panel().rows;
        let flawed =
            Row::Verdict { usable: false, text: "Nursery and refuge must not overlap".to_owned() };
        assert!(after.contains(&flawed), "the flaw by name: {after:?}");
        assert!(after.contains(&Row::Idle("Save habitat".to_owned(), save)), "save is off");
        assert!(!buttons(&shell).contains(&"Save habitat".to_owned()), "and cannot be pressed");
    }

    #[test]
    fn the_creator_names_what_is_open_and_whether_it_is_saved() {
        let mut shell = creator();
        let named = |of: &Shell| {
            of.panel().rows.into_iter().find_map(|row| match row {
                Row::Named { label, name } => Some((label, name)),
                _ => None,
            })
        };
        let state = |of: &Shell| {
            of.panel().rows.into_iter().find_map(|row| match row {
                Row::State { saved, text } => Some((saved, text)),
                _ => None,
            })
        };
        assert_eq!(
            named(&shell),
            Some(("Editing".to_owned(), "New habitat".to_owned())),
            "a habitat without a name is a new one"
        );
        assert_eq!(state(&shell), None, "a new, untouched habitat shows no state");
        assert!(
            buttons(&shell).contains(&"Load habitat".to_owned())
                && buttons(&shell).contains(&"Reset".to_owned()),
            "load and reset: {:?}",
            buttons(&shell)
        );
        assert!(!buttons(&shell).contains(&"Share habitat".to_owned()), "nothing to share yet");

        shell
            .creator
            .load(Some(("Bog".to_owned(), String::new())), &shell.creator.draft.build().unwrap());
        assert_eq!(named(&shell).map(|named| named.1), Some("Bog".to_owned()), "its name");
        assert_eq!(state(&shell), Some((true, "Saved".to_owned())), "as it is on disk");
        assert!(buttons(&shell).contains(&"Share habitat".to_owned()), "a saved one can go out");
        shell.carrier = Carrier::Store;
        assert!(buttons(&shell).contains(&"Share in the Workshop".to_owned()), "at a store");

        shell.creator.press(Vec2::new(600.0, 200.0));
        shell.creator.drag_to(Vec2::new(700.0, 600.0));
        shell.creator.release();
        assert_eq!(state(&shell), Some((false, "Unsaved changes".to_owned())), "a piece drawn");
        shell.locale = Locale::De;
        assert_eq!(state(&shell), Some((false, "Nicht gespeichert".to_owned())), "German wording");
        assert!(buttons(&shell).contains(&"Zurücksetzen".to_owned()), "reset in German");
    }

    #[test]
    fn undo_and_redo_are_there_and_answer_only_when_there_is_a_step() {
        let mut shell = creator();
        let steps = |of: &Shell| {
            of.panel().rows.into_iter().find_map(|row| match row {
                Row::Icons(steps) => Some(steps),
                _ => None,
            })
        };
        let pair = |undo: bool, redo: bool| {
            Some(vec![
                ("Undo".to_owned(), UiAction::Undo, undo),
                ("Redo".to_owned(), UiAction::Redo, redo),
            ])
        };
        assert_eq!(steps(&shell), pair(false, false), "nothing done: both are dim");
        let blank = shell.creator.draft.clone();
        shell.creator.press(Vec2::new(600.0, 200.0));
        shell.creator.drag_to(Vec2::new(700.0, 600.0));
        shell.creator.release();
        assert_eq!(steps(&shell), pair(true, false), "one step to take back");
        shell.apply(UiAction::Undo);
        assert_eq!(shell.creator.draft, blank, "taken back");
        assert_eq!(steps(&shell), pair(false, true), "and one to do again");
        shell.apply(UiAction::Redo);
        assert_ne!(shell.creator.draft, blank, "done again");
        shell.apply(UiAction::ClearDraft);
        assert_eq!(shell.creator.draft, blank, "reset empties the drawing");
        shell.apply(UiAction::Undo);
        assert_ne!(shell.creator.draft, blank, "and is a step like any other");

        // The shortcut reaches the shell on every screen; only the creator answers.
        shell.screen = Screen::HabitatNameDialog;
        let before = shell.creator.draft.clone();
        shell.apply(UiAction::Undo);
        assert_eq!(shell.creator.draft, before, "not behind a dialog");
    }

    #[test]
    fn a_habitat_counts_as_saved_only_once_it_is_on_disk() {
        let mut shell = creator();
        shell.creator.name = Some("Bog".to_owned());
        shell.creator.press(Vec2::new(600.0, 200.0));
        shell.creator.drag_to(Vec2::new(700.0, 600.0));
        shell.creator.release();
        let failed = Notice::SaveFailed(Fault::Full);
        shell.habitat_saved(failed.clone());
        assert_eq!(shell.creator.standing(), Standing::Unsaved, "nothing was written");
        assert_eq!(shell.notice, Some(failed), "and the failure is said");
        shell.habitat_saved(Notice::HabitatSaved("Bog".to_owned()));
        assert_eq!(shell.creator.standing(), Standing::Saved, "written as it is");
        assert_eq!(shell.notice, Some(Notice::HabitatSaved("Bog".to_owned())), "and said");
    }

    #[test]
    fn a_save_under_another_name_that_fails_leaves_name_and_state_as_they_are() {
        let mut shell = creator();
        let habitat = shell.creator.draft.build().unwrap();
        shell.creator.load(Some(("Bog".to_owned(), String::new())), &habitat);
        let top = |of: &Shell| {
            let rows = of.panel().rows;
            let name = rows.iter().find_map(|row| match row {
                Row::Named { name, .. } => Some(name.clone()),
                _ => None,
            });
            let state = rows.iter().find_map(|row| match row {
                Row::State { saved, text } => Some((*saved, text.clone())),
                _ => None,
            });
            (name, state)
        };
        let saved = Some((true, "Saved".to_owned()));
        assert_eq!(top(&shell), (Some("Bog".to_owned()), saved.clone()), "Bog, as it is on disk");

        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        shell.name = "Marsh".to_owned();
        let effects = shell.apply(UiAction::Confirm);
        assert!(
            matches!(effects.as_slice(), [Effect::SaveHabitat { name, .. }] if name == "Marsh"),
            "sent to be saved as Marsh: {effects:?}"
        );
        let mut failed = shell.clone();
        failed.habitat_saved(Notice::HabitatNotSaved("Marsh".to_owned(), Fault::Full));
        assert_eq!(
            top(&failed),
            (Some("Bog".to_owned()), saved.clone()),
            "not saved: \"Saved\" still stands under Bog, the name that is on disk"
        );
        shell.habitat_saved(Notice::HabitatSaved("Marsh".to_owned()));
        assert_eq!(top(&shell), (Some("Marsh".to_owned()), saved), "saved: now it is Marsh");
    }
}
