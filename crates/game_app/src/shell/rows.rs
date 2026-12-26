//! What each screen shows: a list of rows the UI draws without knowing what they mean.

use domain_achievements::AchievementId;
use domain_habitat::{Habitat, HabitatId};
use domain_i18n::{Msg, size};
use infra_persistence::GAME_VERSION;

use super::field::preset_name;
use super::panel::{Card, Layout, Panel, Picture, Row};
use super::{Field, Screen, Shell, Step, Tool, UiAction, flaw_text};

/// How many saved experiments the load screen lists.
const MAX_LISTED_SAVES: usize = 12;

/// The settings of an experiment under their headings, in the order the setup shows them.
pub(crate) const GROUPS: [(Msg, &[Field]); 6] = [
    (Msg::GroupPopulation, &[Field::Seed, Field::Founders, Field::Capacity, Field::Brood]),
    (Msg::GroupLife, &[Field::Lifespan, Field::Ancestry]),
    (Msg::GroupMutation, &[Field::MutationRate, Field::MutationStep]),
    (Msg::GroupMotion, &[Field::TopSpeed, Field::RefugeSlow]),
    (
        Msg::GroupGenome,
        &[
            Field::Loci,
            Field::LociLimit,
            Field::GrowthChance,
            Field::GrowthBurst,
            Field::DeletionChance,
        ],
    ),
    (Msg::GroupTraits, &Field::IMPACTS),
];

/// What a built-in habitat asks of its Evolies, in one line.
const fn preset_take(id: HabitatId) -> Msg {
    match id {
        HabitatId::OpenPlain => Msg::HabitatOpenPlainTake,
        HabitatId::TheMire => Msg::HabitatTheMireTake,
        HabitatId::TheWall => Msg::HabitatTheWallTake,
        HabitatId::Chicane => Msg::HabitatChicaneTake,
    }
}

impl Shell {
    pub(super) fn label(&self, msg: Msg) -> String {
        msg.text(self.locale).to_owned()
    }

    pub(super) fn button(&self, msg: Msg, action: UiAction) -> Row {
        Row::Button(self.label(msg), action)
    }

    pub(super) fn back(&self) -> Row {
        self.button(Msg::Back, UiAction::Cancel)
    }

    fn main_menu(&self) -> Vec<Row> {
        vec![
            Row::Title(self.label(Msg::Title)),
            Row::Text(self.label(Msg::Tagline)),
            self.button(Msg::NewExperiment, UiAction::Open(Screen::Setup)),
            self.button(Msg::LoadExperiment, UiAction::Open(Screen::Load)),
            self.button(Msg::HabitatCreator, UiAction::Open(Screen::Creator)),
            Row::Button(
                // How many are unlocked, of how many there are.
                format!(
                    "{}  {}/{}",
                    self.label(Msg::Achievements),
                    self.achievements.len(),
                    AchievementId::ALL.len()
                ),
                UiAction::Open(Screen::Achievements),
            ),
            self.button(Msg::Settings, UiAction::Open(Screen::Settings)),
            self.button(Msg::Quit, UiAction::Quit),
            Row::Text(Msg::Version.with(self.locale, &[GAME_VERSION])),
        ]
    }

    fn stepper(&self, field: Field) -> Row {
        let typed = self.editing.as_ref().filter(|editing| editing.field == Some(field));
        // A seed is typed or rolled; every other line is stepped.
        let (down, up) = if field == Field::Seed {
            (None, UiAction::Reseed)
        } else {
            (Some(UiAction::Adjust(field, Step::Down)), UiAction::Adjust(field, Step::Up))
        };
        Row::Stepper {
            label: self.label(field.label()),
            value: typed.map_or_else(
                || self.form.value(field, self.locale, &self.customs),
                |editing| editing.text.clone(),
            ),
            down,
            up,
            hint: self.label(field.hint()),
            edit: self.form.is_typed(field).then_some(UiAction::Edit(field)),
            typing: typed.is_some(),
        }
    }

    /// Every habitat an experiment can run in: the built-in ones, then the saved ones,
    /// each with its name, what it asks of the Evolies, and the habitat itself.
    fn habitats(&self) -> Vec<(String, String, Habitat)> {
        let presets = HabitatId::ALL
            .into_iter()
            .map(|id| (self.label(preset_name(id)), self.label(preset_take(id)), id.build()));
        let customs = self.customs.iter().take(MAX_LISTED_SAVES).map(|saved| {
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

    /// The chosen habitat as a picture (a click shows them all), then every setting
    /// under its heading.
    fn setup(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::SetupTitle))];
        if let Some((_, take, habitat)) = self.habitats().into_iter().nth(self.form.habitat_index())
        {
            rows.push(Row::Card(Card {
                picture: Picture::Habitat(Box::new(habitat)),
                title: self.label(Msg::SeeAllHabitats),
                lines: Vec::new(),
                action: Some(UiAction::Open(Screen::HabitatPicker)),
                chosen: false,
            }));
            // The habitat, its name, what it asks for - and only then how to set things.
            rows.push(self.stepper(Field::Habitat));
            rows.push(Row::Text(take));
        }
        // What the habitat is, how values are set, a code for all of them: three things.
        rows.push(Row::Rule);
        rows.push(Row::Text(self.label(Msg::SetupTypeHint)));
        rows.push(Row::Rule);
        rows.push(self.code_entry());
        for (heading, fields) in GROUPS {
            rows.push(Row::Group(self.label(heading)));
            for field in fields {
                // A line with a switch shows the switch, and itself while that is on.
                let on = field.switch().is_none_or(|switch| {
                    let on = self.form.is_on(switch);
                    rows.push(Row::Check {
                        label: self.label(switch.label()),
                        on,
                        action: UiAction::Toggle(switch),
                        hint: self.label(field.hint()),
                    });
                    on
                });
                if on {
                    rows.push(self.stepper(*field));
                }
            }
        }
        rows.push(self.button(Msg::StartExperiment, UiAction::Start));
        rows.push(self.back());
        rows
    }

    fn load(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::LoadExperiment))];
        if self.saves.is_empty() {
            rows.push(Row::Text(self.label(Msg::NoSaves)));
        }
        rows.extend(self.saves.iter().take(MAX_LISTED_SAVES).enumerate().map(
            |(index, (_, save))| {
                let file = [save.game_version.as_str(), &size(save.bytes, self.locale)];
                Row::Card(Card {
                    picture: Picture::None,
                    title: save.name.clone(),
                    lines: vec![
                        Msg::SaveGenerations.with(self.locale, &[&save.generations.to_string()]),
                        Msg::SaveFile.with(self.locale, &file),
                    ],
                    action: Some(UiAction::Load(index)),
                    chosen: false,
                })
            },
        ));
        rows.push(Row::Text(Msg::DataFolder.with(self.locale, &[&self.folder])));
        rows.push(self.back());
        rows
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
                })
            })
            .collect()
    }

    /// Every habitat an experiment can run in. The one chosen in the form is marked.
    fn habitat_picker(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::HabitatPickTitle))];
        rows.extend(self.habitat_cards(Some(self.form.habitat_index()), UiAction::PickHabitat));
        rows.push(self.back());
        rows
    }

    /// Everything the creator can open: the built-in habitats, then the saved ones.
    fn habitat_list(&self) -> Vec<Row> {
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

    fn pause(&self) -> Vec<Row> {
        vec![
            Row::Title(self.label(Msg::PausedTitle)),
            self.button(Msg::Resume, UiAction::Open(Screen::Lab)),
            self.button(Msg::SaveExperiment, UiAction::Open(Screen::SaveDialog)),
            self.button(Msg::ExperimentSettings, UiAction::Open(Screen::ExperimentSettings)),
            self.button(Msg::MainMenu, UiAction::Open(Screen::MainMenu)),
        ]
    }

    fn creator(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = Tool::ALL
            .into_iter()
            .map(|tool| {
                let name = self.label(tool.label());
                let shown = if tool == self.creator.tool {
                    Msg::Selected.with(self.locale, &[&name])
                } else {
                    name
                };
                Row::Button(shown, UiAction::Tool(tool))
            })
            .collect();
        rows.push(self.button(Msg::CreatorLoad, UiAction::Open(Screen::HabitatList)));
        rows.push(self.button(Msg::CreatorClear, UiAction::ClearDraft));
        rows.push(self.button(Msg::CreatorSave, UiAction::Open(Screen::HabitatNameDialog)));
        rows.push(self.back());
        let verdict = self.creator.draft.build().map_or_else(flaw_text, |_| Msg::CreatorValid);
        let verdict = self.label(verdict);
        rows.push(Row::Text(match &self.creator.name {
            Some(name) => format!("{} | {verdict}", Msg::CreatorEditing.with(self.locale, &[name])),
            None => verdict,
        }));
        rows.push(Row::Text(self.label(Msg::CreatorHint)));
        rows
    }

    /// What the current screen shows. The lab shows no menu: its HUD is drawn separately.
    pub(crate) fn panel(&self) -> Panel {
        let (layout, mut rows) = match self.screen {
            Screen::MainMenu => (Layout::Main, self.main_menu()),
            Screen::Setup => (Layout::Setup, self.setup()),
            Screen::Load => (Layout::Page, self.load()),
            Screen::Lab => return Panel::default(),
            Screen::Pause => (Layout::Dialog, self.pause()),
            Screen::SaveDialog => (Layout::Dialog, self.name_dialog(Msg::SaveExperiment)),
            Screen::Creator => (Layout::TopBar, self.creator()),
            Screen::HabitatNameDialog => (Layout::Dialog, self.name_dialog(Msg::CreatorSave)),
            Screen::HabitatList => (Layout::Page, self.habitat_list()),
            Screen::HabitatPicker => (Layout::Page, self.habitat_picker()),
            Screen::Achievements => (Layout::Page, self.achievement_rows()),
            Screen::AchievementsReset => (Layout::Dialog, self.achievement_reset_rows()),
            Screen::Settings => (Layout::Page, self.settings()),
            Screen::Credits => (Layout::Page, self.credit_rows()),
            Screen::ExperimentSettings => (Layout::Page, self.experiment_settings()),
        };
        if let Some(notice) = &self.notice {
            rows.push(Row::Text(notice.text(self.locale)));
        }
        Panel { layout, rows }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;
    use infra_persistence::SaveSummary;

    use super::super::{Notice, Switch};
    use super::*;

    fn shell(screen: Screen) -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = screen;
        shell
    }

    fn buttons(panel: &Panel) -> Vec<&str> {
        panel
            .rows
            .iter()
            .filter_map(
                |row| if let Row::Button(label, _) = row { Some(label.as_str()) } else { None },
            )
            .collect()
    }

    fn texts(panel: &Panel) -> Vec<&str> {
        panel
            .rows
            .iter()
            .filter_map(|row| if let Row::Text(text) = row { Some(text.as_str()) } else { None })
            .collect()
    }

    #[test]
    fn the_main_menu_offers_everything_and_the_settings_hold_the_language_switch() {
        let panel = shell(Screen::MainMenu).panel();
        assert_eq!(
            buttons(&panel),
            [
                "New experiment",
                "Load experiment",
                "Habitat creator",
                "Achievements  0/23",
                "Settings",
                "Quit"
            ],
            "main menu entries"
        );
        assert_eq!(
            texts(&panel),
            ["An evolution simulator", &format!("Version {GAME_VERSION}")],
            "the tagline and the version of the game"
        );
        let mut german = shell(Screen::MainMenu);
        german.locale = Locale::De;
        assert_eq!(
            buttons(&german.panel()),
            [
                "Neues Experiment",
                "Experiment laden",
                "Habitat-Editor",
                "Erfolge  0/23",
                "Einstellungen",
                "Beenden"
            ],
            "the whole menu follows the language"
        );
        assert_eq!(
            buttons(&shell(Screen::Settings).panel()),
            ["Credits and licence", "Back"],
            "the settings: credits, and the way back"
        );
        german.screen = Screen::Settings;
        assert_eq!(buttons(&german.panel()), ["Mitwirkende und Lizenz", "Zurück"], "in German");
        let language = |settings: &Panel| {
            settings.rows.iter().find_map(|row| match row {
                Row::Languages { label, chosen, open } => Some((label.clone(), *chosen, *open)),
                _ => None,
            })
        };
        assert_eq!(
            language(&german.panel()),
            Some(("Sprache".to_owned(), Locale::De, false)),
            "the language in use, its list closed"
        );
        assert_eq!(
            german.apply(UiAction::Languages),
            Vec::new(),
            "opening the list changes nothing yet"
        );
        assert_eq!(language(&german.panel()).map(|shown| shown.2), Some(true), "the list is open");
        let effects = german.apply(UiAction::Locale(Locale::En));
        assert_eq!(german.locale, Locale::En, "a language of the list is taken over");
        assert_eq!(effects, vec![super::super::Effect::SaveSettings], "and it is remembered");
        let _effects = german.apply(UiAction::Cancel);
        assert_eq!(german.screen, Screen::MainMenu, "Escape leads back to the main menu");
    }

    #[test]
    fn the_main_menu_counts_the_unlocked_achievements() {
        let mut shell = shell(Screen::MainMenu);
        for id in AchievementId::ALL.into_iter().take(2) {
            shell.achievements.insert(id, None);
        }
        let whole = AchievementId::ALL.len();
        assert!(
            buttons(&shell.panel()).contains(&format!("Achievements  2/{whole}").as_str()),
            "unlocked of all: {:?}",
            buttons(&shell.panel())
        );
    }

    #[test]
    fn the_lab_has_no_menu() {
        assert_eq!(shell(Screen::Lab).panel(), Panel::default(), "the HUD takes over");
    }

    #[test]
    fn the_setup_lists_every_field_with_its_value() {
        let panel = shell(Screen::Setup).panel();
        let steppers: Vec<(&str, &str)> = panel
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Stepper { label, value, .. } => Some((label.as_str(), value.as_str())),
                _ => None,
            })
            .collect();
        // Two lines belong to a switch that is off: they show their switch only.
        assert_eq!(steppers.len(), Field::ALL.len() - 2, "one line per field that counts");
        let checks = panel.rows.iter().filter(|row| matches!(row, Row::Check { on: false, .. }));
        assert_eq!(checks.count(), 2, "and the two switches, both off");
        assert_eq!(steppers[0], ("Habitat", "The Wall"), "the habitat comes first");
        assert!(steppers.contains(&("Founders", "100")), "founders: {steppers:?}");
        assert!(steppers.contains(&("Carrying capacity", "100")), "capacity: {steppers:?}");
        assert_eq!(buttons(&panel), ["Start experiment", "Back"], "start or go back");
        let headings: Vec<&str> = panel
            .rows
            .iter()
            .filter_map(
                |row| if let Row::Group(heading) = row { Some(heading.as_str()) } else { None },
            )
            .collect();
        assert_eq!(
            headings,
            ["Population", "Life and record", "Mutation", "Movement", "Genome", "Traits"],
            "the settings stand under their headings"
        );
        let grouped: usize = GROUPS.iter().map(|(_, fields)| fields.len()).sum();
        assert_eq!(grouped + 1, Field::ALL.len(), "every field but the habitat is in a group");
        for field in Field::ALL {
            let times =
                GROUPS.iter().flat_map(|(_, fields)| fields.iter()).filter(|f| **f == field);
            assert_eq!(times.count(), usize::from(field != Field::Habitat), "{field:?} once");
        }
    }

    #[test]
    fn the_load_screen_lists_saves_or_says_there_are_none() {
        let mut shell = shell(Screen::Load);
        shell.folder = "/home/ada/.rEvolution".to_owned();
        assert_eq!(
            texts(&shell.panel()),
            ["No saved experiments yet", "Files are stored in /home/ada/.rEvolution"],
            "empty library, and where it is on disk"
        );
        let summary = SaveSummary {
            format: 1,
            game_version: "0.1.0".to_owned(),
            name: "Wall run".to_owned(),
            generations: 42,
            bytes: 18_649,
        };
        shell.saves = vec![(PathBuf::from("a.json"), summary)];
        let panel = shell.panel();
        assert_eq!(buttons(&panel), ["Back"], "the saves are cards, not buttons");
        assert!(
            panel.rows.contains(&Row::Card(Card {
                picture: Picture::None,
                title: "Wall run".to_owned(),
                lines: vec!["42 generations".to_owned(), "v0.1.0, 18.6 kB".to_owned()],
                action: Some(UiAction::Load(0)),
                chosen: false,
            })),
            "name, progress, version, size on disk; a click loads entry 0: {:?}",
            panel.rows
        );
    }

    #[test]
    fn the_name_dialog_shows_what_was_typed() {
        let mut shell = shell(Screen::SaveDialog);
        shell.name = "Wall".to_owned();
        let panel = shell.panel();
        assert!(
            texts(&panel).contains(&"Name: Wall_"),
            "typed name with a cursor: {:?}",
            texts(&panel)
        );
        assert_eq!(buttons(&panel), ["Save", "Back"], "confirm or cancel");
    }

    #[test]
    fn the_creator_is_a_top_bar_that_marks_the_tool_and_judges_the_draft() {
        let mut shell = shell(Screen::Creator);
        let panel = shell.panel();
        assert_eq!(panel.layout, Layout::TopBar, "the canvas stays free");
        assert!(
            buttons(&panel).contains(&"[Barrier]"),
            "selected tool is marked: {:?}",
            buttons(&panel)
        );
        assert!(buttons(&panel).contains(&"Impediment"), "the others are not");
        assert!(texts(&panel).contains(&"This habitat can be used"), "valid draft");
        shell.creator.draft.place(
            domain_habitat::PieceKind::Refuge,
            domain_math::Vec2::new(100.0, 200.0),
            domain_math::Vec2::new(300.0, 700.0),
        );
        assert!(
            texts(&shell.panel()).contains(&"Nursery and refuge must not overlap"),
            "the flaw is named"
        );
    }

    #[test]
    fn a_notice_is_shown_at_the_end_of_the_panel() {
        let mut shell = shell(Screen::Pause);
        shell.notice = Some(Notice::Saved("Wall run".to_owned(), 2_500_000));
        assert_eq!(
            shell.panel().rows.last(),
            Some(&Row::Text("Saved as \"Wall run\" (2.5 MB)".to_owned())),
            "notice last"
        );
    }

    #[test]
    fn the_habitat_list_offers_built_in_habitats_first_then_saved_ones() {
        let mut shell = shell(Screen::HabitatList);
        shell.customs = vec![infra_persistence::SavedHabitat {
            format: 1,
            name: "Bog".to_owned(),
            description: String::new(),
            habitat: HabitatId::TheMire.build(),
        }];
        let panel = shell.panel();
        let cards: Vec<&Card> = panel
            .rows
            .iter()
            .filter_map(|row| if let Row::Card(card) = row { Some(card) } else { None })
            .collect();
        let titles: Vec<&str> = cards.iter().map(|card| card.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Open Plain (built-in)",
                "The Mire (built-in)",
                "The Wall (built-in)",
                "Chicane (built-in)",
                "Bog",
            ],
            "built-in habitats are marked, saved ones carry their name"
        );
        assert_eq!(buttons(&panel), ["Back"], "and a way back");
        assert_eq!(
            cards[4].action,
            Some(UiAction::LoadHabitat(4)),
            "the saved habitat follows the four built-in ones"
        );
        assert_eq!(
            cards[4].picture,
            Picture::Habitat(Box::new(HabitatId::TheMire.build())),
            "each is shown as a picture of itself"
        );
    }

    #[test]
    fn the_creator_offers_load_and_reset_and_names_the_habitat_being_edited() {
        let mut shell = shell(Screen::Creator);
        let panel = shell.panel();
        assert!(
            buttons(&panel).contains(&"Load habitat") && buttons(&panel).contains(&"Reset"),
            "load and reset: {:?}",
            buttons(&panel)
        );
        assert!(!buttons(&panel).contains(&"Clear"), "the old wording is gone");
        shell.locale = Locale::De;
        assert!(buttons(&shell.panel()).contains(&"Zurücksetzen"), "German wording");
        shell.locale = Locale::En;
        shell.creator.name = Some("Bog".to_owned());
        assert!(
            texts(&shell.panel()).contains(&"Editing \"Bog\" | This habitat can be used"),
            "the name of the loaded habitat: {:?}",
            texts(&shell.panel())
        );
    }

    #[test]
    fn every_setup_line_explains_itself_and_the_habitat_picture_opens_the_list() {
        for locale in Locale::ALL {
            let mut shell = shell(Screen::Setup);
            shell.locale = locale;
            // With both switches on, every line is there.
            shell.apply(UiAction::Toggle(Switch::Deletion));
            shell.apply(UiAction::Toggle(Switch::RefugeSlow));
            let rows = shell.panel().rows;
            let lines: Vec<(String, String)> = rows
                .iter()
                .filter_map(|row| match row {
                    Row::Stepper { label, hint, .. } => Some((label.clone(), hint.clone())),
                    _ => None,
                })
                .collect();
            assert_eq!(lines.len(), Field::ALL.len(), "one line per setting");
            for (label, hint) in &lines {
                assert!(hint.len() > 40, "{locale:?} {label}: a real explanation, got {hint:?}");
                assert!(hint != label, "{locale:?} {label}: more than the label again");
            }
            let mut hints: Vec<&String> = lines.iter().map(|(_, hint)| hint).collect();
            hints.sort();
            hints.dedup();
            assert_eq!(hints.len(), Field::ALL.len(), "{locale:?}: every line has its own text");
            let pictures: Vec<&Card> = rows
                .iter()
                .filter_map(|row| if let Row::Card(card) = row { Some(card) } else { None })
                .collect();
            assert_eq!(pictures.len(), 1, "{locale:?}: one picture, of the chosen habitat");
            assert_eq!(
                pictures[0].action,
                Some(UiAction::Open(Screen::HabitatPicker)),
                "a click on it opens all habitats"
            );
            assert_eq!(
                pictures[0].picture,
                Picture::Habitat(Box::new(HabitatId::TheWall.build())),
                "it shows the habitat the form holds"
            );
            // Under the picture: the name, what the habitat asks for, then how to type.
            let rules: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter_map(|(index, row)| matches!(row, Row::Rule).then_some(index))
                .collect();
            let hint = rows
                .iter()
                .position(|row| row == &Row::Text(Msg::SetupTypeHint.text(locale).to_owned()))
                .unwrap();
            assert_eq!(
                rules,
                [hint - 1, hint + 1],
                "{locale:?}: a line above and a line below the typing hint, and no other"
            );
            let under: Vec<&Row> = rows
                .iter()
                .skip_while(|row| !matches!(row, Row::Card(_)))
                .skip(1)
                .filter(|row| !matches!(row, Row::Rule))
                .take(4)
                .collect();
            assert!(
                matches!(under[0], Row::Stepper { edit: None, .. }),
                "{locale:?}: the name of the habitat comes first"
            );
            assert_eq!(
                under[1],
                &Row::Text(Msg::HabitatTheWallTake.text(locale).to_owned()),
                "{locale:?}: then what it asks for"
            );
            assert_eq!(
                under[2],
                &Row::Text(Msg::SetupTypeHint.text(locale).to_owned()),
                "{locale:?}: then how values are typed"
            );
            assert!(
                matches!(under[3], Row::Entry { edit: UiAction::EditCode, .. }),
                "{locale:?}: and the box for a settings code"
            );
        }
    }

    #[test]
    fn the_habitat_picker_shows_every_habitat_as_a_picture_and_marks_the_chosen_one() {
        let mut shell = shell(Screen::HabitatPicker);
        shell.customs = vec![infra_persistence::SavedHabitat {
            format: 1,
            name: "Bog".to_owned(),
            description: String::new(),
            habitat: HabitatId::TheMire.build(),
        }];
        shell.form.pick_habitat(4, 1);
        let pictures: Vec<Card> = shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| if let Row::Card(card) = row { Some(card) } else { None })
            .collect();
        let captions: Vec<&str> = pictures.iter().map(|card| card.title.as_str()).collect();
        assert_eq!(
            captions,
            ["Open Plain", "The Mire", "The Wall", "Chicane", "Bog"],
            "the built-in habitats, then the saved ones"
        );
        let chosen: Vec<bool> = pictures.iter().map(|card| card.chosen).collect();
        assert_eq!(chosen, [false, false, false, false, true], "the chosen one is marked");
        for (index, card) in pictures.iter().enumerate() {
            assert_eq!(
                card.action,
                Some(UiAction::PickHabitat(index)),
                "{} chooses itself",
                card.title
            );
        }
        let wall = Picture::Habitat(Box::new(HabitatId::TheWall.build()));
        assert_eq!(pictures[2].picture, wall, "the picture is of that habitat");
        let bog = Picture::Habitat(Box::new(HabitatId::TheMire.build()));
        assert_eq!(pictures[4].picture, bog, "also for a saved one");
        assert_eq!(pictures[4].lines, ["Your own habitat"], "a saved one is marked as yours");
        assert!(pictures[2].lines[0].contains("two motor genes"), "what the Wall asks for");
        assert_eq!(buttons(&shell.panel()), ["Back"], "and a way back");
    }

    #[test]
    fn a_habitat_of_the_player_shows_its_description_where_it_is_chosen() {
        let saved = |name: &str, description: &str| infra_persistence::SavedHabitat {
            format: 1,
            name: name.to_owned(),
            description: description.to_owned(),
            habitat: HabitatId::TheMire.build(),
        };
        let mut shell = shell(Screen::HabitatPicker);
        shell.customs = vec![saved("Bog", "Wade or walk around."), saved("Fen", "")];
        let lines: Vec<Vec<String>> = shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| if let Row::Card(card) = row { Some(card.lines) } else { None })
            .collect();
        assert_eq!(lines[4], ["Wade or walk around."], "what its maker wrote");
        assert_eq!(lines[5], ["Your own habitat"], "or, without a text, that it is the player's");
        shell.form.pick_habitat(4, 2);
        shell.screen = Screen::Setup;
        assert!(
            shell.panel().rows.contains(&Row::Text("Wade or walk around.".to_owned())),
            "the setup shows it under the name of the habitat"
        );
    }
}
