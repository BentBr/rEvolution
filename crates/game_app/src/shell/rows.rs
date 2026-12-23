//! What each screen shows: a list of rows the UI draws without knowing what they mean.

use domain_habitat::{Habitat, HabitatId};
use domain_i18n::{Msg, size};
use infra_persistence::GAME_VERSION;

use super::form::preset_name;
use super::{Field, Screen, Shell, Step, Tool, UiAction, flaw_text};

/// How many saved experiments the load screen lists.
const MAX_LISTED_SAVES: usize = 12;

/// One line of a menu.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Row {
    Title(String),
    Text(String),
    Button(String, UiAction),
    /// A labelled value with a button to either side.
    Stepper {
        label: String,
        value: String,
        down: UiAction,
        up: UiAction,
        /// What the tooltip says about this line.
        hint: String,
        /// What a click on the value itself does, if anything.
        open: Option<UiAction>,
    },
    /// A small picture of a habitat with its name; a click chooses it. Pictures that
    /// follow each other are laid out side by side.
    Preview {
        caption: String,
        action: UiAction,
        habitat: Box<Habitat>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Layout {
    /// A column in the middle of the window.
    #[default]
    Center,
    /// Buttons side by side along the top edge, texts below them.
    TopBar,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Panel {
    pub(crate) layout: Layout,
    pub(crate) rows: Vec<Row>,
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
            self.button(Msg::Achievements, UiAction::Open(Screen::Achievements)),
            Row::Button(
                Msg::Language.with(self.locale, &[self.locale.name()]),
                UiAction::SwitchLocale,
            ),
            self.button(Msg::Quit, UiAction::Quit),
            Row::Text(Msg::Version.with(self.locale, &[GAME_VERSION])),
        ]
    }

    fn setup(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::SetupTitle))];
        rows.extend(Field::ALL.map(|field| Row::Stepper {
            label: self.label(field.label()),
            value: self.form.value(field, self.locale, &self.customs),
            down: UiAction::Adjust(field, Step::Down),
            up: UiAction::Adjust(field, Step::Up),
            hint: self.label(field.hint()),
            open: (field == Field::Habitat).then_some(UiAction::Open(Screen::HabitatPicker)),
        }));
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
                let entry = [
                    save.name.as_str(),
                    &save.generations.to_string(),
                    &save.game_version,
                    &size(save.bytes, self.locale),
                ];
                Row::Button(Msg::SaveEntry.with(self.locale, &entry), UiAction::Load(index))
            },
        ));
        rows.push(Row::Text(Msg::DataFolder.with(self.locale, &[&self.folder])));
        rows.push(self.back());
        rows
    }

    /// Every habitat an experiment can run in, as pictures: the built-in ones, then
    /// the saved ones. The one chosen in the form is marked.
    fn habitat_picker(&self) -> Vec<Row> {
        let chosen = self.form.habitat_index();
        let presets = HabitatId::ALL
            .into_iter()
            .map(|id| (preset_name(id).text(self.locale).to_owned(), id.build()));
        let customs = self
            .customs
            .iter()
            .take(MAX_LISTED_SAVES)
            .map(|saved| (saved.name.clone(), saved.habitat.clone()));
        let mut rows = vec![Row::Title(self.label(Msg::HabitatPickTitle))];
        rows.extend(presets.chain(customs).enumerate().map(|(index, (name, habitat))| {
            Row::Preview {
                caption: if index == chosen { format!("> {name} <") } else { name },
                action: UiAction::PickHabitat(index),
                habitat: Box::new(habitat),
            }
        }));
        rows.push(self.back());
        rows
    }

    /// Everything the creator can open: the built-in habitats, then the saved ones.
    fn habitat_list(&self) -> Vec<Row> {
        let mut rows = vec![Row::Title(self.label(Msg::CreatorLoad))];
        rows.extend(HabitatId::ALL.into_iter().enumerate().map(|(index, id)| {
            let name = preset_name(id).text(self.locale);
            Row::Button(Msg::BuiltIn.with(self.locale, &[name]), UiAction::LoadHabitat(index))
        }));
        rows.extend(self.customs.iter().take(MAX_LISTED_SAVES).enumerate().map(
            |(index, saved)| {
                let position = index.saturating_add(HabitatId::ALL.len());
                Row::Button(saved.name.clone(), UiAction::LoadHabitat(position))
            },
        ));
        rows.push(self.back());
        rows
    }

    fn pause(&self) -> Vec<Row> {
        vec![
            Row::Title(self.label(Msg::PausedTitle)),
            self.button(Msg::Resume, UiAction::Open(Screen::Lab)),
            self.button(Msg::SaveExperiment, UiAction::Open(Screen::SaveDialog)),
            self.button(Msg::MainMenu, UiAction::Open(Screen::MainMenu)),
        ]
    }

    fn name_dialog(&self, title: Msg) -> Vec<Row> {
        vec![
            Row::Title(self.label(title)),
            Row::Text(Msg::NameLabel.with(self.locale, &[&self.name])),
            Row::Text(self.label(Msg::NameHint)),
            self.button(Msg::Save, UiAction::Confirm),
            self.back(),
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
            Screen::MainMenu => (Layout::Center, self.main_menu()),
            Screen::Setup => (Layout::Center, self.setup()),
            Screen::Load => (Layout::Center, self.load()),
            Screen::Lab => return Panel::default(),
            Screen::Pause => (Layout::Center, self.pause()),
            Screen::SaveDialog => (Layout::Center, self.name_dialog(Msg::SaveExperiment)),
            Screen::Creator => (Layout::TopBar, self.creator()),
            Screen::HabitatNameDialog => (Layout::Center, self.name_dialog(Msg::CreatorSave)),
            Screen::HabitatList => (Layout::Center, self.habitat_list()),
            Screen::HabitatPicker => (Layout::Center, self.habitat_picker()),
            Screen::Achievements => (Layout::Center, self.achievement_rows()),
            Screen::AchievementsReset => (Layout::Center, self.achievement_reset_rows()),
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

    use super::super::Notice;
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
    fn the_main_menu_offers_everything_and_the_language_switch() {
        let panel = shell(Screen::MainMenu).panel();
        assert_eq!(
            buttons(&panel),
            [
                "New experiment",
                "Load experiment",
                "Habitat creator",
                "Achievements",
                "Language: English",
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
                "Erfolge",
                "Sprache: Deutsch",
                "Beenden"
            ],
            "the whole menu follows the language"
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
        assert_eq!(steppers.len(), Field::ALL.len(), "one line per field");
        assert_eq!(steppers[0], ("Habitat", "The Wall"), "the habitat comes first");
        assert!(steppers.contains(&("Founders", "100")), "founders: {steppers:?}");
        assert!(steppers.contains(&("Carrying capacity", "100")), "capacity: {steppers:?}");
        assert_eq!(buttons(&panel), ["Start experiment", "Back"], "start or go back");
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
        assert_eq!(
            buttons(&panel),
            ["Wall run - generation 42 (v0.1.0, 18.6 kB)", "Back"],
            "name, progress, version, size on disk"
        );
        assert!(
            panel.rows.contains(&Row::Button(
                "Wall run - generation 42 (v0.1.0, 18.6 kB)".to_owned(),
                UiAction::Load(0)
            )),
            "loads entry 0"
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
            habitat: HabitatId::TheMire.build(),
        }];
        let panel = shell.panel();
        assert_eq!(
            buttons(&panel),
            [
                "Open Plain (built-in)",
                "The Mire (built-in)",
                "The Wall (built-in)",
                "Chicane (built-in)",
                "Bog",
                "Back"
            ],
            "built-in habitats are marked, saved ones carry their name"
        );
        assert!(
            panel.rows.contains(&Row::Button("Bog".to_owned(), UiAction::LoadHabitat(4))),
            "the saved habitat follows the four built-in ones"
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
    fn every_setup_line_explains_itself_and_only_the_habitat_opens_a_list() {
        for locale in Locale::ALL {
            let mut shell = shell(Screen::Setup);
            shell.locale = locale;
            let lines: Vec<(String, String, Option<UiAction>)> = shell
                .panel()
                .rows
                .into_iter()
                .filter_map(|row| match row {
                    Row::Stepper { label, hint, open, .. } => Some((label, hint, open)),
                    _ => None,
                })
                .collect();
            assert_eq!(lines.len(), Field::ALL.len(), "one line per setting");
            for (label, hint, _) in &lines {
                assert!(hint.len() > 40, "{locale:?} {label}: a real explanation, got {hint:?}");
                assert!(hint != label, "{locale:?} {label}: more than the label again");
            }
            let mut hints: Vec<&String> = lines.iter().map(|(_, hint, _)| hint).collect();
            hints.sort();
            hints.dedup();
            assert_eq!(hints.len(), Field::ALL.len(), "{locale:?}: every line has its own text");
            let opening: Vec<UiAction> = lines.iter().filter_map(|(_, _, open)| *open).collect();
            assert_eq!(
                opening,
                [UiAction::Open(Screen::HabitatPicker)],
                "only the habitat's value is a button: it opens the pictures"
            );
        }
    }

    #[test]
    fn the_habitat_picker_shows_every_habitat_as_a_picture_and_marks_the_chosen_one() {
        let mut shell = shell(Screen::HabitatPicker);
        shell.customs = vec![infra_persistence::SavedHabitat {
            format: 1,
            name: "Bog".to_owned(),
            habitat: HabitatId::TheMire.build(),
        }];
        shell.form.pick_habitat(4, 1);
        let pictures: Vec<(String, UiAction, Habitat)> = shell
            .panel()
            .rows
            .into_iter()
            .filter_map(|row| match row {
                Row::Preview { caption, action, habitat } => Some((caption, action, *habitat)),
                _ => None,
            })
            .collect();
        let captions: Vec<&str> = pictures.iter().map(|(caption, ..)| caption.as_str()).collect();
        assert_eq!(
            captions,
            ["Open Plain", "The Mire", "The Wall", "Chicane", "> Bog <"],
            "the built-in habitats, then the saved ones; the chosen one is marked"
        );
        for (index, (caption, action, _)) in pictures.iter().enumerate() {
            assert_eq!(*action, UiAction::PickHabitat(index), "{caption} chooses itself");
        }
        assert_eq!(pictures[2].2, HabitatId::TheWall.build(), "the picture is of that habitat");
        assert_eq!(pictures[4].2, HabitatId::TheMire.build(), "also for a saved one");
        assert_eq!(buttons(&shell.panel()), ["Back"], "and a way back");
    }
}
