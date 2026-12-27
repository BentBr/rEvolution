//! Leaving a drawing that is not saved: the question, and its three answers.

use domain_i18n::Msg;

use super::creator::Standing;
use super::panel::Row;
use super::{Effect, Leaving, Screen, Shell, UiAction};

impl Shell {
    /// Whether the creator is open on a drawing that differs from what was last saved
    /// or loaded.
    pub(super) fn unsaved(&self) -> bool {
        self.screen == Screen::Creator && self.creator.standing() == Standing::Unsaved
    }

    /// Goes where the player was going when the question came.
    pub(super) fn leave_creator(&mut self, leaving: Leaving) -> Vec<Effect> {
        match leaving {
            Leaving::Back => {
                self.screen = Screen::MainMenu;
                Vec::new()
            }
            Leaving::Load => {
                self.screen = Screen::HabitatList;
                vec![Effect::RefreshLibrary]
            }
            Leaving::Drop => {
                self.open_dropped();
                Vec::new()
            }
        }
    }

    /// "Without saving": what was changed is given up.
    pub(super) fn discard(&mut self) -> Vec<Effect> {
        let Screen::Unsaved(leaving) = self.screen else { return Vec::new() };
        self.creator.revert();
        self.leave_creator(leaving)
    }

    /// "Save and ...": a habitat without a name is asked for its name first.
    pub(super) fn save_and(&mut self) -> Vec<Effect> {
        let Screen::Unsaved(leaving) = self.screen else { return Vec::new() };
        let Ok(habitat) = self.creator.draft.build() else { return Vec::new() };
        let Some(name) = self.creator.name.clone() else {
            self.screen = Screen::Creator;
            let effects = self.open(Screen::HabitatNameDialog);
            self.creator.then = Some(leaving);
            return effects;
        };
        let description = self.creator.description.trim().to_owned();
        let mut effects = vec![Effect::SaveHabitat { name, description, habitat }];
        effects.extend(self.leave_saving(leaving));
        effects
    }

    /// Goes on after the drawing was sent to be saved - but only once it is safe
    /// ([`Shell::habitat_saved`]): until then the creator keeps it, and a save that
    /// fails leaves the player with the drawing and not somewhere else without it.
    pub(super) const fn leave_saving(&mut self, leaving: Leaving) -> Vec<Effect> {
        self.screen = Screen::Creator;
        self.bound = Some(leaving);
        Vec::new()
    }

    /// The question before a drawing with unsaved changes is left.
    pub(super) fn unsaved_rows(&self, leaving: Leaving) -> Vec<Row> {
        let unnamed = || self.label(Msg::CreatorUnnamed);
        let name = self.creator.name.clone().unwrap_or_else(unnamed);
        // The buttons name what happens: leave, or open another one.
        let (save, without) = match leaving {
            Leaving::Back => (Msg::UnsavedSaveLeave, Msg::UnsavedLeave),
            Leaving::Load | Leaving::Drop => (Msg::UnsavedSaveOpen, Msg::UnsavedOpen),
        };
        let save = self.label(save);
        let mut rows = vec![
            Row::Title(self.label(Msg::UnsavedTitle)),
            Row::Text(Msg::UnsavedText.with(self.locale, &[&name])),
        ];
        // A habitat that was dropped is the player's, whatever happens to the drawing.
        if let (Leaving::Drop, Some(came)) = (leaving, self.waiting_name()) {
            rows.push(Row::Text(Msg::UnsavedDropText.with(self.locale, &[came])));
        }
        rows.extend([
            self.button(Msg::UnsavedStay, UiAction::Cancel),
            self.button(without, UiAction::Discard),
            // A drawing with a flaw cannot be saved; the other two ways stay open.
            if self.creator.draft.build().is_ok() {
                Row::Button(save, UiAction::SaveAnd)
            } else {
                Row::Idle(save, UiAction::SaveAnd)
            },
        ]);
        rows
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::{HabitatDraft, HabitatId, PieceKind};
    use domain_i18n::Locale;
    use domain_math::Vec2;

    use super::*;
    use crate::shell::Notice;

    /// The creator with "Bog" open and a barrier drawn into it.
    fn changed() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Creator;
        shell.creator.load(Some(("Bog".to_owned(), "wet".to_owned())), &HabitatId::TheMire.build());
        barrier(&mut shell);
        shell
    }

    fn barrier(shell: &mut Shell) {
        shell.creator.press(Vec2::new(900.0, 100.0));
        shell.creator.drag_to(Vec2::new(1000.0, 300.0));
        shell.creator.release();
    }

    fn captions(shell: &Shell) -> Vec<String> {
        let rows = shell.panel().rows.into_iter();
        rows.filter_map(|row| match row {
            Row::Button(caption, _) | Row::Idle(caption, _) => Some(caption),
            _ => None,
        })
        .collect()
    }

    #[test]
    fn a_saved_or_untouched_drawing_is_left_without_a_question() {
        let mut shell = changed();
        shell.creator.mark_saved();
        assert_eq!(shell.apply(UiAction::Cancel), Vec::new(), "nothing to ask");
        assert_eq!(shell.screen, Screen::MainMenu, "straight out");
        shell.screen = Screen::Creator;
        assert_eq!(
            shell.apply(UiAction::Open(Screen::HabitatList)),
            vec![Effect::RefreshLibrary],
            "and straight to the list"
        );
        assert_eq!(shell.screen, Screen::HabitatList, "the list is open");
    }

    #[test]
    fn back_and_load_ask_first_and_escape_keeps_editing() {
        let mut shell = changed();
        let drawn = shell.creator.draft.clone();
        assert_eq!(shell.apply(UiAction::Cancel), Vec::new(), "back asks");
        assert_eq!(shell.screen, Screen::Unsaved(Leaving::Back), "the question");
        let rows = shell.panel().rows;
        assert!(
            rows.contains(&Row::Title("Save your changes first?".to_owned()))
                && rows.contains(&Row::Text("\"Bog\" has changes that are not saved.".to_owned())),
            "it names the habitat: {rows:?}"
        );
        assert_eq!(
            captions(&shell),
            ["Keep editing", "Leave without saving", "Save and leave"],
            "three ways out, each named by what happens"
        );
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Creator, "escape keeps editing");
        assert_eq!(shell.creator.draft, drawn, "and nothing is lost");

        shell.apply(UiAction::Open(Screen::HabitatList));
        assert_eq!(shell.screen, Screen::Unsaved(Leaving::Load), "load asks too");
        assert_eq!(
            captions(&shell),
            ["Keep editing", "Open without saving", "Save and open"],
            "and says open instead of leave"
        );
    }

    #[test]
    fn without_saving_gives_the_changes_up() {
        let mut shell = changed();
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.apply(UiAction::Discard), Vec::new(), "nothing is written");
        assert_eq!(shell.screen, Screen::MainMenu, "out of the creator");
        let saved = HabitatDraft::from(&HabitatId::TheMire.build());
        assert_eq!(shell.creator.draft, saved, "the drawing is what was saved again");

        barrier(&mut shell);
        shell.screen = Screen::Creator;
        shell.apply(UiAction::Open(Screen::HabitatList));
        assert_eq!(shell.apply(UiAction::Discard), vec![Effect::RefreshLibrary], "on to the list");
        assert_eq!(shell.screen, Screen::HabitatList, "which is open now");
        shell.screen = Screen::Creator;
        assert!(shell.apply(UiAction::Discard).is_empty(), "no question, no answer");
        assert_eq!(shell.screen, Screen::Creator, "nothing happens outside the question");
    }

    #[test]
    fn save_and_leave_saves_under_the_name_it_has() {
        let mut shell = changed();
        let habitat = shell.creator.draft.build().unwrap();
        shell.apply(UiAction::Cancel);
        let saving =
            Effect::SaveHabitat { name: "Bog".to_owned(), description: "wet".to_owned(), habitat };
        assert_eq!(shell.apply(UiAction::SaveAnd), vec![saving], "saved as it is");
        assert_eq!(shell.screen, Screen::Creator, "the drawing stays until it is safe");
        shell.habitat_saved(Notice::HabitatSaved("Bog".to_owned()));
        assert_eq!(shell.screen, Screen::MainMenu, "and out, once it is");

        shell.screen = Screen::Creator;
        shell.creator.press(Vec2::new(900.0, 400.0));
        shell.creator.drag_to(Vec2::new(1000.0, 600.0));
        shell.creator.release();
        shell.apply(UiAction::Open(Screen::HabitatList));
        let effects = shell.apply(UiAction::SaveAnd);
        assert!(
            matches!(effects.as_slice(), [Effect::SaveHabitat { name, .. }] if name == "Bog"),
            "on the way to the list it is saved first: {effects:?}"
        );
        shell.habitat_saved(Notice::HabitatSaved("Bog".to_owned()));
        assert_eq!(shell.screen, Screen::HabitatList, "and then the list is open");
    }

    #[test]
    fn a_habitat_without_a_name_is_asked_for_it_and_then_goes_on() {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Creator;
        barrier(&mut shell);
        shell.apply(UiAction::Open(Screen::HabitatList));
        assert_eq!(
            shell.panel().rows.get(1),
            Some(&Row::Text("\"New habitat\" has changes that are not saved.".to_owned())),
            "a new one is called that"
        );
        assert_eq!(shell.apply(UiAction::SaveAnd), Vec::new(), "nothing is saved yet");
        assert_eq!(shell.screen, Screen::HabitatNameDialog, "the name first");
        for character in "Reef".chars() {
            shell.apply(UiAction::Type(character));
        }
        let effects = shell.apply(UiAction::Confirm);
        assert!(
            matches!(effects.as_slice(), [Effect::SaveHabitat { name, .. }] if name == "Reef"),
            "saved under the name: {effects:?}"
        );
        assert_eq!(shell.screen, Screen::Creator, "the drawing stays until it is safe");
        shell.habitat_saved(Notice::HabitatSaved("Reef".to_owned()));
        assert_eq!(shell.screen, Screen::HabitatList, "then on to where the player was going");
        assert_eq!(shell.bound, None, "and the way is taken");

        // Giving the name up gives the way up too.
        shell.screen = Screen::Creator;
        shell.creator.clear();
        barrier(&mut shell);
        shell.apply(UiAction::Cancel);
        shell.apply(UiAction::SaveAnd);
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Creator, "back at the drawing");
        shell.apply(UiAction::Open(Screen::HabitatNameDialog));
        for character in "Reef two".chars() {
            shell.apply(UiAction::Type(character));
        }
        shell.apply(UiAction::Confirm);
        assert_eq!(shell.screen, Screen::Creator, "an ordinary save stays in the creator");
    }

    #[test]
    fn a_drawing_with_a_flaw_cannot_be_saved_on_the_way_out() {
        let mut shell = changed();
        let (from, to) = (Vec2::new(100.0, 200.0), Vec2::new(300.0, 700.0));
        shell.creator.draft.place(PieceKind::Refuge, from, to);
        shell.apply(UiAction::Cancel);
        let rows = shell.panel().rows;
        assert!(
            rows.contains(&Row::Idle("Save and leave".to_owned(), UiAction::SaveAnd)),
            "save is switched off: {rows:?}"
        );
        assert!(shell.apply(UiAction::SaveAnd).is_empty(), "and does nothing");
        assert_eq!(shell.screen, Screen::Unsaved(Leaving::Back), "the question stays");
        shell.apply(UiAction::Discard);
        assert_eq!(shell.screen, Screen::MainMenu, "the other two still work");
    }

    #[test]
    fn a_save_that_fails_on_the_way_out_keeps_the_player_at_the_drawing() {
        let fault = || Notice::HabitatNotSaved("Bog".to_owned(), crate::shell::Fault::Full);
        for (way, there) in [
            (UiAction::Open(Screen::HabitatList), Screen::HabitatList),
            (UiAction::Cancel, Screen::MainMenu),
        ] {
            let mut shell = changed();
            shell.apply(way);
            let effects = shell.apply(UiAction::SaveAnd);
            assert!(
                matches!(effects.as_slice(), [Effect::SaveHabitat { name, .. }] if name == "Bog"),
                "the drawing is sent to be saved, and nothing else yet: {effects:?}"
            );
            assert_eq!(shell.screen, Screen::Creator, "nowhere else before it is safe");

            let mut failed = shell.clone();
            failed.habitat_saved(fault());
            assert_eq!(failed.screen, Screen::Creator, "not saved: still at the drawing");
            assert!(failed.unsaved(), "which still has its changes");
            assert_eq!(failed.notice, Some(fault()), "and the failure is said");
            assert_eq!(failed.bound, None, "the way is given up");
            failed.habitat_saved(Notice::HabitatSaved("Bog".to_owned()));
            assert_eq!(failed.screen, Screen::Creator, "a later, ordinary save leads nowhere");

            shell.habitat_saved(Notice::HabitatSaved("Bog".to_owned()));
            assert_eq!(shell.screen, there, "saved: on to where the player was going");
            assert!(!shell.unsaved(), "with nothing left unsaved");
        }
    }
}
