//! Makes the window what the settings say: its mode and, as a window, its size - and
//! tells the settings what the player made of the window by hand.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::window::{
    MonitorSelection, PrimaryWindow, VideoModeSelection, WindowMode, WindowResizeConstraints,
};
use domain_math::ratio;
use infra_persistence::{DisplayMode, WINDOW_MAX, WINDOW_MIN};

use super::menu::Pending;
use crate::shell::{Shell, UiAction};

/// The window mode of a display setting, on the screen the window is on.
pub(crate) const fn window_mode(display: DisplayMode) -> WindowMode {
    match display {
        DisplayMode::Window => WindowMode::Windowed,
        DisplayMode::Borderless => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        DisplayMode::FullScreen => {
            WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current)
        }
    }
}

/// Applies mode and size when they were changed in the settings - not every frame, so
/// a window the player resized by hand stays as it is.
pub(crate) fn apply(
    shell: Res<Shell>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut applied: Local<Option<(DisplayMode, (u32, u32))>>,
) {
    let wanted = (shell.settings.display, shell.settings.resolution);
    let Some(before) = applied.replace(wanted) else { return };
    if before == wanted {
        return;
    }
    for mut window in &mut windows {
        window.mode = window_mode(wanted.0);
        if wanted.0 == DisplayMode::Window {
            let (width, height) = wanted.1;
            window.resolution.set(ratio(width, 1), ratio(height, 1));
        }
    }
}

/// Frames a size has to stay the same before it counts: a window being dragged passes
/// through many sizes, and only the last one is worth remembering.
const SETTLE: u32 = 20;

/// A size, and for how many frames in a row it was seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Steady {
    size: (u32, u32),
    frames: u32,
}

impl Steady {
    /// Takes in the size of this frame. `true` once: in the frame the size has stood
    /// still for long enough.
    pub(crate) const fn settled(&mut self, seen: (u32, u32)) -> bool {
        if seen.0 == self.size.0 && seen.1 == self.size.1 {
            self.frames = self.frames.saturating_add(1);
        } else {
            *self = Self { size: seen, frames: 0 };
        }
        self.frames == SETTLE
    }
}

/// A window cannot be dragged smaller than the smallest size that is stored.
pub(crate) fn smallest_window() -> WindowResizeConstraints {
    WindowResizeConstraints {
        min_width: ratio(WINDOW_MIN.0, 1),
        min_height: ratio(WINDOW_MIN.1, 1),
        ..default()
    }
}

/// A length in whole pixels; what is no length is none.
fn whole(length: f32) -> u32 {
    format!("{length:.0}").parse().unwrap_or(0)
}

/// What the settings screen has to know about the window, and the action that follows
/// from it: the size a window was dragged to, or the size of the screen it fills.
pub(crate) fn seen(
    display: DisplayMode,
    stored: (u32, u32),
    (logical, physical): ((u32, u32), (u32, u32)),
    settled: bool,
) -> (Option<(u32, u32)>, Option<UiAction>) {
    if display != DisplayMode::Window {
        return (Some(physical), None);
    }
    // A size no window can be kept at (a minimised window reports none at all) is not
    // taken over: storing it would bring the default size back and resize the window.
    let fits = (WINDOW_MIN.0..=WINDOW_MAX.0).contains(&logical.0)
        && (WINDOW_MIN.1..=WINDOW_MAX.1).contains(&logical.1);
    let resized = settled && fits && logical != stored;
    (None, resized.then_some(UiAction::Sized(logical.0, logical.1)))
}

/// Tells the shell what the window is: a window dragged to a new size keeps it (and it
/// is stored), a window that fills the screen shows what the screen is set to.
pub(crate) fn follow(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut shell: ResMut<Shell>,
    mut pending: ResMut<Pending>,
    mut steady: Local<Steady>,
) {
    let Ok(window) = windows.single() else { return };
    let size = &window.resolution;
    let physical = (size.physical_width(), size.physical_height());
    // The physical size decides whether anything changed; the rest is only then worked out.
    let settled = steady.settled(physical);
    let whole_screen = shell.settings.display != DisplayMode::Window;
    if !settled && shell.screen_size == whole_screen.then_some(physical) {
        return;
    }
    let logical = (whole(size.width()), whole(size.height()));
    let (screen, action) =
        seen(shell.settings.display, shell.settings.resolution, (logical, physical), settled);
    if shell.screen_size != screen {
        shell.screen_size = screen;
    }
    if let Some(action) = action {
        let effects = shell.apply(action);
        pending.0.extend(effects);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_display_setting_has_its_window_mode() {
        assert_eq!(window_mode(DisplayMode::Window), WindowMode::Windowed, "a window");
        assert!(
            matches!(window_mode(DisplayMode::Borderless), WindowMode::BorderlessFullscreen(_)),
            "the whole screen, as the screen is set"
        );
        assert!(
            matches!(window_mode(DisplayMode::FullScreen), WindowMode::Fullscreen(..)),
            "the whole screen, exclusively"
        );
    }

    #[test]
    fn a_size_counts_once_it_has_stood_still() {
        let mut steady = Steady::default();
        let dragging = (0..50_u32).any(|step| steady.settled((1_000 + step, 700)));
        assert!(!dragging, "a window being dragged has no size worth keeping");
        let mut frames = (0..100).map(|_| steady.settled((1437, 803)));
        assert_eq!(
            frames.position(|settled| settled),
            usize::try_from(SETTLE).ok(),
            "after a moment"
        );
        assert!(!frames.any(|settled| settled), "and it is told once, not every frame");
    }

    #[test]
    fn a_dragged_window_keeps_its_size_and_a_filled_screen_shows_its_own() {
        let stored = (1600, 900);
        let sizes = ((1437, 803), (2874, 1606));
        assert_eq!(
            seen(DisplayMode::Window, stored, sizes, true),
            (None, Some(UiAction::Sized(1437, 803))),
            "in logical pixels, like the sizes on offer"
        );
        assert_eq!(seen(DisplayMode::Window, stored, sizes, false), (None, None), "not yet");
        for unfit in [(0, 0), (500, 300), (WINDOW_MAX.0 + 1, 900)] {
            assert_eq!(
                seen(DisplayMode::Window, stored, (unfit, unfit), true),
                (None, None),
                "a size that cannot be kept is ignored, not replaced by the default: {unfit:?}"
            );
        }
        let same = ((1600, 900), (3200, 1800));
        assert_eq!(seen(DisplayMode::Window, stored, same, true), (None, None), "nothing new");
        for mode in [DisplayMode::Borderless, DisplayMode::FullScreen] {
            assert_eq!(
                seen(mode, stored, ((1728, 1117), (3456, 2234)), true),
                (Some((3456, 2234)), None),
                "{mode:?}: the pixels of the screen, and the window size stays what it was"
            );
        }
    }

    #[test]
    fn lengths_are_whole_pixels() {
        assert_eq!(whole(1436.6), 1437, "rounded");
        assert_eq!(whole(803.0), 803, "exact");
        assert_eq!(whole(-4.0), 0, "no length");
        assert_eq!(whole(f32::NAN), 0, "no number");
    }
}
