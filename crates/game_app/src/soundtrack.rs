//! Which music plays where, which sound answers what the player does, and how loud.
//! Pure: `plugins/music.rs` only carries it out.

use infra_persistence::{Settings, Volume};

use crate::shell::{Screen, UiAction};

/// How long a track takes to fade in or out when the music changes: slowly, so
/// that one track gives way to the next without a step.
pub(crate) const FADE_SECONDS: f32 = 5.0;

/// One piece of music. Each loops for as long as it is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Track {
    /// The main menu and the pages reached from it.
    Menu,
    /// Watching an experiment whose seed is even.
    Run,
    /// Watching an experiment whose seed is odd.
    RunSecond,
    FastForward,
    /// Setting up an experiment and building habitats.
    Workshop,
    /// The experiment stands still: paused, or a page is open over it.
    Still,
}

impl Track {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 6] =
        [Self::Menu, Self::Run, Self::RunSecond, Self::FastForward, Self::Workshop, Self::Still];

    /// The file below `assets/`.
    pub(crate) const fn path(self) -> &'static str {
        match self {
            Self::Menu => "music/menu.ogg",
            Self::Run => "music/run-1.ogg",
            Self::RunSecond => "music/run-2.ogg",
            Self::FastForward => "music/fast-forward.ogg",
            Self::Workshop => "music/workshop.ogg",
            Self::Still => "music/still.ogg",
        }
    }
}

/// What the experiment on screen is doing, as far as the music cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mood {
    pub(crate) paused: bool,
    pub(crate) fast: bool,
    /// Decides which of the two tracks an experiment is watched to.
    pub(crate) seed: u64,
}

/// The track that belongs to `screen`. `mood` is the experiment, if there is one.
pub(crate) const fn track(screen: Screen, mood: Option<Mood>) -> Track {
    match screen {
        Screen::MainMenu
        | Screen::Load
        | Screen::Achievements
        | Screen::AchievementsReset
        | Screen::Settings
        | Screen::Credits => Track::Menu,
        Screen::Setup
        | Screen::Creator
        | Screen::HabitatNameDialog
        | Screen::Unsaved(_)
        | Screen::DeleteHabitat
        | Screen::HabitatList
        | Screen::HabitatPicker
        | Screen::FoundersPicker
        | Screen::HabitatChange
        | Screen::Refound => Track::Workshop,
        Screen::Pause
        | Screen::SaveDialog
        | Screen::ExperimentSettings
        | Screen::Staged(_)
        | Screen::Lose(_)
        | Screen::Extinct => Track::Still,
        Screen::Lab => match mood {
            Some(Mood { fast: true, .. }) => Track::FastForward,
            Some(Mood { paused: true, .. }) => Track::Still,
            Some(Mood { seed, .. }) if seed % 2 == 1 => Track::RunSecond,
            _ => Track::Run,
        },
    }
}

/// A short sound that answers something the player did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cue {
    /// A button.
    Click,
    /// Going back, closing.
    Back,
    /// One step of a value.
    Tick,
    /// Something switched on or off.
    Toggle,
    /// An experiment starts or is loaded, a name is confirmed.
    Confirm,
    /// An achievement is unlocked: its pop-up comes in. Nothing the player clicked.
    Award,
}

impl Cue {
    pub(crate) const ALL: [Self; 6] =
        [Self::Click, Self::Back, Self::Tick, Self::Toggle, Self::Confirm, Self::Award];

    /// The file below `assets/`.
    pub(crate) const fn path(self) -> &'static str {
        match self {
            Self::Click => "sounds/click.ogg",
            Self::Back => "sounds/back.ogg",
            Self::Tick => "sounds/tick.ogg",
            Self::Toggle => "sounds/toggle.ogg",
            Self::Confirm => "sounds/confirm.ogg",
            Self::Award => "sounds/award.ogg",
        }
    }
}

/// The sound `action` makes, if any. Typing, dragging a slider and what the window
/// does by itself are silent.
pub(crate) const fn cue(action: UiAction) -> Option<Cue> {
    match action {
        UiAction::Type(_) | UiAction::Erase | UiAction::Sized(..) | UiAction::Dial(..) => None,
        UiAction::Cancel => Some(Cue::Back),
        UiAction::Adjust(..) => Some(Cue::Tick),
        UiAction::Toggle(_) | UiAction::Mute(_) => Some(Cue::Toggle),
        UiAction::Start | UiAction::Load(_) | UiAction::Confirm => Some(Cue::Confirm),
        _ => Some(Cue::Click),
    }
}

fn share(level: Volume) -> f32 {
    if level.muted { 0.0 } else { f32::from(level.percent.min(100)) / 100.0 }
}

/// How loud music is, `0.0..=1.0`: the overall level times the music level.
pub(crate) fn loudness(settings: &Settings) -> f32 {
    share(settings.overall) * share(settings.music)
}

/// How loud a [`Cue`] is, `0.0..=1.0`: the overall level times the effects level.
pub(crate) fn cue_loudness(settings: &Settings) -> f32 {
    share(settings.overall) * share(settings.effects)
}

/// The gain of a track `seconds` later, `0.0..=1.0`: a wanted track rises to full
/// within [`FADE_SECONDS`], any other falls to nothing as fast.
pub(crate) fn faded(gain: f32, wanted: bool, seconds: f32) -> f32 {
    let step = seconds.max(0.0) / FADE_SECONDS;
    if wanted { (gain + step).min(1.0) } else { (gain - step).max(0.0) }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const WATCHING: Mood = Mood { paused: false, fast: false, seed: 2 };

    #[test]
    fn every_screen_has_its_music() {
        for screen in [Screen::MainMenu, Screen::Load, Screen::Settings, Screen::Credits] {
            assert_eq!(track(screen, None), Track::Menu, "{screen:?}: the menu's track");
        }
        assert_eq!(track(Screen::Achievements, Some(WATCHING)), Track::Menu, "also from a run");
        for screen in [Screen::Setup, Screen::Creator, Screen::HabitatPicker, Screen::HabitatList] {
            assert_eq!(track(screen, None), Track::Workshop, "{screen:?}: the workshop's track");
        }
        for screen in [Screen::Pause, Screen::SaveDialog, Screen::ExperimentSettings] {
            assert_eq!(track(screen, Some(WATCHING)), Track::Still, "{screen:?}: it stands still");
        }
    }

    #[test]
    fn the_experiment_decides_what_is_heard_while_watching() {
        assert_eq!(track(Screen::Lab, Some(WATCHING)), Track::Run, "an even seed");
        let odd = Mood { seed: 7, ..WATCHING };
        assert_eq!(track(Screen::Lab, Some(odd)), Track::RunSecond, "an odd seed: the other");
        let paused = Mood { paused: true, ..odd };
        assert_eq!(track(Screen::Lab, Some(paused)), Track::Still, "paused");
        let fast = Mood { fast: true, ..paused };
        assert_eq!(track(Screen::Lab, Some(fast)), Track::FastForward, "fast-forward wins");
        assert_eq!(track(Screen::Lab, None), Track::Run, "no experiment yet: the first track");
    }

    #[test]
    fn music_is_as_loud_as_both_levels_allow() {
        let standard = Settings::default();
        assert!((loudness(&standard) - 0.48).abs() < 1e-6, "80 % of 60 %");
        let silenced = Settings { music: Volume { muted: true, ..standard.music }, ..standard };
        assert!(loudness(&silenced).abs() < f32::EPSILON, "music silenced");
        let all_off = Settings { overall: Volume { percent: 0, muted: false }, ..standard };
        assert!(loudness(&all_off).abs() < f32::EPSILON, "everything at nothing");
        let full = Settings {
            overall: Volume { percent: 100, muted: false },
            music: Volume { percent: 250, muted: false },
            ..standard
        };
        assert!((loudness(&full) - 1.0).abs() < f32::EPSILON, "never louder than full");
    }

    #[test]
    fn a_track_fades_in_and_out_in_five_seconds() {
        assert!((faded(0.0, true, 0.5) - 0.1).abs() < 1e-6, "a tenth after half a second");
        assert!((faded(0.9, true, 1.0) - 1.0).abs() < f32::EPSILON, "never above full");
        assert!((faded(1.0, false, 0.5) - 0.9).abs() < 1e-6, "and down as slowly");
        assert!(faded(0.1, false, 1.0).abs() < f32::EPSILON, "never below nothing");
        assert!((faded(0.4, true, -1.0) - 0.4).abs() < f32::EPSILON, "time does not run back");
        let mut gain = 0.0;
        for _ in 0..120 {
            gain = faded(gain, true, 1.0 / 60.0);
        }
        assert!((gain - 0.4).abs() < 1e-3, "two fifths after two seconds of frames: {gain}");
        for _ in 0..180 {
            gain = faded(gain, true, 1.0 / 60.0);
        }
        assert!((gain - 1.0).abs() < 1e-3, "full after five: {gain}");
    }

    #[test]
    fn every_track_is_a_file_of_its_own_in_the_assets() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut paths: Vec<&str> = Track::ALL.iter().map(|track| track.path()).collect();
        for path in &paths {
            assert!(assets.join(path).is_file(), "{path} is missing from the assets");
        }
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), Track::ALL.len(), "no two tracks share a file");
        let shipped = std::fs::read_dir(assets.join("music")).unwrap().count();
        assert_eq!(shipped, Track::ALL.len(), "and no file is shipped that nothing plays");
    }

    #[test]
    fn what_the_player_does_has_its_sound() {
        use crate::shell::{Field, Step, Switch};
        assert_eq!(cue(UiAction::Open(Screen::Settings)), Some(Cue::Click), "a button");
        assert_eq!(cue(UiAction::Reseed), Some(Cue::Click), "any other button too");
        assert_eq!(cue(UiAction::Cancel), Some(Cue::Back), "back");
        assert_eq!(cue(UiAction::Adjust(Field::Founders, Step::Up)), Some(Cue::Tick), "a step");
        assert_eq!(cue(UiAction::Toggle(Switch::Deletion)), Some(Cue::Toggle), "a checkbox");
        assert_eq!(cue(UiAction::Start), Some(Cue::Confirm), "an experiment starts");
        assert_eq!(cue(UiAction::Confirm), Some(Cue::Confirm), "Enter");
        for silent in [UiAction::Type('a'), UiAction::Erase, UiAction::Sized(800, 600)] {
            assert_eq!(cue(silent), None, "{silent:?} makes no sound");
        }
    }

    #[test]
    fn a_cue_is_as_loud_as_the_effects_level_allows_and_has_its_file() {
        let standard = Settings::default();
        assert!((cue_loudness(&standard) - 0.56).abs() < 1e-6, "80 % of 70 %");
        let silenced = Settings { effects: Volume { muted: true, ..standard.effects }, ..standard };
        assert!(cue_loudness(&silenced).abs() < f32::EPSILON, "effects silenced");
        assert!(loudness(&silenced) > 0.0, "the music is not");
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for sound in Cue::ALL {
            assert!(assets.join(sound.path()).is_file(), "{} is missing", sound.path());
        }
        let shipped = std::fs::read_dir(assets.join("sounds")).unwrap().count();
        assert_eq!(shipped, Cue::ALL.len(), "no sound is shipped that nothing plays");
    }
}
