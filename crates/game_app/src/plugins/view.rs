//! Draws the habitat (the running one, or the creator's draft) and one sprite per Evoly.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use domain_habitat::{Habitat, PieceKind, STANDARD_HEIGHT, STANDARD_WIDTH};
use domain_math::{Rect as Area, Vec2 as Point};

use super::pointer::Pointer;
use crate::lab::{Lab, Playback};
use crate::shell::{Screen, Shell};

const EVOLY_SIZE: f32 = 8.0;
const SELECTED_SCALE: f32 = 2.0;
/// How far from an Evoly a click may land and still select it, in habitat units.
const PICK_REACH: f32 = 16.0;
const Z_EVOLY: f32 = 0.0;

const ROAMING: Color = Color::srgb(0.95, 0.80, 0.35);
const SHELTERED: Color = Color::srgb(0.45, 0.95, 0.55);
const SELECTED: Color = Color::srgb(1.0, 1.0, 1.0);

/// What a rectangle of the stage is, which decides its colour and depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    Ground,
    Impediment,
    Nursery,
    Refuge,
    Barrier,
    /// The piece being dragged out in the creator.
    Preview,
}

impl Layer {
    const fn color(self) -> Color {
        match self {
            Self::Ground => Color::srgb(0.10, 0.12, 0.10),
            Self::Impediment => Color::srgb(0.30, 0.22, 0.12),
            Self::Nursery => Color::srgba(0.16, 0.26, 0.48, 0.85),
            Self::Refuge => Color::srgba(0.14, 0.42, 0.20, 0.85),
            Self::Barrier => Color::srgb(0.42, 0.40, 0.38),
            Self::Preview => Color::srgba(1.0, 1.0, 1.0, 0.35),
        }
    }

    const fn depth(self) -> f32 {
        match self {
            Self::Ground => -6.0,
            Self::Impediment => -5.0,
            Self::Nursery => -4.0,
            Self::Refuge => -3.0,
            Self::Barrier => -2.0,
            Self::Preview => -1.0,
        }
    }

    const fn of(kind: PieceKind) -> Self {
        match kind {
            PieceKind::Nursery => Self::Nursery,
            PieceKind::Refuge => Self::Refuge,
            PieceKind::Barrier => Self::Barrier,
            PieceKind::Impediment => Self::Impediment,
        }
    }
}

#[derive(Debug, Component)]
pub(crate) struct StageSprite;

/// Index of the Evoly a sprite shows, within the generation on screen.
#[derive(Debug, Component)]
pub(crate) struct EvolySprite(usize);

/// Habitat coordinates to world coordinates: the habitat is centred on the camera.
pub(crate) fn to_world(point: Point) -> (f32, f32) {
    (point.x - STANDARD_WIDTH / 2.0, point.y - STANDARD_HEIGHT / 2.0)
}

/// World coordinates back to habitat coordinates.
pub(crate) fn to_habitat(x: f32, y: f32) -> Point {
    Point::new(x + STANDARD_WIDTH / 2.0, y + STANDARD_HEIGHT / 2.0)
}

fn habitat_stage(habitat: &Habitat) -> Vec<(Layer, Area)> {
    let mut stage = vec![(Layer::Ground, habitat.bounds())];
    stage.extend(habitat.impediments().iter().map(|area| (Layer::Impediment, *area)));
    stage.push((Layer::Nursery, habitat.nursery()));
    stage.push((Layer::Refuge, habitat.refuge()));
    stage.extend(habitat.barriers().iter().map(|area| (Layer::Barrier, *area)));
    stage
}

/// Every rectangle to draw for the current screen, back to front.
pub(crate) fn stage(shell: &Shell, lab: Option<&Lab>) -> Vec<(Layer, Area)> {
    match shell.screen {
        Screen::Creator | Screen::HabitatNameDialog => {
            let creator = &shell.creator;
            let mut stage = vec![(Layer::Ground, creator.draft.bounds())];
            stage.extend(
                creator.draft.pieces().into_iter().map(|(id, area)| (Layer::of(id.kind), area)),
            );
            stage.extend(creator.preview().map(|(_, area)| (Layer::Preview, area)));
            stage
        }
        Screen::Lab | Screen::Pause | Screen::SaveDialog => {
            lab.map_or_else(Vec::new, |lab| habitat_stage(lab.experiment().habitat()))
        }
        Screen::MainMenu | Screen::Setup | Screen::Load => Vec::new(),
    }
}

pub(crate) fn setup(mut commands: Commands) {
    // Fit the whole habitat into the window whatever its size or aspect ratio.
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
            min_width: STANDARD_WIDTH,
            min_height: STANDARD_HEIGHT,
        },
        ..OrthographicProjection::default_2d()
    };
    commands.spawn((Camera2d, Projection::Orthographic(projection)));
}

/// Redraws the habitat whenever the rectangles to show have changed.
pub(crate) fn draw_stage(
    mut commands: Commands,
    shell: Res<Shell>,
    lab: Option<Res<Lab>>,
    mut drawn: Local<Vec<(Layer, Area)>>,
    sprites: Query<Entity, With<StageSprite>>,
) {
    let wanted = stage(&shell, lab.as_deref());
    if *drawn == wanted {
        return;
    }
    for sprite in &sprites {
        commands.entity(sprite).despawn();
    }
    for (layer, area) in &wanted {
        let (x, y) = to_world(area.center());
        commands.spawn((
            StageSprite,
            Sprite::from_color(layer.color(), Vec2::new(area.width(), area.height())),
            Transform::from_xyz(x, y, layer.depth()),
        ));
    }
    *drawn = wanted;
}

/// Whether Evolies are drawn: an experiment is on screen and not fast-forwarding.
const fn evolies_visible(screen: Screen, playback: Playback) -> bool {
    matches!(screen, Screen::Lab | Screen::Pause | Screen::SaveDialog) && !playback.fast
}

/// Keeps one sprite per Evoly: respawns them when a new generation starts, moves them otherwise.
pub(crate) fn sync(
    mut commands: Commands,
    shell: Res<Shell>,
    playback: Res<Playback>,
    lab: Option<Res<Lab>>,
    mut shown: Local<Option<(u32, u32)>>,
    mut sprites: Query<(Entity, &EvolySprite, &mut Transform, &mut Sprite)>,
) {
    let visible = lab.as_deref().filter(|_| evolies_visible(shell.screen, *playback));
    let key =
        visible.map(|on_screen| (on_screen.id(), on_screen.experiment().upcoming_generation()));
    if *shown != key {
        *shown = key;
        for (entity, ..) in &sprites {
            commands.entity(entity).despawn();
        }
        for (index, evoly) in
            visible.map_or(&[][..], |on_screen| on_screen.generation().evolies()).iter().enumerate()
        {
            let (x, y) = to_world(evoly.position());
            commands.spawn((
                EvolySprite(index),
                Sprite::from_color(ROAMING, Vec2::splat(EVOLY_SIZE)),
                Transform::from_xyz(x, y, Z_EVOLY),
            ));
        }
        return;
    }
    let Some(on_screen) = visible else { return };
    let selected = on_screen.selected().map(|(index, _)| index);
    for (_, marker, mut transform, mut sprite) in &mut sprites {
        if let Some(evoly) = on_screen.generation().evolies().get(marker.0) {
            let (x, y) = to_world(evoly.position());
            let chosen = selected == Some(marker.0);
            transform.translation = Vec3::new(x, y, if chosen { Z_EVOLY + 1.0 } else { Z_EVOLY });
            transform.scale = Vec3::splat(if chosen { SELECTED_SCALE } else { 1.0 });
            sprite.color = if chosen {
                SELECTED
            } else if evoly.is_sheltered() {
                SHELTERED
            } else {
                ROAMING
            };
        }
    }
}

/// A click on the habitat selects the Evoly under the pointer.
pub(crate) fn select(
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    mut lab: ResMut<Lab>,
) {
    if mouse.just_pressed(MouseButton::Left)
        && !pointer.over_ui
        && let Some(point) = pointer.habitat
    {
        lab.select_at(point, PICK_REACH);
    }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;

    use super::*;

    fn shell(screen: Screen) -> Shell {
        let mut shell = Shell::new(Locale::En, &ExperimentConfig::default());
        shell.screen = screen;
        shell
    }

    fn layers(stage: &[(Layer, Area)]) -> Vec<Layer> {
        stage.iter().map(|(layer, _)| *layer).collect()
    }

    #[test]
    fn habitat_and_world_coordinates_convert_both_ways() {
        assert_eq!(
            to_world(Point::new(800.0, 450.0)),
            (0.0, 0.0),
            "the habitat centre is the world origin"
        );
        assert_eq!(to_world(Point::ZERO), (-800.0, -450.0), "south-west corner");
        assert_eq!(to_habitat(800.0, 450.0), Point::new(1600.0, 900.0), "north-east corner");
        let point = Point::new(123.0, 456.0);
        let (x, y) = to_world(point);
        assert_eq!(to_habitat(x, y), point, "round trip");
    }

    #[test]
    fn menus_show_no_habitat() {
        let lab = Lab::new(1, ExperimentConfig::default());
        for screen in [Screen::MainMenu, Screen::Setup, Screen::Load] {
            assert!(stage(&shell(screen), Some(&lab)).is_empty(), "{screen:?} is a plain menu");
        }
        assert!(stage(&shell(Screen::Lab), None).is_empty(), "no experiment, nothing to draw");
    }

    #[test]
    fn the_lab_shows_its_habitat_back_to_front() {
        let config =
            ExperimentConfig { habitat: HabitatId::TheMire.into(), ..ExperimentConfig::default() };
        let lab = Lab::new(1, config);
        let drawn = stage(&shell(Screen::Lab), Some(&lab));
        assert_eq!(
            layers(&drawn),
            [Layer::Ground, Layer::Impediment, Layer::Nursery, Layer::Refuge],
            "the mire: ground, bog, zones"
        );
        assert_eq!(
            stage(&shell(Screen::Pause), Some(&lab)),
            drawn,
            "the pause menu keeps the habitat visible"
        );
        let wall = Lab::new(2, ExperimentConfig::default());
        assert_eq!(
            layers(&stage(&shell(Screen::Lab), Some(&wall))).last(),
            Some(&Layer::Barrier),
            "barriers on top"
        );
    }

    #[test]
    fn the_creator_shows_the_draft_and_the_piece_being_drawn() {
        let mut shell = shell(Screen::Creator);
        assert_eq!(
            layers(&stage(&shell, None)),
            [Layer::Ground, Layer::Nursery, Layer::Refuge],
            "blank canvas"
        );
        shell.creator.press(Point::new(600.0, 200.0));
        shell.creator.drag_to(Point::new(700.0, 600.0));
        assert_eq!(
            layers(&stage(&shell, None)).last(),
            Some(&Layer::Preview),
            "preview while dragging"
        );
        shell.creator.release();
        assert_eq!(
            layers(&stage(&shell, None)).last(),
            Some(&Layer::Barrier),
            "the placed barrier"
        );
    }

    #[test]
    fn layers_are_drawn_in_a_fixed_depth_order() {
        let order = [
            Layer::Ground,
            Layer::Impediment,
            Layer::Nursery,
            Layer::Refuge,
            Layer::Barrier,
            Layer::Preview,
        ];
        assert!(order.windows(2).all(|pair| pair[0].depth() < pair[1].depth()), "back to front");
        assert!(Layer::Preview.depth() < Z_EVOLY, "Evolies are drawn above everything");
        assert_eq!(
            Layer::of(PieceKind::Impediment),
            Layer::Impediment,
            "pieces map to their layer"
        );
    }

    #[test]
    fn evolies_are_hidden_in_menus_and_while_fast_forwarding() {
        let watching = Playback::default();
        assert!(evolies_visible(Screen::Lab, watching), "watching");
        assert!(evolies_visible(Screen::Pause, watching), "paused behind the menu");
        assert!(
            !evolies_visible(Screen::Lab, Playback { fast: true, ..watching }),
            "fast-forward shows counters only"
        );
        assert!(!evolies_visible(Screen::MainMenu, watching), "main menu");
    }
}
