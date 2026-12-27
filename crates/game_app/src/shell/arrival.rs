//! A habitat file dropped on the window: what the window says while it hangs over it,
//! and where the habitat goes once it has come in.

use domain_habitat::Habitat;
use domain_i18n::Msg;

use super::{Leaving, Notice, Screen, Shell};

/// What a dropped file came to, after its film was shown where it was dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Arrived {
    /// The habitat it brought, or the one it turned out to be; none if it was refused.
    name: Option<String>,
    /// Whether the card of that habitat is still marked.
    ringed: bool,
    /// The drawing that was saved to make room for it in the creator.
    kept: Option<String>,
}

impl Shell {
    /// What the plate says while a file hangs over the window: in the creator the
    /// habitat will be opened, on the list it is added.
    pub(crate) fn drop_words(&self) -> (String, String) {
        let title =
            if self.screen == Screen::Creator { Msg::DropOpenTitle } else { Msg::DropAddTitle };
        (self.label(title), self.label(Msg::DropText))
    }

    /// The habitat a file brought, if `said` is about one that is the player's now -
    /// newly, or already.
    pub(crate) fn brought(&self, said: &Notice) -> Option<&Habitat> {
        let name = arrived(said)?;
        self.customs.iter().find(|saved| &saved.name == name).map(|saved| &saved.habitat)
    }

    /// Whether the habitat of a dropped file flies to its place: only a new one does,
    /// and not while the creator has to ask about its unsaved drawing first.
    pub(crate) fn flies(&self, said: &Notice) -> bool {
        let at_home = matches!(self.screen, Screen::Creator | Screen::HabitatList);
        at_home && is_new(said) && !self.unsaved() && self.brought(said).is_some()
    }

    /// A dropped file was taken in, or not: `said` is what came of it, and its film
    /// has been shown already. On the list the habitat is marked; the creator opens a
    /// new one - after asking, if its drawing has changes that are not saved.
    pub(crate) fn dropped(&mut self, said: Notice) {
        if self.screen == Screen::Creator && is_new(&said) && self.unsaved() {
            self.screen = Screen::Unsaved(Leaving::Drop);
            self.waiting = Some(said);
            return;
        }
        // Another file while the question is open: the last one is the one to open.
        // All of them are the player's already.
        if self.screen == Screen::Unsaved(Leaving::Drop) {
            if is_new(&said) {
                self.waiting = Some(said);
            }
            return;
        }
        let opens = self.screen == Screen::Creator && is_new(&said);
        self.arrive(said, opens);
    }

    /// What came of a dropped file is said, with the last picture of its film; the
    /// habitat it brought is marked, and put on the creator's canvas if it `opens`.
    fn arrive(&mut self, said: Notice, opens: bool) {
        let name = arrived(&said).cloned();
        let found = self.customs.iter().find(|saved| Some(&saved.name) == name.as_ref());
        if let Some(saved) = found.filter(|_| opens).cloned() {
            self.creator.load(Some((saved.name, saved.description)), &saved.habitat);
        }
        self.arrived = Some(Arrived { name, ringed: true, kept: None });
        self.notice = Some(said);
    }

    /// The creator's question is answered and its drawing is out of the way: the
    /// habitat that came in is opened, and now it is said that it is the player's.
    pub(super) fn open_dropped(&mut self) {
        self.screen = Screen::Creator;
        if let Some(said) = self.waiting.take() {
            self.arrive(said, true);
        }
    }

    /// The same, after the drawing `kept` was saved to make room: that is said as well.
    pub(super) fn open_dropped_after(&mut self, kept: String) {
        self.open_dropped();
        if let Some(came) = &mut self.arrived {
            came.kept = Some(kept);
        }
    }

    /// The drawing that was saved on the way to the habitat that has just come in.
    pub(super) fn kept(&self) -> Option<&String> {
        self.arrived.as_ref()?.kept.as_ref()
    }

    /// The habitat whose card is marked because a file has just brought it.
    pub(crate) fn marked(&self) -> Option<&str> {
        self.arrived.as_ref().filter(|came| came.ringed)?.name.as_deref()
    }

    /// The mark has been there long enough.
    pub(crate) const fn unmark(&mut self) {
        if let Some(came) = &mut self.arrived {
            came.ringed = false;
        }
    }

    /// The name of the habitat that came in while the creator asks about its drawing.
    pub(super) fn waiting_name(&self) -> Option<&String> {
        self.waiting.as_ref().and_then(arrived)
    }
}

/// The name of the habitat `said` is about, if it is one of the player's now.
const fn arrived(said: &Notice) -> Option<&String> {
    match said {
        Notice::HabitatImported(name)
        | Notice::HabitatRenamed { name, .. }
        | Notice::HabitatKnown(name) => Some(name),
        _ => None,
    }
}

/// Whether `said` is about a habitat that was not the player's before.
const fn is_new(said: &Notice) -> bool {
    matches!(said, Notice::HabitatImported(_) | Notice::HabitatRenamed { .. })
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::{HabitatDraft, HabitatId};
    use domain_i18n::Locale;
    use domain_math::Vec2;
    use infra_persistence::SavedHabitat;

    use super::super::{Effect, Row, UiAction};
    use super::*;

    fn saved(name: &str, id: HabitatId) -> SavedHabitat {
        SavedHabitat {
            format: 1,
            name: name.to_owned(),
            description: "from a friend".to_owned(),
            habitat: id.build(),
            mastered: false,
            imported: true,
            item: None,
            created: None,
            updated: None,
        }
    }

    fn shell(screen: Screen) -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.customs = vec![saved("Bog", HabitatId::TheMire), saved("Reef", HabitatId::Chicane)];
        shell.screen = screen;
        shell
    }

    fn came() -> Notice {
        Notice::HabitatImported("Reef".to_owned())
    }

    fn draw(shell: &mut Shell) {
        shell.creator.press(Vec2::new(900.0, 100.0));
        shell.creator.drag_to(Vec2::new(1000.0, 300.0));
        shell.creator.release();
    }

    #[test]
    fn the_plate_says_what_letting_go_does() {
        let (open, text) = shell(Screen::Creator).drop_words();
        assert_eq!(open, "Let go to open this habitat", "the creator opens it");
        assert_eq!(text, "It joins your habitats.", "and it is the player's either way");
        let (add, _) = shell(Screen::HabitatList).drop_words();
        assert_eq!(add, "Let go to add this habitat", "the list adds it");
    }

    #[test]
    fn on_the_list_a_dropped_habitat_is_marked_and_said() {
        let mut shell = shell(Screen::HabitatList);
        assert!(shell.flies(&came()), "a new one flies to its place");
        shell.dropped(came());
        assert_eq!(shell.screen, Screen::HabitatList, "the list stays");
        assert_eq!(shell.notice, Some(came()), "the overlay says it");
        let overlay = shell.overlay();
        assert_eq!(overlay.and_then(|shown| shown.still), Some(11), "its film has played already");
        let fresh: Vec<String> = shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| match row {
                Row::Card(card) if card.fresh => Some(card.title),
                _ => None,
            })
            .collect();
        assert_eq!(fresh, ["Reef"], "and its card has the ring");
        shell.unmark();
        assert_eq!(shell.marked(), None, "for a moment");
        assert_eq!(
            shell.overlay().and_then(|shown| shown.still),
            Some(11),
            "and the film does not start again when the ring goes"
        );
        shell.apply(UiAction::CloseNotice);
        assert_eq!(shell.arrived, None, "all of it is over with the next thing the player does");
    }

    #[test]
    fn a_habitat_the_player_has_already_gets_the_ring_and_does_not_fly() {
        let mut shell = shell(Screen::HabitatList);
        let known = Notice::HabitatKnown("Bog".to_owned());
        assert!(!shell.flies(&known), "nothing new, nothing flies");
        shell.dropped(known);
        assert_eq!(shell.marked(), Some("Bog"), "the ring goes round the one that exists");
        let mut refused = shell;
        assert!(!refused.flies(&Notice::HabitatNotOne), "what is refused does not fly");
        refused.dropped(Notice::HabitatNotOne);
        assert_eq!(refused.marked(), None, "and marks nothing");
        assert_eq!(refused.notice, Some(Notice::HabitatNotOne), "but says why");
    }

    #[test]
    fn the_creator_opens_a_dropped_habitat() {
        let mut shell = shell(Screen::Creator);
        assert!(shell.flies(&came()), "it flies onto the canvas");
        shell.dropped(came());
        assert_eq!(shell.screen, Screen::Creator, "the creator stays");
        assert_eq!(shell.creator.name.as_deref(), Some("Reef"), "with the new habitat open");
        let chicane = HabitatDraft::from(&HabitatId::Chicane.build());
        assert_eq!(shell.creator.draft, chicane, "as it came");
        assert_eq!(shell.creator.description, "from a friend", "with what its maker wrote");
        assert_eq!(
            shell.overlay().and_then(|shown| shown.more),
            Some("It is open in the creator.".to_owned()),
            "and the overlay says where it is"
        );
        let mut known = shell;
        known.dropped(Notice::HabitatKnown("Bog".to_owned()));
        assert_eq!(known.creator.name.as_deref(), Some("Reef"), "one the player has is not opened");
    }

    #[test]
    fn with_unsaved_changes_the_creator_asks_first_and_the_habitat_is_the_players_anyway() {
        let mut shell = shell(Screen::Creator);
        shell.apply(UiAction::LoadHabitat(HabitatId::ALL.len()));
        draw(&mut shell);
        assert!(!shell.flies(&came()), "nothing flies over a question");
        shell.dropped(came());
        assert_eq!(shell.screen, Screen::Unsaved(Leaving::Drop), "the question comes");
        assert_eq!(shell.notice, None, "and the overlay waits for the answer");
        let rows = shell.panel().rows;
        let told =
            Row::Text("\"Reef\" is one of your habitats now, whatever you choose here.".to_owned());
        assert!(rows.contains(&told), "it says that the habitat is safe: {rows:?}");
        assert!(
            rows.contains(&Row::Button("Open without saving".to_owned(), UiAction::Discard)),
            "and the buttons speak of opening"
        );

        let mut stays = shell.clone();
        stays.apply(UiAction::Cancel);
        assert_eq!(stays.screen, Screen::Creator, "keep editing");
        assert_eq!(stays.creator.name.as_deref(), Some("Bog"), "the drawing is still there");
        assert_eq!(stays.waiting, None, "and the question is over");

        let mut opens = shell.clone();
        assert_eq!(opens.apply(UiAction::Discard), [], "without saving");
        assert_eq!(opens.creator.name.as_deref(), Some("Reef"), "the new one is open");
        assert_eq!(opens.notice, Some(came()), "and now it is said");

        let effects = shell.apply(UiAction::SaveAnd);
        assert!(
            matches!(effects.first(), Some(Effect::SaveHabitat { name, .. }) if name == "Bog"),
            "save and open: the drawing is saved first: {effects:?}"
        );
        assert_eq!(shell.screen, Screen::Creator, "back in the creator");
        assert_eq!(
            shell.creator.name.as_deref(),
            Some("Bog"),
            "the drawing stays until it is safe"
        );

        let mut failed = shell.clone();
        let fault = Notice::HabitatNotSaved("Bog".to_owned(), crate::shell::Fault::Full);
        failed.habitat_saved(fault.clone());
        assert_eq!(failed.creator.name.as_deref(), Some("Bog"), "not saved: the drawing is kept");
        assert!(failed.unsaved(), "with its changes");
        assert_eq!(failed.notice, Some(fault), "and the failure is said");
        assert_eq!(failed.waiting, None, "the new habitat waits no longer; it is on the list");

        shell.habitat_saved(Notice::HabitatSaved("Bog".to_owned()));
        assert_eq!(shell.creator.name.as_deref(), Some("Reef"), "saved: now the new one is open");
        assert_eq!(shell.notice, Some(came()), "and one overlay stands for both");
        assert_eq!(
            shell.overlay().and_then(|shown| shown.more),
            Some("It is open in the creator. \"Bog\" is saved.".to_owned()),
            "which also says that the drawing is safe"
        );
        shell.apply(UiAction::CloseNotice);
        shell.notice = Some(came());
        assert_eq!(
            shell.overlay().and_then(|shown| shown.more),
            Some("It is open in the creator.".to_owned()),
            "once: a later arrival has no drawing to speak of"
        );
        assert!(!shell.unsaved(), "nothing is unsaved in it");
    }

    #[test]
    fn of_several_files_dropped_on_a_changed_drawing_the_last_one_is_opened() {
        let mut shell = shell(Screen::Creator);
        shell.customs.push(saved("Cave", HabitatId::TheWall));
        shell.apply(UiAction::LoadHabitat(HabitatId::ALL.len()));
        draw(&mut shell);
        let cave = Notice::HabitatImported("Cave".to_owned());
        shell.dropped(came());
        assert!(!shell.flies(&cave), "nothing flies over the question");
        shell.dropped(cave.clone());
        assert_eq!(shell.screen, Screen::Unsaved(Leaving::Drop), "the question stays");
        assert_eq!(shell.notice, None, "and nothing is said over it");
        shell.dropped(Notice::HabitatKnown("Bog".to_owned()));
        assert_eq!(shell.waiting, Some(cave.clone()), "one the player had does not take its place");
        let told =
            Row::Text("\"Cave\" is one of your habitats now, whatever you choose here.".to_owned());
        assert!(shell.panel().rows.contains(&told), "the question names the last one");
        shell.apply(UiAction::Discard);
        assert_eq!(shell.creator.name.as_deref(), Some("Cave"), "the last one is opened");
        assert_eq!(shell.notice, Some(cave), "and said");
    }

    #[test]
    fn nothing_flies_where_habitats_are_not_at_home() {
        for screen in [Screen::HabitatNameDialog, Screen::DeleteHabitat, Screen::MainMenu] {
            assert!(!shell(screen).flies(&came()), "{screen:?} has no place for it to land");
        }
    }
}
