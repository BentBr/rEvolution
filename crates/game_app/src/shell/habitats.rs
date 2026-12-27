//! The habitats an experiment can run in, as cards: the picker of the setup and the
//! list of the creator.

use domain_achievements::Trade;
use domain_experiment::HabitatChoice;
use domain_habitat::{Habitat, HabitatId, Level};
use domain_i18n::Msg;

use super::field::{level_name, preset_name};
use super::panel::{Access, Card, Picture, Row};
use super::shelf::Shelf;
use super::{Effect, Screen, Shell, UiAction};

/// What a built-in habitat asks of its Evolies, in one line.
const fn preset_take(id: HabitatId) -> Msg {
    match id {
        HabitatId::OpenPlain => Msg::HabitatOpenPlainTake,
        HabitatId::TheMire => Msg::HabitatTheMireTake,
        HabitatId::TheWall => Msg::HabitatTheWallTake,
        HabitatId::Chicane => Msg::HabitatChicaneTake,
        HabitatId::TheIsland => Msg::HabitatTheIslandTake,
        HabitatId::TheMaze => Msg::HabitatTheMazeTake,
        HabitatId::TarFields => Msg::HabitatTarFieldsTake,
        HabitatId::TheGauntlet => Msg::HabitatTheGauntletTake,
        HabitatId::TheLabyrinth => Msg::HabitatTheLabyrinthTake,
        HabitatId::TheWarren => Msg::HabitatTheWarrenTake,
        HabitatId::TheCatacombs => Msg::HabitatTheCatacombsTake,
        HabitatId::TheMinotaur => Msg::HabitatTheMinotaurTake,
    }
}

/// How habitats get from one player to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Carrier {
    /// As files the players hand each other: put out into a folder, dropped on the
    /// window.
    Files,
    /// Through the store the game was started from, by themselves.
    Store,
}

impl Shell {
    /// Every habitat an experiment can run in: the built-in ones, then the saved ones,
    /// each with its name, what it asks of the Evolies, and the habitat itself.
    pub(super) fn habitats(&self) -> Vec<(String, String, Habitat)> {
        let presets = HabitatId::ALL
            .into_iter()
            .map(|id| (self.label(preset_name(id)), self.label(preset_take(id)), id.build()));
        let customs = self.customs.iter().map(|saved| {
            // What its maker wrote about it, or that it is the player's own.
            let about = if saved.description.is_empty() {
                self.label(if saved.imported { Msg::HabitatForeign } else { Msg::HabitatOwn })
            } else {
                saved.description.clone()
            };
            (saved.name.clone(), about, saved.habitat.clone())
        });
        presets.chain(customs).collect()
    }

    /// Every habitat as a picture; `chosen` is marked, a click does `action(index)`.
    pub(super) fn habitat_cards(
        &self,
        chosen: Option<usize>,
        action: fn(usize) -> UiAction,
    ) -> Vec<Row> {
        self.habitats()
            .into_iter()
            .enumerate()
            .map(|(index, (name, take, habitat))| {
                // A habitat of the player's own has no level, but it can be mastered.
                let own = index.checked_sub(HabitatId::ALL.len());
                let mastered = own.and_then(|at| self.customs.get(at)).map(|saved| saved.mastered);
                let mut lines = vec![take];
                if mastered == Some(true) {
                    lines.insert(0, self.label(Msg::HabitatMastered));
                }
                let access = |done| if done { Access::Mastered } else { Access::Open };
                let dates = own
                    .and_then(|at| self.customs.get(at))
                    .map_or_else(Vec::new, |saved| self.dates(saved));
                Row::Card(Card {
                    picture: Picture::Habitat(Box::new(habitat)),
                    title: name,
                    lines,
                    action: Some(action(index)),
                    chosen: chosen == Some(index),
                    standing: mastered.map(|done| (None, access(done))),
                    remove: None,
                    fresh: false,
                    dates,
                })
            })
            .collect()
    }

    /// The cards of the built-in habitats with their level and how the player stands
    /// with each; the others as they are.
    fn with_standing(&self, cards: Vec<Row>) -> Vec<Row> {
        let standing = |(index, row)| match (row, HabitatId::ALL.get(index)) {
            (Row::Card(card), Some(habitat)) => Row::Card(self.standing_card(card, *habitat)),
            (other, _) => other,
        };
        cards.into_iter().enumerate().map(standing).collect()
    }

    /// Every habitat an experiment can run in. The one chosen in the form is marked.
    pub(super) fn habitat_picker(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::HabitatPickTitle))];
        let cards = self.habitat_cards(Some(self.form.habitat_index()), UiAction::PickHabitat);
        rows.extend(self.shelved(self.with_standing(cards), Shelf::Choice));
        rows.push(self.back());
        rows
    }

    /// The habitat at this place of the list, as an experiment takes it.
    fn habitat_at(&self, index: usize) -> Option<HabitatChoice> {
        if let Some(id) = HabitatId::ALL.get(index) {
            return Some(HabitatChoice::Preset(*id));
        }
        let saved = self.customs.get(index.checked_sub(HabitatId::ALL.len())?)?;
        Some(HabitatChoice::Custom { name: saved.name.clone(), habitat: saved.habitat.clone() })
    }

    /// Every habitat the running experiment can move to: the same list as for a new
    /// one, the one it lives in marked, the locked ones locked.
    pub(super) fn habitat_change(&self) -> Vec<Row> {
        let lives_in = self.running.as_ref().map(|config| &config.habitat);
        let here =
            (0..self.habitats().len()).find(|index| self.habitat_at(*index).as_ref() == lives_in);
        let mut rows = vec![
            Row::Title(self.label(Msg::ChangeHabitat)),
            Row::Text(self.label(Msg::NextGenerationHeading)),
        ];
        let cards = self.habitat_cards(here, UiAction::MoveTo);
        rows.extend(self.shelved(self.with_standing(cards), Shelf::Choice));
        rows.push(self.back());
        rows
    }

    /// Moves the running experiment to the habitat at `index`, if that one is open,
    /// and goes back to it.
    pub(super) fn move_to(&mut self, index: usize) -> Vec<Effect> {
        let Some(habitat) = self.habitat_at(index).filter(|_| self.habitat_open(index)) else {
            return Vec::new();
        };
        let Some(running) = &mut self.running else { return Vec::new() };
        running.habitat = habitat.clone();
        self.screen = Screen::Lab;
        vec![Effect::MoveTo(habitat)]
    }

    /// How the player stands with habitat number `index` of the list, once it is chosen
    /// for the setup: its level (a built-in one) and whether it is mastered.
    pub(super) fn stands_with(&self, index: usize) -> Option<(Option<Level>, Access)> {
        let access = |done| if done { Access::Mastered } else { Access::Open };
        if let Some(id) = HabitatId::ALL.get(index) {
            return Some((Some(id.level()), access(self.career.mastered.contains(id))));
        }
        let own = index.checked_sub(HabitatId::ALL.len())?;
        self.customs.get(own).map(|saved| (None, access(saved.mastered)))
    }

    /// The built-in habitat that follows the mastered one of the running experiment:
    /// the next in line that is open to this player and not mastered yet, around the
    /// end of the list and on from its start. None while the habitat on screen is not
    /// mastered, is the player's own, or nothing is left to master.
    pub(crate) fn next_habitat(&self) -> Option<HabitatId> {
        let HabitatChoice::Preset(here) = self.running.as_ref()?.habitat else { return None };
        let feats = self.feats();
        if !feats.mastered.contains(&here) {
            return None;
        }
        let at = HabitatId::ALL.iter().position(|id| *id == here)?;
        let (before, after) = HabitatId::ALL.split_at(at);
        after
            .iter()
            .chain(before)
            .copied()
            .find(|id| !feats.mastered.contains(id) && domain_opening::is_open(*id, &feats))
    }

    /// Leaves the running experiment for the setup of the next habitat to master.
    pub(super) fn move_on(&mut self) -> Vec<Effect> {
        if !matches!(self.screen, Screen::Lab | Screen::Pause) {
            return Vec::new();
        }
        let Some(next) = self.next_habitat() else { return Vec::new() };
        let index = HabitatId::ALL.iter().position(|id| *id == next).unwrap_or(0);
        self.form.pick_habitat(index, self.customs.len());
        self.running = None;
        self.notice = None;
        self.screen = Screen::Setup;
        let mut effects = vec![Effect::LeaveLab, Effect::RefreshLibrary];
        // A new experiment starts from a seed of its own.
        if !self.asked.seed {
            effects.push(Effect::NewSeed);
        }
        effects
    }

    /// Starts the paused experiment anew with the settings it has now, its seed
    /// included: the same history again, unless a setting was changed on the way. Who
    /// founds it is what the setup says, as at its first start.
    pub(super) fn restart(&mut self) -> Vec<Effect> {
        let (Screen::Pause, Some(config)) = (self.screen, self.running.clone()) else {
            return Vec::new();
        };
        self.screen = Screen::Lab;
        self.notice = None;
        self.begin();
        let from = self.founders_save().map(|(path, _)| path.clone());
        vec![from.map_or_else(
            || Effect::Start(config.clone()),
            |path| Effect::Found(config.clone(), path),
        )]
    }

    /// The card of a built-in habitat with its level, and how the player stands with
    /// it: mastered, open, or locked - then it says what opens it and cannot be chosen.
    fn standing_card(&self, card: Card, habitat: HabitatId) -> Card {
        let feats = self.feats();
        let level = habitat.level();
        let named = |which| self.label(level_name(which));
        let mut lines = vec![Msg::HabitatLevel.with(self.locale, &[&named(level)])];
        let access = if !domain_opening::is_open(habitat, &feats) {
            let below = level.below().map_or_default(named);
            lines.push(Msg::HabitatLocked.with(self.locale, &[&below]));
            Access::Locked
        } else if feats.mastered.contains(&habitat) {
            lines.push(self.label(Msg::HabitatMastered));
            lines.extend(card.lines);
            Access::Mastered
        } else {
            lines.extend(card.lines);
            Access::Open
        };
        let action = if access == Access::Locked { None } else { card.action };
        Card { lines, action, standing: Some((Some(level), access)), ..card }
    }

    /// Whether the store the game was started from carries the habitats.
    pub(crate) const fn at_a_store(&self) -> bool {
        matches!(self.carrier, Carrier::Store)
    }

    /// Whether a habitat file dropped on the window is taken in right now: where the
    /// player's habitats are at home, and nothing else is going on.
    /// With a store that carries habitats, no file is taken: they come by themselves.
    pub(crate) const fn takes_files(&self) -> bool {
        !self.at_a_store() && matches!(self.screen, Screen::Creator | Screen::HabitatList)
    }

    /// What the player has done with the habitats of the store, if there is one that
    /// carries them: shared one of their own, mastered one of somebody else.
    pub(crate) fn trade(&self) -> Option<Trade> {
        let own = |saved: &infra_persistence::SavedHabitat| !saved.imported;
        self.at_a_store().then(|| Trade {
            shared: self.customs.iter().any(|saved| own(saved) && saved.item.is_some()),
            foreign_mastered: self.customs.iter().any(|saved| !own(saved) && saved.mastered),
        })
    }

    /// How many habitats the player built: one taken in from somebody else's file is
    /// no habitat of one's own, and earns nothing.
    pub(crate) fn built(&self) -> usize {
        self.customs.iter().filter(|saved| !saved.imported).count()
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;

    fn paused(habitat: HabitatId) -> Shell {
        let config = ExperimentConfig { habitat: habitat.into(), ..ExperimentConfig::default() };
        let mut shell = Shell::unlocked(Locale::En, &config);
        shell.running = Some(config);
        shell.screen = Screen::Pause;
        shell
    }

    fn cards(shell: &Shell) -> Vec<Card> {
        shell
            .habitat_change()
            .into_iter()
            .filter_map(|row| if let Row::Card(card) = row { Some(card) } else { None })
            .collect()
    }

    /// What stands beside the title of the player's habitats: whether the store
    /// brings them, and the words.
    fn aside(shell: &Shell) -> Option<(bool, String)> {
        shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Section { aside: Some(aside), .. } => Some((aside.store, aside.text)),
            _ => None,
        })
    }

    #[test]
    fn the_pause_menu_leads_to_every_habitat_and_marks_where_the_evolies_live() {
        let mut shell = paused(HabitatId::Chicane);
        let leads = UiAction::Open(Screen::HabitatChange);
        let offered = shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Link { title, text, action, .. } if action == leads => Some((title, text)),
            _ => None,
        });
        let line = ("Change habitat".to_owned(), "Now: Chicane".to_owned());
        assert_eq!(offered, Some(line), "the pause menu offers it and says where they live");
        shell.apply(UiAction::Open(Screen::HabitatChange));
        assert_eq!(shell.screen, Screen::HabitatChange, "the list opens");
        let cards = cards(&shell);
        assert_eq!(cards.len(), HabitatId::ALL.len(), "every built-in habitat");
        let marked: Vec<&str> =
            cards.iter().filter(|card| card.chosen).map(|card| card.title.as_str()).collect();
        assert_eq!(marked, ["Chicane"], "where they live now");
        assert!(
            shell.habitat_change().contains(&Row::Text("From the next generation on".to_owned())),
            "and it says when the move happens"
        );
        shell.apply(UiAction::Cancel);
        assert_eq!(shell.screen, Screen::Pause, "back to the pause menu");
    }

    #[test]
    fn choosing_a_habitat_moves_the_experiment_and_goes_back_to_it() {
        let mut shell = paused(HabitatId::Chicane);
        shell.screen = Screen::HabitatChange;
        let maze = HabitatId::ALL.iter().position(|id| *id == HabitatId::TheMaze).unwrap();
        let effects = shell.apply(UiAction::MoveTo(maze));
        assert_eq!(effects, vec![Effect::MoveTo(HabitatId::TheMaze.into())], "the move");
        assert_eq!(shell.screen, Screen::Lab, "back in the experiment");
        let running = shell.running.as_ref().map(|config| config.habitat.clone());
        assert_eq!(running, Some(HabitatId::TheMaze.into()), "the settings say where it lives");
        assert!(shell.apply(UiAction::MoveTo(99)).is_empty(), "there is no such habitat");
    }

    #[test]
    fn a_locked_habitat_cannot_be_moved_to_and_a_new_player_has_no_such_button() {
        let config = ExperimentConfig::default();
        let mut shell = Shell::new(Locale::En, &config);
        shell.running = Some(config);
        shell.screen = Screen::Pause;
        let labels: Vec<String> = shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| if let Row::Button(label, _) = row { Some(label) } else { None })
            .collect();
        assert!(!labels.contains(&"Change habitat".to_owned()), "not open yet: {labels:?}");
        shell.apply(UiAction::Open(Screen::HabitatChange));
        assert_eq!(shell.screen, Screen::Pause, "and not reachable another way");
        shell.screen = Screen::HabitatChange;
        let maze = HabitatId::ALL.iter().position(|id| *id == HabitatId::TheMaze).unwrap();
        assert!(shell.apply(UiAction::MoveTo(maze)).is_empty(), "the maze is locked");
        assert!(cards(&shell).iter().all(|card| card.title != "The Maze" || card.action.is_none()));
    }

    #[test]
    fn every_saved_habitat_is_listed_and_can_be_chosen_however_many_there_are() {
        // Bug: the lists stopped at twelve saved habitats while the setup counted all of
        // them. Stepping to the thirteenth left a setup without a habitat to step back from.
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.customs = (1..=15)
            .map(|number| infra_persistence::SavedHabitat {
                format: 1,
                name: format!("Bog {number}"),
                description: String::new(),
                habitat: HabitatId::TheMire.build(),
                mastered: false,
                imported: false,
                item: None,
                created: None,
                updated: None,
            })
            .collect();
        let built_in = HabitatId::ALL.len();
        let listed = shell.habitats();
        assert_eq!(listed.len(), built_in + 15, "the built-in ones and all fifteen");
        assert_eq!(listed.last().map(|(name, ..)| name.as_str()), Some("Bog 15"), "to the last");
        shell.screen = Screen::HabitatPicker;
        let cards = shell.panel().rows.into_iter().filter(|row| matches!(row, Row::Card(_)));
        assert_eq!(cards.count(), built_in + 15, "each of them has its card in the picker");
        shell.form.pick_habitat(built_in + 12, 15);
        shell.screen = Screen::Setup;
        let shown = format!("{:?}", shell.panel().rows);
        assert!(shown.contains("Bog 13"), "the thirteenth is shown in the setup once chosen");
    }

    #[test]
    fn a_mastered_habitat_leads_on_to_the_next_one_that_is_not() {
        let next = |shell: &Shell| shell.next_habitat();
        let mut shell = paused(HabitatId::TheMire);
        assert_eq!(next(&shell), None, "not before the habitat on screen is mastered");
        let offered = |shown: &Shell| {
            shown.panel().rows.iter().any(|row| {
                matches!(row, Row::Link { title, action: UiAction::NextHabitat, .. }
                    if title == "Next habitat")
            })
        };
        assert!(!offered(&shell), "and the pause menu has no such line");
        assert!(shell.apply(UiAction::NextHabitat).is_empty(), "nor does the action do anything");
        shell.career.mastered.insert(HabitatId::TheMire);
        let after = HabitatId::ALL
            [HabitatId::ALL.iter().position(|id| *id == HabitatId::TheMire).unwrap() + 1];
        assert_eq!(next(&shell), Some(after), "the next in line");
        assert!(offered(&shell), "offered where the experiment is paused");
        shell.career.mastered.insert(after);
        assert_ne!(next(&shell), Some(after), "a mastered one is passed over");
        // From the last in line it goes on at the start; with all mastered nowhere.
        let last = *HabitatId::ALL.last().unwrap();
        let mut ended = paused(last);
        ended.career.mastered.insert(last);
        assert_eq!(next(&ended), Some(HabitatId::OpenPlain), "around the end of the list");
        ended.career.mastered.extend(HabitatId::ALL);
        assert_eq!(next(&ended), None, "everything is mastered: no way on");
        assert!(!offered(&ended), "and no button");
        // The button leaves the experiment for the setup of that habitat.
        let wanted = next(&shell).unwrap();
        let effects = shell.apply(UiAction::NextHabitat);
        assert_eq!(
            effects,
            vec![Effect::LeaveLab, Effect::RefreshLibrary, Effect::NewSeed],
            "the lab is dropped and a new experiment gets a seed of its own"
        );
        assert_eq!((shell.screen, shell.running.is_some()), (Screen::Setup, false), "the setup");
        assert_eq!(shell.form.config(&[]).habitat, wanted.into(), "of the habitat that is next");
    }

    #[test]
    fn a_locked_habitat_and_one_of_the_players_own_lead_nowhere() {
        // A new player who mastered the Open Plain: what comes next is still locked.
        let config =
            ExperimentConfig { habitat: HabitatId::OpenPlain.into(), ..Default::default() };
        let mut shell = Shell::new(Locale::En, &config);
        shell.running = Some(config);
        shell.screen = Screen::Lab;
        shell.career.mastered.insert(HabitatId::OpenPlain);
        let open = |id| domain_opening::is_open(id, &shell.feats());
        let expected =
            HabitatId::ALL.into_iter().find(|id| *id != HabitatId::OpenPlain && open(*id));
        assert_eq!(shell.next_habitat(), expected, "only what this player may enter");
        let mut own = paused(HabitatId::TheMire);
        own.career.mastered.extend(HabitatId::ALL);
        own.running = Some(ExperimentConfig {
            habitat: HabitatChoice::Custom {
                name: "Mine".to_owned(),
                habitat: HabitatId::TheMire.build(),
            },
            ..ExperimentConfig::default()
        });
        assert_eq!(own.next_habitat(), None, "a habitat of one's own stands in no line");
    }

    #[test]
    fn the_setup_shows_how_the_player_stands_with_the_chosen_habitat() {
        let standing = |shell: &Shell| {
            shell.panel().rows.into_iter().find_map(|row| match row {
                Row::Card(card) => card.standing,
                _ => None,
            })
        };
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Setup;
        let chosen = HabitatId::ALL[shell.form.habitat_index()];
        assert_eq!(
            standing(&shell),
            Some((Some(chosen.level()), Access::Open)),
            "not mastered yet"
        );
        shell.career.mastered.insert(chosen);
        assert_eq!(standing(&shell), Some((Some(chosen.level()), Access::Mastered)), "the medal");
        assert_eq!(shell.stands_with(999), None, "no habitat, no standing");
    }

    #[test]
    fn the_pause_menu_restarts_the_experiment_with_the_settings_it_has() {
        let mut shell = paused(HabitatId::TheMire);
        let running = shell.running.clone().unwrap();
        assert!(
            shell.panel().rows.contains(&Row::Button("Restart".to_owned(), UiAction::Restart)),
            "the pause menu offers it"
        );
        // A setting changed on the way stays changed: the experiment as it is, anew.
        shell.running = Some(ExperimentConfig { lifespan_seconds: 31, ..running.clone() });
        let effects = shell.apply(UiAction::Restart);
        let expected = ExperimentConfig { lifespan_seconds: 31, ..running };
        assert_eq!(effects, vec![Effect::Start(expected.clone())], "a new lab, the same seed");
        assert_eq!(shell.screen, Screen::Lab, "and it is on screen");
        assert_eq!(shell.running, Some(expected), "what runs is what ran");
        assert!(shell.apply(UiAction::Restart).is_empty(), "only from the pause menu");
        shell.screen = Screen::Pause;
        shell.running = None;
        assert!(shell.apply(UiAction::Restart).is_empty(), "and only an experiment restarts");
    }

    #[test]
    fn a_saved_habitat_can_go_out_and_a_file_can_come_in_where_habitats_are_at_home() {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Creator;
        let offered = |shown: &Shell| {
            shown
                .panel()
                .rows
                .contains(&Row::Button("Share habitat".to_owned(), UiAction::ShareHabitat))
        };
        assert!(!offered(&shell), "a habitat that was never saved cannot go out");
        assert!(shell.apply(UiAction::ShareHabitat).is_empty(), "and nothing happens");
        shell.creator.name = Some("My Bog".to_owned());
        assert!(offered(&shell), "a saved one can");
        let effects = shell.apply(UiAction::ShareHabitat);
        assert_eq!(effects, vec![Effect::ShareHabitat("My Bog".to_owned())], "as it was saved");

        assert!(shell.takes_files(), "the creator takes a dropped file");
        shell.screen = Screen::HabitatList;
        assert!(shell.takes_files(), "and so does the list of habitats");
        let hint = "Got a habitat from somebody else? Drop its file on this window.";
        assert_eq!(aside(&shell), Some((false, hint.to_owned())), "which says so");
        assert!(shell.apply(UiAction::ShareHabitat).is_empty(), "sharing is for the creator");
        for elsewhere in [Screen::MainMenu, Screen::Setup, Screen::Lab, Screen::Pause] {
            shell.screen = elsewhere;
            assert!(!shell.takes_files(), "{elsewhere:?} does not look at dropped files");
        }
    }

    #[test]
    fn at_a_store_habitats_travel_through_it_and_not_as_files() {
        let saved = |imported, mastered, item| infra_persistence::SavedHabitat {
            format: 1,
            name: "Bog".to_owned(),
            description: String::new(),
            habitat: HabitatId::TheMire.build(),
            mastered,
            imported,
            item,
            created: None,
            updated: None,
        };
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.creator.name = Some("My Bog".to_owned());
        shell.customs = vec![saved(false, true, Some(7)), saved(true, true, None)];
        assert_eq!(shell.trade(), None, "without a store nothing of this counts");

        shell.carrier = Carrier::Store;
        shell.screen = Screen::Creator;
        let rows = shell.panel().rows;
        let publish = Row::Button("Share in the Workshop".to_owned(), UiAction::ShareHabitat);
        assert!(rows.contains(&publish), "the creator shares through the store: {rows:?}");
        assert!(!shell.takes_files(), "and no dropped file is looked at");
        shell.screen = Screen::HabitatList;
        assert!(!shell.takes_files(), "in the list of habitats neither");
        let hint = "Habitats you subscribe to in the Steam Workshop appear here by themselves.";
        assert_eq!(aside(&shell), Some((true, hint.to_owned())), "which says how");

        let both = Trade { shared: true, foreign_mastered: true };
        assert_eq!(shell.trade(), Some(both), "one shared, one of somebody else mastered");
        // A habitat of somebody else is not shared by the player, whatever its file says;
        // one of the player's own is not foreign, however well it is mastered.
        shell.customs = vec![saved(true, false, Some(7)), saved(false, true, None)];
        assert_eq!(shell.trade(), Some(Trade::default()), "neither counts for the other");
    }

    #[test]
    fn a_habitat_from_somebody_else_says_so_unless_its_maker_wrote_something() {
        let saved = |name: &str, description: &str, imported| infra_persistence::SavedHabitat {
            format: 1,
            name: name.to_owned(),
            description: description.to_owned(),
            habitat: HabitatId::TheMire.build(),
            mastered: false,
            imported,
            item: None,
            created: None,
            updated: None,
        };
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.customs = vec![
            saved("Mine", "", false),
            saved("Theirs", "", true),
            saved("Told", "Go north", true),
        ];
        let about: Vec<String> = shell
            .habitats()
            .into_iter()
            .skip(HabitatId::ALL.len())
            .map(|(_, about, _)| about)
            .collect();
        assert_eq!(
            about,
            ["Your own habitat", "A habitat from somebody else", "Go north"],
            "where each one comes from"
        );
        // Bug: a habitat from a file counted as built by the player and unlocked the
        // achievement for building one.
        assert_eq!(shell.built(), 1, "only the player's own counts as built");
    }
}
