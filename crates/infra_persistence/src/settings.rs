//! What the player set once and expects to find again: language, window, sound levels.

use domain_i18n::Locale;
use serde::{Deserialize, Serialize};

/// The window sizes the settings offer, smallest first.
pub const RESOLUTIONS: [(u32, u32); 4] = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440)];
/// The smallest and largest interface scale, in percent.
pub const UI_SCALE_MIN: u8 = 70;
pub const UI_SCALE_MAX: u8 = 120;

const DEFAULT_RESOLUTION: (u32, u32) = (1600, 900);
/// The smallest and the largest window a settings file can ask for. A window dragged
/// to any size in between is remembered as it is.
pub const WINDOW_MIN: (u32, u32) = (640, 360);
pub const WINDOW_MAX: (u32, u32) = (16_384, 16_384);

/// How the window takes the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    /// A window of the chosen size.
    #[default]
    Window,
    /// The whole screen, without changing what the screen is set to.
    Borderless,
    /// The whole screen, exclusively.
    FullScreen,
}

/// How loud something is, and whether it is silenced without losing that level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    /// 0 to 100.
    pub percent: u8,
    pub muted: bool,
}

impl Level {
    const fn of(percent: u8) -> Self {
        Self { percent, muted: false }
    }

    const fn checked(self) -> Self {
        Self { percent: if self.percent > 100 { 100 } else { self.percent }, muted: self.muted }
    }
}

/// Who founds a habitat anew when a lineage has died out and a saved experiment could
/// take over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AfterExtinction {
    /// The game asks, every time.
    #[default]
    Ask,
    /// Random founders, as in every experiment before the question comes up.
    Random,
    /// The Evolies of the experiment saved last.
    LastSave,
}

/// What the player set once and expects to find again. A file written before a
/// setting existed gets that setting's default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub locale: Locale,
    pub display: DisplayMode,
    /// The size of the window, in logical pixels; used in [`DisplayMode::Window`]. One
    /// of [`RESOLUTIONS`], or whatever the player dragged the window to.
    pub resolution: (u32, u32),
    /// The size of texts, buttons and panels, in percent of what fits the window.
    pub ui_scale: u8,
    pub overall: Level,
    pub music: Level,
    pub effects: Level,
    /// The player does not want the game to open step by step: everything is there.
    pub everything_open: bool,
    /// No longer used: the answer to the question after an extinction belongs to one
    /// experiment, not to the game. Kept so that settings files stay as they are.
    pub after_extinction: AfterExtinction,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: Locale::default(),
            display: DisplayMode::default(),
            resolution: DEFAULT_RESOLUTION,
            ui_scale: 100,
            overall: Level::of(80),
            music: Level::of(60),
            effects: Level::of(70),
            everything_open: false,
            after_extinction: AfterExtinction::Ask,
        }
    }
}

impl Settings {
    /// The same settings with every value inside what the game offers: a file edited by
    /// hand must not open a window of no size or scale the interface away.
    #[must_use]
    pub fn checked(self) -> Self {
        let (width, height) = self.resolution;
        let fits = (WINDOW_MIN.0..=WINDOW_MAX.0).contains(&width)
            && (WINDOW_MIN.1..=WINDOW_MAX.1).contains(&height);
        let resolution = if fits { self.resolution } else { DEFAULT_RESOLUTION };
        Self {
            resolution,
            ui_scale: self.ui_scale.clamp(UI_SCALE_MIN, UI_SCALE_MAX),
            overall: self.overall.checked(),
            music: self.music.checked(),
            effects: self.effects.checked(),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_a_window_at_full_scale_with_the_designed_levels() {
        let settings = Settings::default();
        assert_eq!(settings.display, DisplayMode::Window, "a window");
        assert!(RESOLUTIONS.contains(&settings.resolution), "of an offered size");
        assert_eq!(settings.ui_scale, 100, "at the size that fits");
        let levels =
            [settings.overall, settings.music, settings.effects].map(|level| level.percent);
        assert_eq!(levels, [80, 60, 70], "overall, music, effects");
        assert_eq!(settings.checked(), settings, "and they are valid as they are");
    }

    #[test]
    fn values_outside_what_the_game_offers_are_brought_back() {
        let wild = Settings {
            resolution: (1, 1),
            ui_scale: 0,
            overall: Level { percent: 250, muted: true },
            ..Settings::default()
        };
        let checked = wild.checked();
        assert_eq!(checked.resolution, DEFAULT_RESOLUTION, "no size at all: the default one");
        let dragged = Settings { resolution: (1437, 803), ..Settings::default() }.checked();
        assert_eq!(dragged.resolution, (1437, 803), "a window dragged to its size keeps it");
        for outside in [(639, 900), (1600, 359), (16_385, 900), (1600, 16_385)] {
            let kept = Settings { resolution: outside, ..Settings::default() }.checked();
            assert_eq!(kept.resolution, DEFAULT_RESOLUTION, "{outside:?} is no window");
        }
        for edge in [WINDOW_MIN, WINDOW_MAX] {
            let kept = Settings { resolution: edge, ..Settings::default() }.checked();
            assert_eq!(kept.resolution, edge, "{edge:?} is the edge of what is allowed");
        }
        assert_eq!(checked.ui_scale, UI_SCALE_MIN, "never smaller than the smallest scale");
        assert_eq!(checked.overall, Level { percent: 100, muted: true }, "never above 100");
        let huge = Settings { ui_scale: 255, ..Settings::default() }.checked();
        assert_eq!(huge.ui_scale, UI_SCALE_MAX, "never larger than the largest scale");
    }
}
