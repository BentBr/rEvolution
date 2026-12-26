//! The habitats an experiment can run in, as cards: the picker of the setup and the
//! list of the creator.

use domain_experiment::HabitatChoice;
use domain_habitat::{Habitat, HabitatId};
use domain_i18n::Msg;

use super::field::{level_name, preset_name};
use super::panel::{Access, Card, Picture, Row};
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
                self.label(Msg::HabitatOwn)
            } else {
                saved.description.clone()
            };
            (saved.name.clone(), about, saved.habitat.clone())
        });
        presets.chain(customs).collect()
    }

    /// Every habitat as a picture; `chosen` is marked, a click does `action(index)`.
    fn habitat_cards(&self, chosen: Option<usize>, action: fn(usize) -> UiAction) -> Vec<Row> {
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
                Row::Card(Card {
                    picture: Picture::Habitat(Box::new(habitat)),
                    title: name,
                    lines,
                    action: Some(action(index)),
                    chosen: chosen == Some(index),
                    standing: mastered.map(|done| (None, access(done))),
                })
            })
            .collect()
    }

    /// Every habitat an experiment can run in. The one chosen in the form is marked.
    pub(super) fn habitat_picker(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::HabitatPickTitle))];
        let cards = self.habitat_cards(Some(self.form.habitat_index()), UiAction::PickHabitat);
        rows.extend(cards.into_iter().enumerate().map(|(index, row)| {
            match (row, HabitatId::ALL.get(index)) {
                (Row::Card(card), Some(habitat)) => Row::Card(self.standing_card(card, *habitat)),
                (other, _) => other,
            }
        }));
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
        rows.extend(cards.into_iter().enumerate().map(|(index, row)| {
            match (row, HabitatId::ALL.get(index)) {
                (Row::Card(card), Some(habitat)) => Row::Card(self.standing_card(card, *habitat)),
                (other, _) => other,
            }
        }));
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

    /// Everything the creator can open: the built-in habitats, then the saved ones.
    pub(super) fn habitat_list(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::CreatorLoad))];
        let cards = self.habitat_cards(None, UiAction::LoadHabitat);
        rows.extend(cards.into_iter().enumerate().map(|(index, row)| match row {
            // Built-in habitats cannot be overwritten: the list says which they are.
            Row::Card(card) if index < HabitatId::ALL.len() => {
                Row::Card(Card { title: Msg::BuiltIn.with(self.locale, &[&card.title]), ..card })
            }
            other => other,
        }));
        rows.push(self.back());
        rows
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

    #[test]
    fn the_pause_menu_leads_to_every_habitat_and_marks_where_the_evolies_live() {
        let mut shell = paused(HabitatId::Chicane);
        let offered = shell.panel().rows.contains(&Row::Button(
            "Change habitat".to_owned(),
            UiAction::Open(Screen::HabitatChange),
        ));
        assert!(offered, "the pause menu offers it");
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
}
