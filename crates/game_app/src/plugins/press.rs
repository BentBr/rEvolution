//! The buttons of a running experiment: pause, speeds, fast-forward, and the ones of
//! the sidebar. A button does what its key does.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use super::ask::AskPanel;
use super::bars::RunPanel;
use super::hit;
use super::menu::Pending;
use super::music::Cues;
use super::playback::{after_keys, answers_at, speed_for};
use super::pointer::Pointer;
use super::theme::SHELL;
use crate::lab::{Lab, Playback};
use crate::shell::{Screen, Shell, UiAction};
use crate::soundtrack::Cue;

/// What a button of the run does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Control {
    /// The same as pressing this key: Space, 1 to 5, 6, 7.
    Key(KeyCode),
    /// Back from the selected Evoly to the population.
    Deselect,
    /// One ancestor further back, or one step towards the selected Evoly again.
    Ancestor { older: bool },
    /// Show what the experiment was started with.
    Settings,
    /// Preserve the generation seen last, or - while one is preserved - give it back.
    Preserve { on: bool },
    /// On to the setup of the next habitat that is not mastered yet.
    NextHabitat,
}

/// A button of the run, with its colours at rest and under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Component)]
pub(crate) struct Press {
    pub(crate) control: Control,
    pub(crate) rest: Color,
    pub(crate) hover: Color,
}

/// Whether a button shows what is going on right now: the chosen speed.
pub(crate) fn lit(control: Control, playback: Playback) -> bool {
    match control {
        Control::Key(key) => !playback.fast && speed_for(key) == Some(playback.speed),
        Control::Deselect | Control::Ancestor { .. } | Control::Settings | Control::NextHabitat => {
            false
        }
        // A preserved generation keeps its switch lit.
        Control::Preserve { on } => on,
    }
}

/// What a pressed button makes of the playback state and of the lab.
pub(crate) fn pressed(control: Control, playback: Playback, lab: Option<&mut Lab>) -> Playback {
    match (control, lab) {
        (Control::Key(key), _) => after_keys(playback, &[key]),
        (Control::Deselect, Some(lab)) => {
            lab.deselect();
            playback
        }
        (Control::Preserve { on }, Some(lab)) => {
            lab.preserve(!on);
            playback
        }
        (Control::Ancestor { older }, Some(lab)) => {
            lab.step_ancestor(older);
            playback
        }
        // The settings are a screen of the shell: `press` opens it.
        (Control::Deselect | Control::Ancestor { .. } | Control::Preserve { .. }, None)
        | (Control::Settings | Control::NextHabitat, _) => playback,
    }
}

/// Shows the buttons of the run that are open at this step of the opening, and takes
/// the others out of the layout.
pub(crate) fn stage(shell: Res<Shell>, mut buttons: Query<(&Press, &mut Node)>) {
    let step = shell.step();
    for (button, mut node) in &mut buttons {
        let open = match button.control {
            Control::Key(key) => answers_at(step, key, false),
            // The switch that preserves is only drawn where it is open.
            Control::Deselect
            | Control::Ancestor { .. }
            | Control::Settings
            | Control::NextHabitat
            | Control::Preserve { .. } => true,
        };
        let wanted = if open { Display::Flex } else { Display::None };
        if node.display != wanted {
            node.display = wanted;
        }
    }
}

type Buttons<'w, 's> = Query<
    'w,
    's,
    (
        &'static Press,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        Option<&'static CalculatedClip>,
        &'static InheritedVisibility,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;
type Panels<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static UiGlobalTransform, &'static InheritedVisibility),
    Or<(With<RunPanel>, With<AskPanel>)>,
>;

/// Whether a button answers the pointer. Under a dialog (pause, save, the question
/// after an extinction) the buttons of the run are still to be seen and answer nothing:
/// only `live`, in the lab itself, they do. And while the question for a number is open
/// only its own two buttons do, not the buttons of the run that lie behind it.
pub(crate) const fn answers(control: Control, asking: bool, live: bool) -> bool {
    live && (!asking || matches!(control, Control::Key(KeyCode::Enter | KeyCode::Escape)))
}

/// Colours the buttons, and presses the one under the pointer on a click. A click on a
/// panel is not a click into the habitat.
pub(crate) fn press(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Buttons,
    panels: Panels,
    (mut playback, mut lab): (ResMut<Playback>, Option<ResMut<Lab>>),
    mut pointer: ResMut<Pointer>,
    (mut shell, mut pending, mut cues): (ResMut<Shell>, ResMut<Pending>, ResMut<Cues>),
) {
    let cursor = windows.single().ok().and_then(Window::physical_cursor_position);
    let under = |node: &ComputedNode,
                 transform: &UiGlobalTransform,
                 clip: Option<&CalculatedClip>,
                 shown: &InheritedVisibility| {
        shown.get() && cursor.is_some_and(|cursor| hit::under(node, transform, clip, cursor))
    };
    let live = shell.screen == Screen::Lab;
    if panels.iter().any(|(node, transform, shown)| under(node, transform, None, shown)) {
        pointer.over_ui = true;
    }
    let mut hit = None;
    for (button, node, transform, clip, shown, mut background, mut border) in &mut buttons {
        let over = under(node, transform, clip, shown)
            && answers(button.control, playback.entry.is_some(), live);
        let wanted = if over { button.hover } else { button.rest };
        if background.0 != wanted {
            background.0 = wanted;
        }
        // What is chosen is framed in shell: amber is for what the screen is for.
        let frame = if lit(button.control, *playback) { SHELL } else { wanted };
        if border.top != frame {
            *border = BorderColor::all(frame);
        }
        if over {
            hit = Some(button.control);
        }
    }
    if let Some(control) = hit
        && mouse.just_pressed(MouseButton::Left)
    {
        cues.push(Cue::Click);
        let asked = match control {
            Control::Settings => Some(UiAction::Open(Screen::ExperimentSettings)),
            Control::NextHabitat => Some(UiAction::NextHabitat),
            _ => None,
        };
        if let Some(action) = asked {
            let effects = shell.apply(action);
            pending.0.extend(effects);
        }
        let next = pressed(control, *playback, lab.as_deref_mut());
        if next != *playback {
            *playback = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::{AncestryRecord, ExperimentConfig};
    use domain_habitat::HabitatId;

    use super::*;
    use crate::lab::Speed;

    #[test]
    fn behind_the_question_only_its_own_buttons_answer() {
        let speed = Control::Key(KeyCode::Digit3);
        assert!(answers(speed, false, true), "a button of the run, normally");
        assert!(!answers(speed, true, true), "but not behind the question: it would type a 3");
        assert!(!answers(Control::Key(KeyCode::Space), true, true), "nor the pause button");
        assert!(!answers(Control::Deselect, true, true), "nor the sidebar");
        assert!(!answers(Control::Settings, true, true), "nor the settings of the experiment");
        assert!(answers(Control::NextHabitat, false, true), "the way on answers in the lab");
        assert!(!answers(Control::NextHabitat, false, false), "and not under a dialog");
        assert!(answers(Control::Key(KeyCode::Enter), true, true), "Start answers");
        assert!(answers(Control::Key(KeyCode::Escape), true, true), "and so does Cancel");
        // Bug: under the pause, save and extinction dialogs the buttons of the run stayed
        // clickable - a speed set there started the fast-forward behind the dialog.
        for control in [speed, Control::Key(KeyCode::Space), Control::Settings, Control::Deselect] {
            assert!(!answers(control, false, false), "{control:?} answers nothing under a dialog");
        }
        assert!(!answers(Control::Key(KeyCode::Enter), true, false), "nor does a question there");
    }

    #[test]
    fn a_button_does_what_its_key_does() {
        let start = Playback::default();
        let paused = pressed(Control::Key(KeyCode::Space), start, None);
        assert!(paused.paused, "the pause button pauses");
        assert!(!pressed(Control::Key(KeyCode::Space), paused, None).paused, "and resumes");
        let quick = pressed(Control::Key(KeyCode::Digit5), start, None);
        assert_eq!(quick.speed, Speed::X20, "the last speed button is the fastest");
        let until = pressed(Control::Key(KeyCode::Digit6), start, None);
        assert!(until.fast && until.left.is_none(), "until all survive: an open fast-forward");
        assert!(!pressed(Control::Key(KeyCode::Space), until, None).fast, "stop ends it");
        let asking = pressed(Control::Key(KeyCode::Digit7), start, None);
        assert_eq!(asking.entry, Some(0), "skip generations asks how many");
    }

    #[test]
    fn only_the_chosen_speed_is_lit() {
        let playback = Playback { speed: Speed::X5, ..Playback::default() };
        assert!(lit(Control::Key(KeyCode::Digit3), playback), "5x is the third speed");
        assert!(!lit(Control::Key(KeyCode::Digit1), playback), "1x is not chosen");
        assert!(!lit(Control::Key(KeyCode::Space), playback), "pause is no speed");
        assert!(!lit(Control::Deselect, playback), "nor is closing the sidebar");
        let fast = Playback { fast: true, ..playback };
        assert!(!lit(Control::Key(KeyCode::Digit3), fast), "fast-forward has no speed");
    }

    #[test]
    fn the_sidebar_buttons_close_the_evoly_and_walk_its_ancestors() {
        let config = ExperimentConfig {
            habitat: HabitatId::OpenPlain.into(),
            founders: 30,
            ancestry: AncestryRecord::Tree,
            ..ExperimentConfig::default()
        };
        let mut lab = Lab::new(1, config);
        let found = (0..60).any(|_| {
            lab.skip(1);
            lab.experiment().pedigree().is_some_and(|tree| tree.line(0).count() > 0)
        });
        assert!(found, "a line with an ancestor within 60 generations");
        let at = lab.generation().evolies()[0].position();
        lab.select_at(at, 1.0);
        let playback = Playback::default();
        let after = pressed(Control::Ancestor { older: true }, playback, Some(&mut lab));
        assert_eq!(after, playback, "the playback goes on as it was");
        assert_eq!(lab.ancestor(), 1, "one ancestor back");
        pressed(Control::Ancestor { older: false }, playback, Some(&mut lab));
        assert_eq!(lab.ancestor(), 0, "and to the Evoly itself again");
        pressed(Control::Deselect, playback, Some(&mut lab));
        assert!(lab.selected().is_none(), "closed: nobody is selected");
        assert_eq!(pressed(Control::Deselect, playback, None), playback, "no lab: nothing");
    }

    #[test]
    fn the_switch_preserves_the_generation_and_gives_it_back() {
        let mut lab = Lab::new(1, ExperimentConfig::default());
        let playback = Playback::default();
        let off = Control::Preserve { on: false };
        assert!(!lit(off, playback), "not lit in nature");
        assert_eq!(pressed(off, playback, Some(&mut lab)), playback, "the playback goes on");
        assert!(lab.experiment().is_preserved(), "preserved");
        let on = Control::Preserve { on: true };
        assert!(lit(on, playback), "lit while a generation is preserved");
        pressed(on, playback, Some(&mut lab));
        assert!(!lab.experiment().is_preserved(), "back to nature");
        assert_eq!(pressed(off, playback, None), playback, "no lab: nothing");
    }
}
