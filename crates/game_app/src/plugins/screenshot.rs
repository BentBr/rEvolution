//! `--screenshot <file>`: capture one PNG of the window after a warm-up, then exit.
//!
//! For visual verification where OS-level screen capture is unavailable (agents,
//! remote shells). Inert unless the flag is given.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};

/// Frames to wait so the scene has settled and some Evolies have moved.
const CAPTURE_FRAME: u32 = 240;
/// Frames to wait after the capture so GPU readback and disk write complete.
const EXIT_FRAME: u32 = 300;

#[derive(Debug, Resource)]
struct Capture {
    path: PathBuf,
    frame: u32,
}

/// What to do on a given frame of the capture run.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Wait,
    Capture,
    Exit,
}

const fn step_for(frame: u32) -> Step {
    if frame == CAPTURE_FRAME {
        Step::Capture
    } else if frame >= EXIT_FRAME {
        Step::Exit
    } else {
        Step::Wait
    }
}

fn capture_after_warmup(
    mut commands: Commands,
    mut capture: ResMut<Capture>,
    mut exit: MessageWriter<AppExit>,
) {
    capture.frame = capture.frame.saturating_add(1);
    match step_for(capture.frame) {
        Step::Wait => {}
        Step::Capture => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(capture.path.clone()));
        }
        Step::Exit => {
            exit.write(AppExit::Success);
        }
    }
}

pub(crate) fn plugin(path: Option<PathBuf>) -> impl Fn(&mut App) {
    move |app: &mut App| {
        if let Some(path) = path.clone() {
            app.insert_resource(Capture { path, frame: 0 })
                .add_systems(Update, capture_after_warmup);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_once_then_exits() {
        assert_eq!(step_for(1), Step::Wait, "warm-up");
        assert_eq!(step_for(CAPTURE_FRAME), Step::Capture, "capture frame");
        assert_eq!(step_for(CAPTURE_FRAME + 1), Step::Wait, "waiting for the disk write");
        assert_eq!(step_for(EXIT_FRAME), Step::Exit, "exit frame");
        assert_eq!(step_for(EXIT_FRAME + 5), Step::Exit, "keeps asking to exit");
    }
}
