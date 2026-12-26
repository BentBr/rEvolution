//! The habitats an experiment can run in, as cards: the picker of the setup and the
//! list of the creator.

use domain_habitat::{Habitat, HabitatId};
use domain_i18n::Msg;

use super::field::{level_name, preset_name};
use super::panel::{Access, Card, Picture, Row};
use super::{Shell, UiAction};

/// How many saved habitats a list shows.
const MAX_LISTED_HABITATS: usize = 12;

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
    }
}

impl Shell {
    /// Every habitat an experiment can run in: the built-in ones, then the saved ones,
    /// each with its name, what it asks of the Evolies, and the habitat itself.
    pub(super) fn habitats(&self) -> Vec<(String, String, Habitat)> {
        let presets = HabitatId::ALL
            .into_iter()
            .map(|id| (self.label(preset_name(id)), self.label(preset_take(id)), id.build()));
        let customs = self.customs.iter().take(MAX_LISTED_HABITATS).map(|saved| {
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
                Row::Card(Card {
                    picture: Picture::Habitat(Box::new(habitat)),
                    title: name,
                    lines: vec![take],
                    action: Some(action(index)),
                    chosen: chosen == Some(index),
                    standing: None,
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
        Card { lines, action, standing: Some((level, access)), ..card }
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
