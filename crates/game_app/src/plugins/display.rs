//! Makes the window what the settings say: its mode and, as a window, its size.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, VideoModeSelection, WindowMode};
use domain_math::ratio;
use infra_persistence::DisplayMode;

use crate::shell::Shell;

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
}
