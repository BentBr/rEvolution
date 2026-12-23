//! The settings screen: window, interface scale and sound levels as rows, and what
//! their controls change.

use domain_i18n::Msg;
use infra_persistence::{DisplayMode, Level, RESOLUTIONS, Settings, UI_SCALE_MAX, UI_SCALE_MIN};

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
const fn level(settings: &Settings, dial: Dial) -> Option<Level> {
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

fn with_level(settings: Settings, dial: Dial, change: impl Fn(Level) -> Level) -> Settings {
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
            UiAction::Dial(Dial::Scale, percent) => Settings { ui_scale: percent, ..settings },
            // Moving a level makes it heard again.
            UiAction::Dial(dial, percent) => {
                with_level(settings, dial, |_| Level { percent, muted: false })
            }
            UiAction::Mute(dial) => {
                with_level(settings, dial, |level| Level { muted: !level.muted, ..level })
            }
            _ => return None,
        }
        .checked(),
    )
}

impl Shell {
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

    pub(super) fn settings(&self) -> Vec<Row> {
        let settings = self.settings;
        let modes = MODES.map(|(mode, name)| (self.label(name), UiAction::Display(mode)));
        let sizes = RESOLUTIONS.iter().enumerate().map(|(index, (width, height))| {
            let name =
                Msg::ResolutionValue.with(self.locale, &[&width.to_string(), &height.to_string()]);
            (name, UiAction::Resolution(index))
        });
        vec![
            Row::Title(self.label(Msg::Settings)),
            Row::Button(
                Msg::Language.with(self.locale, &[self.locale.name()]),
                UiAction::SwitchLocale,
            ),
            Row::Group(self.label(Msg::SettingsGraphics)),
            Row::Choice {
                label: self.label(Msg::SettingsDisplay),
                options: modes.into(),
                chosen: MODES.iter().position(|(mode, _)| *mode == settings.display),
            },
            Row::Choice {
                label: self.label(Msg::SettingsResolution),
                options: sizes.collect(),
                chosen: RESOLUTIONS.iter().position(|size| *size == settings.resolution),
            },
            self.slider(Dial::Scale),
            Row::Text(self.label(Msg::SettingsScaleHint)),
            Row::Group(self.label(Msg::SettingsSound)),
            self.slider(Dial::Overall),
            self.slider(Dial::Music),
            self.slider(Dial::Effects),
            Row::Text(self.label(Msg::SoundSilent)),
            self.button(Msg::Credits, UiAction::Open(Screen::Credits)),
            self.back(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_i18n::Locale;

    use super::*;

    fn shell() -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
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
        assert_eq!(shell.apply(UiAction::Dial(Dial::Scale, 110)), save, "the scale");
        assert_eq!(shell.settings.ui_scale, 110, "is taken over");
        shell.apply(UiAction::Dial(Dial::Scale, 250));
        assert_eq!(shell.settings.ui_scale, UI_SCALE_MAX, "and never leaves its range");
    }

    #[test]
    fn a_level_can_be_silenced_and_moving_it_makes_it_heard_again() {
        let mut shell = shell();
        shell.apply(UiAction::Mute(Dial::Music));
        assert_eq!(shell.settings.music, Level { percent: 60, muted: true }, "the level is kept");
        assert!(!shell.settings.overall.muted, "the others are untouched");
        shell.apply(UiAction::Mute(Dial::Music));
        assert!(!shell.settings.music.muted, "pressed again: heard again");
        shell.apply(UiAction::Mute(Dial::Effects));
        shell.apply(UiAction::Dial(Dial::Effects, 35));
        assert_eq!(shell.settings.effects, Level { percent: 35, muted: false }, "moved: heard");
        assert_eq!(shell.apply(UiAction::Mute(Dial::Scale)), Vec::new(), "a scale has no sound");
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
        assert_eq!(choices.len(), 2, "display and window size");
        assert_eq!(
            choices[0],
            ("Anzeige", vec!["Fenster", "Rahmenlos", "Vollbild"], Some(2)),
            "mode"
        );
        assert_eq!(choices[1].1[1], "1600 x 900", "the sizes are spelled out");
        assert_eq!(choices[1].2, Some(1), "and the default one is chosen");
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
}
