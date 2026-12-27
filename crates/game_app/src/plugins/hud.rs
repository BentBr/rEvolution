//! The bars around a running experiment: counters on top, the controls and the survival
//! chart below, and the screen shown while fast-forwarding. Nothing is written over the
//! habitat itself. They are laid out in `bars`; the sidebar is drawn by `sidepanel`.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use domain_i18n::Msg;

use super::bars::{FastPanel, LifeBar, PauseIcon, RunPanel};
use super::playback::Forward;
use super::stage::Insets;
use super::theme::Icon;
use crate::lab::{Lab, Playback, Speed};
use crate::readout::{self, Summary, Tile};
use crate::shell::{Notice, Screen, Shell};

/// Height of the bar on top, width of the sidebar and height of the controls, at the
/// designed window size.
pub(crate) const TOP: f32 = 52.0;
pub(crate) const SIDE: f32 = 400.0;
pub(crate) const BOTTOM: f32 = 104.0;
pub(crate) const TILES: usize = 5;
/// The speed buttons, each with the key that does the same.
pub(crate) const SPEEDS: [(Speed, KeyCode); 7] = [
    (Speed::X1, KeyCode::Digit1),
    (Speed::X3, KeyCode::Digit2),
    (Speed::X5, KeyCode::Digit3),
    (Speed::X10, KeyCode::Digit4),
    (Speed::X20, KeyCode::Digit5),
    (Speed::X50, KeyCode::Digit8),
    (Speed::X100, KeyCode::Digit9),
];

/// One text on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub(crate) enum Slot {
    /// The bar on top: a counter and what it counts.
    TileValue(usize),
    TileLabel(usize),
    /// Beside the lifespan bar: time and pace.
    Life,
    /// Above the chart: what it shows - or a notice.
    Caption,
    /// Above the chart, right: how the last generation went.
    Last,
    /// The buttons below the habitat and on the fast-forward screen.
    Until,
    Skip,
    Stop,
    Settings,
    FastTitle,
    FastGeneration,
    FastLines,
}

/// Whether an experiment is on screen, alone or behind a dialog.
pub(crate) const fn on_run(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Lab
            | Screen::Pause
            | Screen::SaveDialog
            | Screen::Extinct
            | Screen::Lose(_)
            | Screen::Staged(_)
    )
}

/// What the panels cover of a window drawn at the designed size.
pub(crate) const fn insets(screen: Screen) -> Insets {
    if on_run(screen) {
        Insets { top: TOP, right: SIDE, bottom: BOTTOM, left: 0.0 }
    } else if matches!(
        screen,
        Screen::Creator
            | Screen::HabitatNameDialog
            | Screen::HabitatList
            | Screen::Unsaved(_)
            | Screen::DeleteHabitat
    ) {
        // The creator, and what opens over it: the habitat must not jump behind a dialog.
        Insets {
            top: super::workbench::TOP,
            right: 0.0,
            bottom: super::workbench::BOTTOM,
            left: super::workbench::RAIL,
        }
    } else {
        Insets { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 }
    }
}

/// The warning sign before the caption of the chart: there while the caption says that
/// something failed.
#[derive(Component)]
pub(crate) struct Warned;

/// Every text of the bars at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Shown {
    tiles: Vec<Tile>,
    life: String,
    caption: String,
    /// The caption is a notice that something failed.
    warns: bool,
    last: String,
    buttons: [String; 4],
    fast: Option<Summary>,
}

impl Shown {
    /// What stands on screen: nothing outside a running experiment; the counters while
    /// watching; the summary while fast-forwarding - the worker's while the lab is away.
    pub(crate) fn of(
        shell: &Shell,
        lab: Option<&Lab>,
        playback: Playback,
        forward: Option<&Summary>,
    ) -> Self {
        if !on_run(shell.screen) || (lab.is_none() && forward.is_none()) {
            return Self::default();
        }
        let locale = shell.locale;
        let warns = shell.notice.as_ref().is_some_and(Notice::warns);
        let notice = shell.notice.as_ref().map(|notice| notice.text(locale));
        let buttons = [Msg::ControlUntil, Msg::ControlSkip, Msg::ControlStop, Msg::ControlSettings]
            .map(|caption| caption.text(locale).to_owned());
        let fast = playback.fast.then(|| {
            forward.cloned().or_else(|| lab.map(|lab| readout::summary(lab, playback.left, locale)))
        });
        if let Some(summary) = fast.flatten() {
            let (caption, last) = summary.captions.clone();
            return Self { caption, last, buttons, fast: Some(summary), ..Self::default() };
        }
        let Some(lab) = lab else { return Self::default() };
        let (caption, last) = readout::captions(lab, locale);
        // A notice takes the place of the chart's caption.
        let (caption, last) = notice.map_or((caption, last), |said| (said, String::new()));
        Self {
            tiles: readout::tiles(lab, locale).into(),
            life: readout::life(lab, playback, locale),
            caption,
            warns,
            last,
            buttons,
            fast: None,
        }
    }

    /// What `slot` says; empty means there is nothing to say.
    pub(crate) fn text(&self, slot: Slot) -> String {
        let tile = |index: usize| self.tiles.get(index);
        let fast = self.fast.as_ref();
        match slot {
            Slot::TileValue(index) => tile(index).map_or_default(|tile| tile.value.clone()),
            Slot::TileLabel(index) => tile(index).map_or_default(|tile| tile.label.clone()),
            Slot::Life => self.life.clone(),
            Slot::Caption => self.caption.clone(),
            Slot::Last => self.last.clone(),
            Slot::Until => self.buttons[0].clone(),
            Slot::Skip => self.buttons[1].clone(),
            Slot::Stop => self.buttons[2].clone(),
            Slot::Settings => self.buttons[3].clone(),
            Slot::FastTitle => fast.map_or_default(|summary| summary.title.clone()),
            Slot::FastGeneration => fast.map_or_default(|summary| summary.generation.clone()),
            Slot::FastLines => fast.map_or_default(fast_lines),
        }
    }

    pub(crate) const fn is_fast(&self) -> bool {
        self.fast.is_some()
    }
}

/// The results so far, and the totals in one line below them.
fn fast_lines(summary: &Summary) -> String {
    let totals: Vec<String> =
        summary.tiles.iter().map(|tile| format!("{} {}", tile.value, tile.label)).collect();
    summary.lines.iter().cloned().chain([totals.join(" | ")]).collect::<Vec<_>>().join("\n")
}

type Panels<'w, 's> = Query<'w, 's, (&'static mut Visibility, Has<FastPanel>), With<RunPanel>>;

pub(crate) fn refresh(
    shell: Res<Shell>,
    lab: Option<Res<Lab>>,
    playback: Res<Playback>,
    forward: Option<Res<Forward>>,
    mut blocks: Query<(&Slot, &mut Text)>,
    mut panels: Panels,
    mut signs: Query<&mut Node, With<Warned>>,
) {
    let summary = forward.as_deref().map(|forward| &forward.summary);
    let shown = Shown::of(&shell, lab.as_deref(), *playback, summary);
    let running = on_run(shell.screen) && (lab.is_some() || forward.is_some());
    for (mut visibility, fast) in &mut panels {
        let wanted = if running && fast == shown.is_fast() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
    let sign = if shown.warns { Display::Flex } else { Display::None };
    for mut node in &mut signs {
        if node.display != sign {
            node.display = sign;
        }
    }
    for (slot, mut text) in &mut blocks {
        let wanted = shown.text(*slot);
        if **text != wanted {
            **text = wanted;
        }
    }
}

/// Fills the lifespan bar and shows on the pause button what a press would do.
pub(crate) fn gauges(
    lab: Option<Res<Lab>>,
    playback: Res<Playback>,
    server: Res<AssetServer>,
    mut bars: Query<&mut Node, With<LifeBar>>,
    mut buttons: Query<&mut ImageNode, With<PauseIcon>>,
) {
    let share = lab.as_deref().map_or(0.0, readout::life_share);
    for mut node in &mut bars {
        let wanted = Val::Percent(share * 100.0);
        if node.width != wanted {
            node.width = wanted;
        }
    }
    let picture = if playback.paused { Icon::Play } else { Icon::Pause };
    let wanted = server.load(picture.path());
    for mut image in &mut buttons {
        if image.image != wanted {
            image.image = wanted.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;

    use super::*;
    use crate::shell::Fault;

    fn shell(screen: Screen) -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = screen;
        shell
    }

    fn lab() -> Lab {
        Lab::new(1, ExperimentConfig { habitat: HabitatId::OpenPlain.into(), ..Default::default() })
    }

    const SLOTS: [Slot; 12] = [
        Slot::TileValue(0),
        Slot::TileLabel(0),
        Slot::Life,
        Slot::Caption,
        Slot::Last,
        Slot::Until,
        Slot::Skip,
        Slot::Stop,
        Slot::Settings,
        Slot::FastTitle,
        Slot::FastGeneration,
        Slot::FastLines,
    ];

    #[test]
    fn nothing_is_shown_outside_a_running_experiment() {
        let lab = lab();
        let in_menu = Shown::of(&shell(Screen::MainMenu), Some(&lab), Playback::default(), None);
        let no_lab = Shown::of(&shell(Screen::Lab), None, Playback::default(), None);
        for slot in SLOTS {
            assert!(in_menu.text(slot).is_empty(), "{slot:?} in the main menu");
            assert!(no_lab.text(slot).is_empty(), "{slot:?} without an experiment");
        }
    }

    #[test]
    fn watching_shows_the_counters_the_time_and_the_chart_captions() {
        let lab = lab();
        let shown = Shown::of(&shell(Screen::Lab), Some(&lab), Playback::default(), None);
        assert_eq!(shown.text(Slot::TileValue(0)), "Open Plain", "the habitat");
        assert_eq!(shown.text(Slot::TileValue(1)), "Generation 1", "the generation");
        assert_eq!(shown.text(Slot::TileLabel(4)), "deaths", "the last counter");
        assert!(shown.text(Slot::TileValue(TILES)).is_empty(), "there is no sixth");
        assert!(shown.text(Slot::Life).ends_with("| 1x"), "time and pace");
        assert_eq!(shown.text(Slot::Caption), "Survivors, all 0 generations", "the chart");
        assert_eq!(shown.text(Slot::Until), "Until all survive", "the buttons are named");
        assert_eq!(shown.text(Slot::Skip), "Skip generations", "both of them");
        assert!(!shown.is_fast() && shown.text(Slot::FastTitle).is_empty(), "not fast-forwarding");
        let behind = Shown::of(&shell(Screen::Pause), Some(&lab), Playback::default(), None);
        assert_eq!(behind, shown, "behind the pause menu the bars stay as they are");
    }

    #[test]
    fn a_notice_takes_the_caption_and_the_question_for_a_number_leaves_it_alone() {
        let lab = lab();
        let mut shell = shell(Screen::Lab);
        shell.locale = Locale::De;
        shell.notice = Some(Notice::AllSurvived(42));
        let noted = Shown::of(&shell, Some(&lab), Playback::default(), None);
        let said = noted.text(Slot::Caption);
        assert_eq!(said, "Jedes Evoly hat Generation 42 überlebt", "the notice, in German");
        assert!(noted.text(Slot::Last).is_empty(), "and nothing beside it");
        assert!(!noted.warns, "good news carries no warning sign");
        shell.notice = Some(Notice::SaveFailed(Fault::Full));
        assert!(Shown::of(&shell, Some(&lab), Playback::default(), None).warns, "a failure does");
        shell.notice = Some(Notice::AllSurvived(42));
        let asking = Playback { entry: Some(25), ..Playback::default() };
        let asked = Shown::of(&shell, Some(&lab), asking, None);
        assert_eq!(asked, noted, "the question has a dialog of its own: the bars stay as they are");
    }

    #[test]
    fn fast_forward_shows_its_summary_from_the_lab_or_from_the_worker() {
        let lab = lab();
        let fast = Playback { fast: true, ..Playback::default() };
        let here = Shown::of(&shell(Screen::Lab), Some(&lab), fast, None);
        assert!(here.is_fast(), "the first frame, before the worker took the lab");
        assert!(here.text(Slot::FastTitle).starts_with("Fast-forward"), "what is going on");
        assert_eq!(here.text(Slot::FastGeneration), "generation 1", "where it is");
        let lines = here.text(Slot::FastLines);
        assert!(lines.starts_with("last generation: -"), "the results: {lines}");
        assert!(lines.ends_with("0 extinctions | 0 deaths"), "and the totals: {lines}");
        assert_eq!(here.text(Slot::Stop), "Stop", "the way out");
        assert!(here.text(Slot::Life).is_empty(), "no lifespan is watched");

        let mut reported = readout::summary(&lab, Some(40), Locale::En);
        reported.generation = "generation 12".to_owned();
        let away = Shown::of(&shell(Screen::Lab), None, fast, Some(&reported));
        assert_eq!(away.text(Slot::FastGeneration), "generation 12", "the worker's counters");
        assert!(away.text(Slot::FastTitle).contains("40 more generations"), "what is left");
    }

    #[test]
    fn the_panels_surround_the_habitat_only_while_an_experiment_is_on_screen() {
        // Also behind the two questions of a paused experiment: nothing jumps when one is asked.
        let asked = [
            Screen::Lose(crate::shell::Going::Restart),
            Screen::Staged(crate::shell::Onward::Back),
        ];
        for screen in [Screen::Lab, Screen::Pause, Screen::SaveDialog].into_iter().chain(asked) {
            let around = insets(screen);
            assert!(around.top > 0.0 && around.right > 0.0 && around.bottom > 0.0, "{screen:?}");
            assert!(around.left.abs() < f32::EPSILON, "nothing on the west side: {screen:?}");
        }
        for screen in [Screen::MainMenu, Screen::Setup, Screen::Achievements] {
            let around = insets(screen);
            assert!(around.top + around.right + around.bottom < f32::EPSILON, "{screen:?}");
        }
    }

    #[test]
    fn the_creator_leaves_the_habitat_the_room_between_its_three_panels() {
        let asked = Screen::Unsaved(crate::shell::Leaving::Back);
        for screen in [Screen::Creator, Screen::HabitatNameDialog, Screen::HabitatList, asked] {
            let around = insets(screen);
            assert!(
                around.top > 0.0 && around.left > 0.0 && around.bottom > 0.0,
                "bars above and below, tools on the west side: {screen:?}"
            );
            assert!(around.right.abs() < f32::EPSILON, "nothing on the east side: {screen:?}");
            // At the designed size the habitat is 1056 x 594: as high as the room is.
            let (wide, high) =
                (1280.0 - around.left - around.right, 720.0 - around.top - around.bottom);
            assert!((high - 594.0).abs() < 0.01 && wide >= 1056.0, "{wide} x {high}");
        }
    }
}
