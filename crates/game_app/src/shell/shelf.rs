//! The player's own habitats beside the built-in ones: in which order a list shows
//! them, and how one of them is removed.

use domain_habitat::HabitatId;
use domain_i18n::Msg;
use infra_persistence::SavedHabitat;

use super::panel::{Aside, Card, Picture, Row};
use super::{Effect, Notice, Screen, Shell, UiAction};

/// The habitat the player was asked about, and where the question came up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Doomed {
    pub(crate) name: String,
    /// In the creator, with the habitat on its canvas - not on the list.
    pub(crate) in_creator: bool,
}

/// What a list of habitats has besides the cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shelf {
    /// To choose from, and nothing else.
    Choice,
    /// Where habitats are at home: it says how more get here, and each of the
    /// player's own can be removed.
    Home,
}

impl Shell {
    /// The places of the player's habitats in `customs`, the newest first. One
    /// without a date is older than any with one; among equals the name decides.
    fn newest_first(&self) -> Vec<usize> {
        let age = |saved: &SavedHabitat| saved.updated.or(saved.created);
        let mut places: Vec<usize> = (0..self.customs.len()).collect();
        places.sort_by(|left, right| {
            let (left, right) = (self.customs.get(*left), self.customs.get(*right));
            let dates = right.and_then(age).cmp(&left.and_then(age));
            dates.then_with(|| left.map(|saved| &saved.name).cmp(&right.map(|saved| &saved.name)))
        });
        places
    }

    /// `cards` - one per habitat, the built-in ones first, as the lists count them -
    /// in the order a page shows them: the player's own first, the newest of them
    /// first, then the built-in ones, each part under its title.
    pub(super) fn shelved(&self, cards: Vec<Row>, kind: Shelf) -> Vec<Row> {
        let mut cards: Vec<Option<Row>> = cards.into_iter().map(Some).collect();
        let presets = HabitatId::ALL.len();
        let home = kind == Shelf::Home;
        let mut rows = Vec::new();
        if home || !self.customs.is_empty() {
            let store = self.at_a_store();
            let hint = if store { Msg::HabitatWorkshopHint } else { Msg::HabitatDropHint };
            rows.push(Row::Section {
                title: self.label(Msg::HabitatsOwn),
                aside: home.then(|| Aside { store, text: self.label(hint) }),
            });
        }
        for place in self.newest_first() {
            let card = place.checked_add(presets).and_then(|at| cards.get_mut(at)?.take());
            let Some(Row::Card(card)) = card else { continue };
            let remove = self.customs.get(place).filter(|_| home).map(|saved| {
                let named = if self.subscribed_to(saved) {
                    Msg::HabitatUnsubscribeYes
                } else {
                    Msg::HabitatDeleteYes
                };
                (UiAction::AskDelete(place), self.label(named))
            });
            let fresh = self.marked() == Some(card.title.as_str());
            rows.push(Row::Card(Card { fresh, remove, ..card }));
        }
        rows.push(Row::Section { title: self.label(Msg::HabitatsBuiltIn), aside: None });
        rows.extend(cards.into_iter().take(presets).flatten());
        rows
    }

    /// When a habitat of the player's own came to be among the habitats - created, or
    /// added when somebody else made it - and when it was changed after that. Only the
    /// day, as the language writes it; a file from before there were dates has none.
    pub(super) fn dates(&self, saved: &SavedHabitat) -> Vec<(String, String)> {
        let came = if saved.imported { Msg::HabitatAdded } else { Msg::HabitatCreated };
        let created = saved.created.map(|at| (self.label(came), at.day(self.locale)));
        let changed = saved.updated.filter(|at| saved.created.is_none_or(|first| *at > first));
        let updated = changed.map(|at| (self.label(Msg::HabitatUpdated), at.day(self.locale)));
        created.into_iter().chain(updated).collect()
    }

    /// Whether the store brings this habitat to the player: removing it then means
    /// ending that first, or it comes back. Without the store nobody knows - a
    /// habitat that came from there is taken to be subscribed to.
    pub(crate) fn subscribed_to(&self, saved: &SavedHabitat) -> bool {
        saved.item.is_some_and(|item| {
            if self.at_a_store() { self.subscribed.contains(&item) } else { saved.imported }
        })
    }

    /// The place of the habitat on the creator's canvas among the player's own, if it
    /// is one of them.
    pub(super) fn open_habitat(&self) -> Option<usize> {
        let name = self.creator.name.as_ref()?;
        self.customs.iter().position(|saved| &saved.name == name)
    }

    /// Asks whether the habitat at this place among the player's own is removed.
    pub(super) fn ask_delete(&mut self, place: usize) {
        let home = matches!(self.screen, Screen::Creator | Screen::HabitatList);
        let Some(saved) = self.customs.get(place).filter(|_| home) else { return };
        let in_creator = self.screen == Screen::Creator;
        self.doomed = Some(Doomed { name: saved.name.clone(), in_creator });
        self.screen = Screen::DeleteHabitat;
    }

    fn doomed_habitat(&self) -> Option<&SavedHabitat> {
        let doomed = self.doomed.as_ref()?;
        self.customs.iter().find(|saved| saved.name == doomed.name)
    }

    /// The question before a habitat is removed: its picture and name, what is lost
    /// and what is not.
    pub(super) fn delete_rows(&self) -> Vec<Row> {
        let Some(saved) = self.doomed_habitat() else { return vec![self.back()] };
        let parting = self.subscribed_to(saved);
        let (title, text, yes) = if parting {
            (Msg::HabitatUnsubscribeTitle, Msg::HabitatUnsubscribeText, Msg::HabitatUnsubscribeYes)
        } else {
            (Msg::HabitatDeleteTitle, Msg::HabitatDeleteText, Msg::HabitatDeleteYes)
        };
        let mut rows = vec![
            Row::Title(title.with(self.locale, &[&saved.name])),
            Row::Card(Card {
                picture: Picture::Habitat(Box::new(saved.habitat.clone())),
                title: saved.name.clone(),
                lines: Vec::new(),
                action: None,
                chosen: false,
                standing: None,
                remove: None,
                fresh: false,
                dates: self.dates(saved),
            }),
            Row::Text(self.label(text)),
        ];
        // What the player gave to the store stays there.
        if !saved.imported && saved.item.is_some() {
            rows.push(Row::Text(self.label(Msg::HabitatDeleteShared)));
        }
        rows.push(self.button(Msg::HabitatDeleteNo, UiAction::Cancel));
        rows.push(self.button(yes, UiAction::DeleteHabitat));
        rows
    }

    /// Where the question about removing a habitat came up, and back there.
    pub(super) fn back_from_delete(&mut self) -> Screen {
        let in_creator = self.doomed.take().is_some_and(|doomed| doomed.in_creator);
        if in_creator { Screen::Creator } else { Screen::HabitatList }
    }

    /// Removes the habitat that was asked about. One the store brings is given up
    /// there first; it is removed once the store has said so.
    pub(super) fn delete(&mut self) -> Vec<Effect> {
        if self.screen != Screen::DeleteHabitat {
            return Vec::new();
        }
        let chosen = self
            .doomed_habitat()
            .map(|saved| (saved.name.clone(), saved.item.filter(|_| self.subscribed_to(saved))));
        self.screen = self.back_from_delete();
        match chosen {
            Some((name, Some(item))) => vec![Effect::Unsubscribe { name, item }],
            Some((name, None)) => vec![Effect::DeleteHabitat(name)],
            None => Vec::new(),
        }
    }

    /// What removing a habitat came to: `said` is shown. If the one on the creator's
    /// canvas is gone, the canvas is a new, empty habitat.
    pub(crate) fn habitat_gone(&mut self, said: Notice) {
        if let Notice::HabitatDeleted(name) | Notice::HabitatUnsubscribed(name) = &said
            && self.creator.name.as_ref() == Some(name)
        {
            self.creator.clear();
        }
        self.notice = Some(said);
    }

    /// Everything the creator can open: the player's habitats, then the built-in ones.
    pub(super) fn habitat_list(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::CreatorLoad))];
        rows.extend(self.shelved(self.habitat_cards(None, UiAction::LoadHabitat), Shelf::Home));
        rows.push(self.back());
        rows
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatDraft;
    use domain_i18n::{DateTime, Locale};

    use super::super::Carrier;
    use super::*;

    fn saved(name: &str, day: u8) -> SavedHabitat {
        let date = DateTime::new(2026, 12, day, 12, 0, 0);
        SavedHabitat {
            format: 1,
            name: name.to_owned(),
            description: String::new(),
            habitat: HabitatId::TheWall.build(),
            mastered: false,
            imported: false,
            item: None,
            created: date,
            updated: date,
        }
    }

    fn shell(customs: Vec<SavedHabitat>) -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.customs = customs;
        shell.screen = Screen::HabitatList;
        shell
    }

    fn titles(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .filter_map(|row| match row {
                Row::Section { title, .. } => Some(format!("# {title}")),
                Row::Card(card) => Some(card.title.clone()),
                _ => None,
            })
            .collect()
    }

    fn dates_of(shell: &Shell, name: &str) -> Vec<(String, String)> {
        let rows = shell.panel().rows.into_iter();
        let card = rows.filter_map(|row| if let Row::Card(card) = row { Some(card) } else { None });
        card.filter(|card| card.title == name).map(|card| card.dates).next().unwrap_or_default()
    }

    #[test]
    fn a_habitat_of_ones_own_shows_when_it_came_and_when_it_changed() {
        let pair = |word: &str, day: &str| (word.to_owned(), day.to_owned());
        let mut changed = saved("Bog", 3);
        changed.updated = DateTime::new(2026, 12, 24, 9, 30, 0);
        let mut theirs = saved("Cove", 5);
        theirs.imported = true;
        let mut undated = saved("Attic", 1);
        (undated.created, undated.updated) = (None, None);
        let mut same_day = saved("Dune", 7);
        same_day.updated = DateTime::new(2026, 12, 7, 18, 0, 0);
        let mut shell = shell(vec![changed, theirs, undated, same_day, saved("Eddy", 9)]);
        assert_eq!(
            dates_of(&shell, "Bog"),
            [pair("Created", "03/12/2026"), pair("Updated", "24/12/2026")],
            "created, and saved again later"
        );
        assert_eq!(dates_of(&shell, "Cove"), [pair("Added", "05/12/2026")], "somebody else's came");
        assert_eq!(dates_of(&shell, "Attic"), [], "a file from before there were dates has none");
        assert_eq!(
            dates_of(&shell, "Dune"),
            [pair("Created", "07/12/2026"), pair("Updated", "07/12/2026")],
            "saved again on the same day is saved again"
        );
        assert_eq!(dates_of(&shell, "Eddy"), [pair("Created", "09/12/2026")], "never changed: one");
        assert_eq!(dates_of(&shell, "The Wall"), [], "a built-in habitat has none");
        // Only the day, in the order of the language.
        for (locale, day) in [
            (Locale::De, "03.12.2026"),
            (Locale::Nl, "03-12-2026"),
            (Locale::Sv, "2026-12-03"),
            (Locale::Fr, "03/12/2026"),
        ] {
            shell.locale = locale;
            let shown = dates_of(&shell, "Bog");
            assert_eq!(shown.first().map(|(_, date)| date.as_str()), Some(day), "{locale:?}");
        }
        shell.locale = Locale::De;
        let words: Vec<String> =
            dates_of(&shell, "Bog").into_iter().map(|(word, _)| word).collect();
        assert_eq!(words, ["Erstellt", "Geändert"], "and the words in the language");
        // Wherever a habitat is chosen for an experiment, and in the question about it.
        shell.locale = Locale::En;
        shell.screen = Screen::HabitatPicker;
        assert_eq!(dates_of(&shell, "Bog").len(), 2, "in the picker of the setup");
        shell.screen = Screen::HabitatList;
        let place = shell.customs.iter().position(|saved| saved.name == "Bog").unwrap();
        shell.apply(UiAction::AskDelete(place));
        assert_eq!(shell.screen, Screen::DeleteHabitat, "the question about removing it");
        assert_eq!(dates_of(&shell, "Bog").len(), 2, "shows both as well");
    }

    #[test]
    fn the_players_habitats_come_first_the_newest_of_them_first() {
        let mut undated = saved("Attic", 1);
        (undated.created, undated.updated) = (None, None);
        let shell = shell(vec![saved("Bog", 3), undated, saved("Cove", 20), saved("Alley", 3)]);
        let shown = titles(&shell.habitat_list());
        assert_eq!(
            shown.iter().take(7).map(String::as_str).collect::<Vec<_>>(),
            [
                "# Your habitats",
                "Cove",
                "Alley",
                "Bog",
                "Attic",
                "# Built-in habitats",
                "Open Plain"
            ],
            "newest first, the same day by name, one without a date last; no suffix"
        );
        assert_eq!(shown.len(), 2 + 4 + HabitatId::ALL.len(), "and every habitat is there once");
    }

    #[test]
    fn a_card_still_opens_its_own_habitat_wherever_it_stands() {
        let mut shell = shell(vec![saved("Bog", 3), saved("Cove", 20)]);
        let rows = shell.habitat_list();
        let first = rows.iter().find_map(|row| match row {
            Row::Card(card) => card.action,
            _ => None,
        });
        assert!(first.is_some(), "the first card can be clicked");
        if let Some(action) = first {
            shell.apply(action);
        }
        assert_eq!(shell.creator.name.as_deref(), Some("Cove"), "the newest one, shown first");
    }

    #[test]
    fn only_the_players_own_can_be_removed_and_only_where_they_are_at_home() {
        let shell = shell(vec![saved("Bog", 3)]);
        let removable = |rows: &[Row]| {
            rows.iter()
                .filter_map(|row| match row {
                    Row::Card(Card { title, remove: Some((action, named)), .. }) => {
                        Some((title.clone(), *action, named.clone()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            removable(&shell.habitat_list()),
            [("Bog".to_owned(), UiAction::AskDelete(0), "Delete habitat".to_owned())],
            "the list of the creator: the player's own, never a built-in one"
        );
        assert_eq!(removable(&shell.habitat_picker()), [], "not where one is only chosen");
        let aside = |rows: &[Row]| {
            rows.iter().find_map(|row| match row {
                Row::Section { aside, .. } => aside.clone(),
                _ => None,
            })
        };
        assert!(
            aside(&shell.habitat_list()).is_some_and(|aside| !aside.store),
            "the list says that a file can be dropped"
        );
        assert_eq!(aside(&shell.habitat_picker()), None, "the picker takes no files");
    }

    #[test]
    fn without_own_habitats_the_list_has_the_hint_and_the_picker_only_the_built_in_ones() {
        let mut shell = shell(Vec::new());
        assert_eq!(
            titles(&shell.habitat_list()).iter().take(2).map(String::as_str).collect::<Vec<_>>(),
            ["# Your habitats", "# Built-in habitats"],
            "the first part is only its line"
        );
        assert_eq!(
            titles(&shell.habitat_picker()).first().map(String::as_str),
            Some("# Built-in habitats"),
            "the picker has nothing to say about what is not there"
        );
        shell.carrier = Carrier::Store;
        let at_store = shell.habitat_list().into_iter().find_map(|row| match row {
            Row::Section { aside: Some(aside), .. } => Some(aside),
            _ => None,
        });
        assert!(at_store.is_some_and(|aside| aside.store), "at a store they come by themselves");
    }

    #[test]
    fn deleting_asks_first_and_keeping_it_changes_nothing() {
        let mut shell = shell(vec![saved("Bog", 3)]);
        assert_eq!(shell.apply(UiAction::AskDelete(0)), [], "nothing happens yet");
        assert_eq!(shell.screen, Screen::DeleteHabitat, "the question comes");
        let rows = shell.panel().rows;
        assert_eq!(rows.first(), Some(&Row::Title("Delete \"Bog\"?".to_owned())), "by name");
        assert!(
            rows.iter().any(|row| matches!(row, Row::Card(card) if card.title == "Bog")),
            "with its picture"
        );
        assert!(
            rows.contains(&Row::Button("Keep it".to_owned(), UiAction::Cancel)),
            "the buttons name what happens"
        );
        assert_eq!(shell.apply(UiAction::Cancel), [], "kept");
        assert_eq!(shell.screen, Screen::HabitatList, "back on the list");
        assert_eq!(shell.apply(UiAction::DeleteHabitat), [], "and no question is open any more");
    }

    #[test]
    fn a_deleted_habitat_is_removed_and_the_list_stays() {
        let mut shell = shell(vec![saved("Bog", 3)]);
        shell.apply(UiAction::AskDelete(0));
        let effects = shell.apply(UiAction::DeleteHabitat);
        assert_eq!(effects, [Effect::DeleteHabitat("Bog".to_owned())], "its file goes");
        assert_eq!(shell.screen, Screen::HabitatList, "the list stays open");
        shell.habitat_gone(Notice::HabitatDeleted("Bog".to_owned()));
        assert_eq!(shell.notice, Some(Notice::HabitatDeleted("Bog".to_owned())), "and it is said");
    }

    #[test]
    fn deleted_in_the_creator_the_canvas_is_a_new_empty_habitat() {
        let mut shell = shell(vec![saved("Bog", 3), saved("Cove", 20)]);
        shell.apply(UiAction::LoadHabitat(HabitatId::ALL.len()));
        assert_eq!(shell.creator.name.as_deref(), Some("Bog"), "Bog is on the canvas");
        let place = shell.open_habitat();
        assert_eq!(place, Some(0), "and is one of the player's own");
        shell.apply(UiAction::AskDelete(0));
        assert_eq!(shell.apply(UiAction::Cancel), [], "kept at first");
        assert_eq!(shell.screen, Screen::Creator, "the question came up in the creator");
        shell.apply(UiAction::AskDelete(0));
        shell.apply(UiAction::DeleteHabitat);
        assert_eq!(shell.screen, Screen::Creator, "and there the player stays");
        shell.habitat_gone(Notice::HabitatStillHere("Bog".to_owned(), None));
        assert_eq!(shell.creator.name.as_deref(), Some("Bog"), "not removed: it stays open");
        shell.habitat_gone(Notice::HabitatDeleted("Cove".to_owned()));
        assert_eq!(shell.creator.name.as_deref(), Some("Bog"), "another one gone: it stays too");
        shell.habitat_gone(Notice::HabitatDeleted("Bog".to_owned()));
        assert_eq!(shell.creator.name, None, "removed: a new habitat");
        assert_eq!(shell.creator.draft, HabitatDraft::default(), "and an empty one");
    }

    #[test]
    fn a_habitat_the_store_brings_is_given_up_there_first() {
        let mut theirs = saved("Reef", 3);
        (theirs.imported, theirs.item) = (true, Some(77));
        let mut shell = shell(vec![theirs]);
        shell.carrier = Carrier::Store;
        shell.subscribed = vec![77];
        let named = shell.habitat_list().into_iter().find_map(|row| match row {
            Row::Card(Card { remove: Some((_, named)), .. }) => Some(named),
            _ => None,
        });
        assert_eq!(named.as_deref(), Some("Delete & unsubscribe"), "the button says both");
        shell.apply(UiAction::AskDelete(0));
        let rows = shell.panel().rows;
        assert_eq!(
            rows.first(),
            Some(&Row::Title("Delete \"Reef\" and unsubscribe?".to_owned())),
            "and so does the question"
        );
        assert_eq!(
            shell.apply(UiAction::DeleteHabitat),
            [Effect::Unsubscribe { name: "Reef".to_owned(), item: 77 }],
            "the store is told first; the file stays until it answers"
        );
    }

    #[test]
    fn unsubscribed_on_steam_already_it_is_an_ordinary_delete() {
        let mut theirs = saved("Reef", 3);
        (theirs.imported, theirs.item) = (true, Some(77));
        let mut shell = shell(vec![theirs]);
        shell.carrier = Carrier::Store;
        shell.apply(UiAction::AskDelete(0));
        assert_eq!(
            shell.apply(UiAction::DeleteHabitat),
            [Effect::DeleteHabitat("Reef".to_owned())],
            "the store no longer brings it: nothing to end"
        );
    }

    #[test]
    fn started_without_the_store_a_habitat_from_there_still_asks_for_it() {
        let mut theirs = saved("Reef", 3);
        (theirs.imported, theirs.item) = (true, Some(77));
        let mut shell = shell(vec![theirs]);
        shell.apply(UiAction::AskDelete(0));
        assert_eq!(
            shell.apply(UiAction::DeleteHabitat),
            [Effect::Unsubscribe { name: "Reef".to_owned(), item: 77 }],
            "nobody knows whether it would come back: the store has to say"
        );
    }

    #[test]
    fn a_shared_habitat_stays_at_the_store_and_the_question_says_so() {
        let mut mine = saved("Bog", 3);
        mine.item = Some(5);
        let mut shell = shell(vec![mine]);
        shell.carrier = Carrier::Store;
        shell.apply(UiAction::AskDelete(0));
        let stays = Row::Text(
            "It stays in the Workshop, for everybody who has it. You can take it down on Steam."
                .to_owned(),
        );
        assert!(shell.panel().rows.contains(&stays), "what was given stays given");
        assert_eq!(
            shell.apply(UiAction::DeleteHabitat),
            [Effect::DeleteHabitat("Bog".to_owned())],
            "not subscribed to it: an ordinary delete"
        );
        shell.subscribed = vec![5];
        shell.apply(UiAction::AskDelete(0));
        assert!(shell.panel().rows.contains(&stays), "subscribed as well: the line is there too");
        assert_eq!(
            shell.apply(UiAction::DeleteHabitat),
            [Effect::Unsubscribe { name: "Bog".to_owned(), item: 5 }],
            "and it does not come back as somebody else's"
        );
    }

    #[test]
    fn a_question_about_deleting_needs_a_list_or_the_creator() {
        let mut shell = shell(vec![saved("Bog", 3)]);
        shell.screen = Screen::HabitatPicker;
        shell.apply(UiAction::AskDelete(0));
        assert_eq!(shell.screen, Screen::HabitatPicker, "nothing is removed from the picker");
        shell.screen = Screen::HabitatList;
        shell.apply(UiAction::AskDelete(9));
        assert_eq!(shell.screen, Screen::HabitatList, "nor a habitat that is not there");
    }
}
