//! The settings screen: window, interface scale and sound levels as rows, and what
//! their controls change.

use domain_i18n::Msg;
use infra_persistence::{DisplayMode, RESOLUTIONS, Settings, UI_SCALE_MAX, UI_SCALE_MIN, Volume};

use super::panel::Row;
use super::{Effect, Screen, Shell, UiAction};

/// A slider snaps to steps of this many percent.
const SNAP: u8 = 5;
const MODES: [(DisplayMode, Msg); 3] = [
    (DisplayMode::Window, Msg::DisplayWindow),
    (DisplayMode::Borderless, Msg::DisplayBorderless),
    (DisplayMode::FullScreen, Msg::DisplayFullScreen),
];

/// A setting with a slider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dial {
    Scale,
    Overall,
    Music,
    Effects,
}

impl Dial {
    /// The smallest and the largest value, in percent.
    const fn range(self) -> (u8, u8) {
        match self {
            Self::Scale => (UI_SCALE_MIN, UI_SCALE_MAX),
            Self::Overall | Self::Music | Self::Effects => (0, 100),
        }
    }

    const fn label(self) -> Msg {
        match self {
            Self::Scale => Msg::SettingsScale,
            Self::Overall => Msg::SoundOverall,
            Self::Music => Msg::SoundMusic,
            Self::Effects => Msg::SoundEffects,
        }
    }

    /// Where the knob stands for `percent`, from 0 (west end) to 1 (east end).
    pub(crate) fn share(self, percent: u8) -> f32 {
        let (low, high) = self.range();
        let span = f32::from(high.saturating_sub(low)).max(1.0);
        (f32::from(percent.clamp(low, high).saturating_sub(low)) / span).clamp(0.0, 1.0)
    }

    /// The value a knob at `share` of the track means: the nearest step.
    pub(crate) fn at(self, share: f32) -> u8 {
        let (low, high) = self.range();
        let steps = (low..=high).step_by(usize::from(SNAP));
        steps
            .min_by(|a, b| {
                (self.share(*a) - share).abs().total_cmp(&(self.share(*b) - share).abs())
            })
            .unwrap_or(low)
    }
}

/// The sound level behind a dial; the interface scale has none.
const fn level(settings: &Settings, dial: Dial) -> Option<Volume> {
    match dial {
        Dial::Scale => None,
        Dial::Overall => Some(settings.overall),
        Dial::Music => Some(settings.music),
        Dial::Effects => Some(settings.effects),
    }
}

/// What `dial` stands at, in percent.
pub(crate) fn value(settings: &Settings, dial: Dial) -> u8 {
    level(settings, dial).map_or(settings.ui_scale, |level| level.percent)
}

fn with_level(settings: Settings, dial: Dial, change: impl Fn(Volume) -> Volume) -> Settings {
    match dial {
        Dial::Scale => settings,
        Dial::Overall => Settings { overall: change(settings.overall), ..settings },
        Dial::Music => Settings { music: change(settings.music), ..settings },
        Dial::Effects => Settings { effects: change(settings.effects), ..settings },
    }
}

/// The settings after a control was used; `None` for an action that is not one of theirs.
pub(crate) fn changed(settings: Settings, action: UiAction) -> Option<Settings> {
    Some(
        match action {
            UiAction::Display(display) => Settings { display, ..settings },
            UiAction::Resolution(index) => Settings {
                resolution: RESOLUTIONS.get(index).copied().unwrap_or(settings.resolution),
                ..settings
            },
            UiAction::Sized(width, height) => Settings { resolution: (width, height), ..settings },
            UiAction::Dial(Dial::Scale, percent) => Settings { ui_scale: percent, ..settings },
            // Moving a level makes it heard again.
            UiAction::Dial(dial, percent) => {
                with_level(settings, dial, |_| Volume { percent, muted: false })
            }
            UiAction::Mute(dial) => {
                with_level(settings, dial, |level| Volume { muted: !level.muted, ..level })
            }
            UiAction::OpenEverything => {
                Settings { everything_open: !settings.everything_open, ..settings }
            }
            UiAction::AskUnsaved => Settings { ask_unsaved: !settings.ask_unsaved, ..settings },
            _ => return None,
        }
        .checked(),
    )
}

impl Shell {
    /// The list of languages opened or closed, or a language chosen from it.
    pub(super) fn speak(&mut self, action: UiAction) -> Vec<Effect> {
        match action {
            UiAction::Locale(locale) => {
                self.languages_open = false;
                // A language picked is a language chosen, also the one the system set.
                let chosen = std::mem::take(&mut self.settings.language_from_system);
                if self.locale == locale && !chosen {
                    return Vec::new();
                }
                self.locale = locale;
                vec![Effect::SaveSettings]
            }
            UiAction::LocaleOfSystem => {
                self.languages_open = false;
                if self.settings.language_from_system {
                    return Vec::new();
                }
                // Back to what the operating system speaks: English where the game lacks it.
                self.settings.language_from_system = true;
                self.locale = self.system.unwrap_or_default();
                vec![Effect::SaveSettings]
            }
            _ => {
                self.languages_open = !self.languages_open;
                Vec::new()
            }
        }
    }

    /// Uses a control of the settings screen; what changed is stored right away.
    pub(super) fn adjust_settings(&mut self, action: UiAction) -> Vec<Effect> {
        match changed(self.settings, action) {
            Some(wanted) if wanted != self.settings => {
                self.settings = wanted;
                vec![Effect::SaveSettings]
            }
            _ => Vec::new(),
        }
    }

    fn slider(&self, dial: Dial) -> Row {
        let percent = value(&self.settings, dial);
        let muted = level(&self.settings, dial).map(|level| level.muted);
        Row::Slider {
            label: self.label(dial.label()),
            dial,
            share: dial.share(percent),
            value: Msg::PercentValue.with(self.locale, &[&percent.to_string()]),
            muted,
        }
    }

    /// The sizes on offer and the one that applies. As a window: the offered sizes, and
    /// the window's own when it was dragged to another. On the whole screen: what the
    /// screen is set to, and nothing to choose.
    fn sizes(&self) -> (Vec<(String, UiAction)>, Option<usize>) {
        let named = |(width, height): (u32, u32)| {
            Msg::ResolutionValue.with(self.locale, &[&width.to_string(), &height.to_string()])
        };
        let offered = RESOLUTIONS.iter().enumerate();
        let mut sizes: Vec<(String, UiAction)> =
            offered.map(|(index, size)| (named(*size), UiAction::Resolution(index))).collect();
        let whole_screen = self.settings.display != DisplayMode::Window;
        if let Some(screen) = self.screen_size.filter(|_| whole_screen) {
            // Index 0 is not offered here: choosing it changes nothing.
            return (vec![(named(screen), UiAction::Resolution(usize::MAX))], Some(0));
        }
        let chosen = RESOLUTIONS.iter().position(|size| *size == self.settings.resolution);
        if whole_screen {
            return (sizes, None);
        }
        if chosen.is_none() {
            sizes.push((named(self.settings.resolution), UiAction::Resolution(usize::MAX)));
        }
        (sizes, Some(chosen.unwrap_or(RESOLUTIONS.len())))
    }

    pub(super) fn settings(&self) -> Vec<Row> {
        let settings = self.settings;
        let modes = MODES.map(|(mode, name)| (self.label(name), UiAction::Display(mode)));
        let (sizes, size) = self.sizes();
        let mut rows = vec![
            Row::Title(self.label(Msg::Settings)),
            Row::Languages {
                label: self.label(Msg::SettingsLanguage),
                chosen: self.locale,
                open: self.languages_open,
                system: (
                    self.label(Msg::SettingsLanguageFollow),
                    settings.language_from_system.then(|| self.label(Msg::SettingsLanguageSystem)),
                ),
            },
            Row::Group(self.label(Msg::SettingsGraphics)),
            Row::Choice {
                label: self.label(Msg::SettingsDisplay),
                options: modes.into(),
                chosen: MODES.iter().position(|(mode, _)| *mode == settings.display),
            },
            Row::Choice {
                label: self.label(Msg::SettingsResolution),
                options: sizes,
                chosen: size,
            },
            self.slider(Dial::Scale),
            Row::Text(self.label(Msg::SettingsScaleHint)),
            Row::Group(self.label(Msg::SettingsSound)),
            self.slider(Dial::Overall),
            self.slider(Dial::Music),
            self.slider(Dial::Effects),
            Row::Text(self.label(Msg::SoundSilent)),
            Row::Group(self.label(Msg::SettingsGame)),
            Row::Check {
                label: self.label(Msg::OpenEverything),
                on: settings.everything_open,
                action: UiAction::OpenEverything,
                hint: self.label(Msg::OpenEverythingHint),
                was: None,
            },
        ];
        // Only where there is something to save: the question is about saving.
        if self.reaches(Screen::SaveDialog) {
            rows.push(Row::Check {
                label: self.label(Msg::SettingsAskUnsaved),
                on: settings.ask_unsaved,
                action: UiAction::AskUnsaved,
                hint: self.label(Msg::SettingsAskUnsavedHint),
                was: None,
            });
        }
        rows.push(self.button(Msg::Credits, UiAction::Open(Screen::Credits)));
        rows.push(self.back());
        rows
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;

    fn shell() -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = Screen::Settings;
        shell
    }

    #[test]
    fn a_knob_stands_where_its_value_is_and_snaps_to_steps() {
        assert!(Dial::Overall.share(0).abs() < 1e-6, "silent: the west end");
        assert!((Dial::Overall.share(80) - 0.8).abs() < 1e-6, "80% of the track");
        assert!(Dial::Scale.share(UI_SCALE_MIN).abs() < 1e-6, "the smallest scale: the west end");
        assert!((Dial::Scale.share(100) - 0.6).abs() < 1e-6, "100% of 70 to 120");
        assert_eq!(Dial::Overall.at(0.62), 60, "the nearest step of five");
        assert_eq!(Dial::Overall.at(0.63), 65, "from the middle on, the next one");
        assert_eq!(Dial::Scale.at(0.6), 100, "and back from the place to the value");
        assert_eq!(Dial::Scale.at(-3.0), UI_SCALE_MIN, "left of the track: the smallest");
        assert_eq!(Dial::Scale.at(7.0), UI_SCALE_MAX, "right of it: the largest");
    }

    #[test]
    fn a_changed_setting_is_stored_and_an_unchanged_one_is_not() {
        let mut shell = shell();
        let save = vec![Effect::SaveSettings];
        assert_eq!(shell.apply(UiAction::Display(DisplayMode::Borderless)), save, "the mode");
        assert_eq!(shell.settings.display, DisplayMode::Borderless, "is taken over");
        assert_eq!(
            shell.apply(UiAction::Display(DisplayMode::Borderless)),
            Vec::new(),
            "the same again: nothing to store"
        );
        assert_eq!(shell.apply(UiAction::Resolution(2)), save, "the window size");
        assert_eq!(shell.settings.resolution, (1920, 1080), "the third one offered");
        assert_eq!(shell.apply(UiAction::Resolution(99)), Vec::new(), "there is no such size");
        assert_eq!(shell.apply(UiAction::Sized(1437, 803)), save, "a window dragged by hand");
        assert_eq!(shell.settings.resolution, (1437, 803), "keeps the size it was given");
        assert_eq!(shell.apply(UiAction::Sized(1437, 803)), Vec::new(), "once");
        shell.apply(UiAction::Sized(12, 5));
        assert_eq!(shell.settings.resolution, (1600, 900), "what is no window is not kept");
        assert_eq!(shell.apply(UiAction::Dial(Dial::Scale, 110)), save, "the scale");
        assert_eq!(shell.settings.ui_scale, 110, "is taken over");
        shell.apply(UiAction::Dial(Dial::Scale, 250));
        assert_eq!(shell.settings.ui_scale, UI_SCALE_MAX, "and never leaves its range");
    }

    #[test]
    fn a_level_can_be_silenced_and_moving_it_makes_it_heard_again() {
        let mut shell = shell();
        shell.apply(UiAction::Mute(Dial::Music));
        assert_eq!(shell.settings.music, Volume { percent: 60, muted: true }, "the level is kept");
        assert!(!shell.settings.overall.muted, "the others are untouched");
        shell.apply(UiAction::Mute(Dial::Music));
        assert!(!shell.settings.music.muted, "pressed again: heard again");
        shell.apply(UiAction::Mute(Dial::Effects));
        shell.apply(UiAction::Dial(Dial::Effects, 35));
        assert_eq!(shell.settings.effects, Volume { percent: 35, muted: false }, "moved: heard");
        assert_eq!(shell.apply(UiAction::Mute(Dial::Scale)), Vec::new(), "a scale has no sound");
    }

    fn sizes(shell: &Shell) -> (Vec<String>, Option<usize>) {
        let found = shell.panel().rows.into_iter().find_map(|row| match row {
            Row::Choice { label, options, chosen } if label == "Window size" => {
                Some((options.into_iter().map(|(name, _)| name).collect(), chosen))
            }
            _ => None,
        });
        found.expect("the settings have a line for the window size")
    }

    #[test]
    fn the_size_line_shows_the_size_the_window_really_has() {
        let mut shell = shell();
        let offered = ["1280 x 720", "1600 x 900", "1920 x 1080", "2560 x 1440"];
        assert_eq!(sizes(&shell), (offered.iter().map(ToString::to_string).collect(), Some(1)));
        // Dragged by hand: the window's own size joins the offered ones and is the chosen.
        shell.apply(UiAction::Sized(1437, 803));
        let (names, chosen) = sizes(&shell);
        assert_eq!(names.len(), 5, "the offered sizes and the window's own: {names:?}");
        assert_eq!((names[4].as_str(), chosen), ("1437 x 803", Some(4)), "which is the chosen");
        shell.apply(UiAction::Resolution(0));
        assert_eq!(sizes(&shell).0.len(), 4, "an offered size again: the custom one is gone");
        assert_eq!(sizes(&shell).1, Some(0), "and the offered one is chosen");
        // On the whole screen there is nothing to choose: it is what the screen is set to.
        shell.apply(UiAction::Display(DisplayMode::Borderless));
        assert_eq!(sizes(&shell).1, None, "before the display has told: nothing is marked");
        shell.screen_size = Some((3456, 2234));
        assert_eq!(sizes(&shell), (vec!["3456 x 2234".to_owned()], Some(0)), "borderless");
        shell.apply(UiAction::Display(DisplayMode::FullScreen));
        assert_eq!(sizes(&shell), (vec!["3456 x 2234".to_owned()], Some(0)), "full screen");
        let before = shell.settings;
        assert_eq!(shell.apply(UiAction::Resolution(usize::MAX)), Vec::new(), "not a choice");
        assert_eq!(shell.settings, before, "clicking it changes nothing");
        shell.apply(UiAction::Display(DisplayMode::Window));
        assert_eq!(sizes(&shell).0.len(), 4, "back in a window: the sizes of a window");
    }

    #[test]
    fn the_screen_shows_what_is_set() {
        let mut shell = shell();
        shell.locale = Locale::De;
        shell.apply(UiAction::Display(DisplayMode::FullScreen));
        shell.apply(UiAction::Mute(Dial::Overall));
        let rows = shell.panel().rows;
        let choices: Vec<(&str, Vec<&str>, Option<usize>)> = rows
            .iter()
            .filter_map(|row| match row {
                Row::Choice { label, options, chosen } => Some((
                    label.as_str(),
                    options.iter().map(|(name, _)| name.as_str()).collect(),
                    *chosen,
                )),
                _ => None,
            })
            .collect();
        // What happens after an extinction is no setting of the game any more: it is
        // answered for one experiment (`shell/extinct.rs`).
        assert_eq!(choices.len(), 2, "display and window size");
        assert_eq!(
            choices[0],
            ("Anzeige", vec!["Fenster", "Rahmenlos", "Vollbild"], Some(2)),
            "mode"
        );
        assert_eq!(choices[1].1[1], "1600 x 900", "the sizes are spelled out");
        assert_eq!(choices[1].2, None, "on the whole screen none of them applies");
        let sliders: Vec<(&str, &str, Option<bool>)> = rows
            .iter()
            .filter_map(|row| match row {
                Row::Slider { label, value, muted, .. } => {
                    Some((label.as_str(), value.as_str(), *muted))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            sliders,
            [
                ("Größe der Oberfläche", "100 %", None),
                ("Gesamt", "80 %", Some(true)),
                ("Musik", "60 %", Some(false)),
                ("Effekte", "70 %", Some(false)),
            ],
            "every slider with its value, and whether it is silenced"
        );
    }

    #[test]
    fn the_language_of_the_system_says_so_until_one_is_chosen() {
        let behind = |shown: &Shell| {
            shown.panel().rows.into_iter().find_map(|row| match row {
                Row::Languages { system, .. } => Some(system.1),
                _ => None,
            })
        };
        let mut shell = shell();
        assert!(shell.settings.language_from_system, "nobody chose a language yet");
        assert_eq!(behind(&shell), Some(Some("(system)".to_owned())), "the settings say so");
        // Picking the very language the system set is a choice too.
        shell.apply(UiAction::Languages);
        let effects = shell.apply(UiAction::Locale(Locale::En));
        assert_eq!(effects, vec![Effect::SaveSettings], "the choice is stored");
        assert!(!shell.settings.language_from_system, "it is the player's now");
        assert_eq!(behind(&shell), Some(None), "and nothing stands behind its name");
        shell.settings.language_from_system = true;
        shell.locale = Locale::De;
        assert_eq!(behind(&shell), Some(Some("(System)".to_owned())), "in the language shown");
        // The list has an entry for the system: the way back from a chosen language.
        let mut chosen = self::shell();
        chosen.system = Some(Locale::Sv);
        chosen.apply(UiAction::Locale(Locale::Pl));
        chosen.apply(UiAction::Languages);
        let followed = chosen.apply(UiAction::LocaleOfSystem);
        assert_eq!(followed, vec![Effect::SaveSettings], "following the system is stored");
        assert_eq!(chosen.locale, Locale::Sv, "its language at once");
        assert!(chosen.settings.language_from_system && !chosen.languages_open, "and it says so");
        assert!(chosen.apply(UiAction::LocaleOfSystem).is_empty(), "already there: nothing new");
        chosen.apply(UiAction::Locale(Locale::Pl));
        chosen.system = None;
        chosen.apply(UiAction::LocaleOfSystem);
        assert_eq!(chosen.locale, Locale::En, "English where the game lacks the system's");
    }
}
