//! Draws the habitat (the running one, or the creator's draft) and one sprite per Evoly.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::camera::ScalingMode;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::ComputedNode;
use bevy::window::PrimaryWindow;
use domain_habitat::{Habitat, PieceKind, STANDARD_HEIGHT, STANDARD_WIDTH};
use domain_math::{Rect as Area, Vec2 as Point};

use super::art::{Art, EVOLY_SIZE, Pose, Surface, facing, turned};
use super::menu::MenuRoot;
use super::playback::Forward;
use super::pointer::Pointer;
use crate::lab::{Lab, Playback};
use crate::shell::{Screen, Shell};

const SELECTED_SCALE: f32 = 1.5;
/// How far an Evoly turns towards its new heading per frame, in radians.
const TURN: f32 = 0.25;
/// How far from an Evoly a click may land and still select it, in habitat units.
const PICK_REACH: f32 = 16.0;
const Z_EVOLY: f32 = 0.0;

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
    pub(crate) const fn color(self) -> Color {
        match self {
            Self::Ground => Color::srgb(0.071, 0.220, 0.251),
            Self::Impediment => Color::srgb(0.435, 0.322, 0.188),
            Self::Nursery => Color::srgb(0.220, 0.271, 0.549),
            Self::Refuge => Color::srgb(0.141, 0.416, 0.282),
            Self::Barrier => Color::srgb(0.486, 0.541, 0.549),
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

    /// The picture this layer is drawn with; the others are plain colours.
    const fn surface(self) -> Option<Surface> {
        match self {
            Self::Nursery => Some(Surface::Nursery),
            Self::Refuge => Some(Surface::Refuge),
            Self::Barrier => Some(Surface::Barrier),
            Self::Impediment => Some(Surface::Impediment),
            Self::Ground | Self::Preview => None,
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

/// The direction a sprite currently faces, in radians counter-clockwise from east.
#[derive(Debug, Component)]
pub(crate) struct Heading(f32);

/// The ring around the selected Evoly.
#[derive(Debug, Component)]
pub(crate) struct SelectionRing;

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

/// One rectangle of a small picture: left, top, width and height in pixels.
pub(crate) type Patch = (Layer, [f32; 4]);

/// `habitat` as a picture `width` pixels wide: its rectangles back to front, and the
/// height of the picture. The top of the picture is the north of the habitat.
pub(crate) fn miniature(habitat: &Habitat, width: f32) -> (Vec<Patch>, f32) {
    let bounds = habitat.bounds();
    let scale = width / bounds.width();
    let (west, north) =
        (bounds.center().x - bounds.width() / 2.0, bounds.center().y + bounds.height() / 2.0);
    let patches = habitat_stage(habitat)
        .into_iter()
        .map(|(layer, area)| {
            let left = area.center().x - area.width() / 2.0 - west;
            let top = north - (area.center().y + area.height() / 2.0);
            (layer, [left * scale, top * scale, area.width() * scale, area.height() * scale])
        })
        .collect();
    (patches, bounds.height() * scale)
}

/// Every rectangle to draw for the current screen, back to front.
pub(crate) fn stage(shell: &Shell, lab: Option<&Lab>) -> Vec<(Layer, Area)> {
    match shell.screen {
        Screen::Creator | Screen::HabitatNameDialog | Screen::HabitatList => {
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
        Screen::MainMenu
        | Screen::Setup
        | Screen::Load
        | Screen::HabitatPicker
        | Screen::Achievements
        | Screen::AchievementsReset => Vec::new(),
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

pub(crate) fn spawn_ring(mut commands: Commands, art: Res<Art>) {
    let size = Vec2::splat(EVOLY_SIZE * SELECTED_SCALE);
    let sprite = Sprite { image: art.ring.clone(), custom_size: Some(size), ..default() };
    commands.spawn((SelectionRing, sprite, Visibility::Hidden));
}

/// How the camera has to look at the habitat when a bar of height `bar` covers the top of a
/// `width` x `height` window: the world height that must be visible, and how far the camera
/// moves north, so that the whole habitat lies below the bar.
pub(crate) fn framing(width: f32, height: f32, bar: f32) -> (f32, f32) {
    if width <= 0.0 || height <= 0.0 {
        return (STANDARD_HEIGHT, 0.0);
    }
    let covered = (bar / height).clamp(0.0, 0.5);
    let needed = STANDARD_HEIGHT / (1.0 - covered);
    let visible = needed.max(STANDARD_WIDTH * height / width);
    (needed, covered * visible / 2.0)
}

/// Whether two world lengths differ by more than anyone could see.
fn moved(from: f32, to: f32) -> bool {
    (from - to).abs() > 0.01
}

/// Keeps the creator's canvas clear of its tool bar; every other screen sees the habitat centred.
pub(crate) fn frame(
    shell: Res<Shell>,
    windows: Query<&Window, With<PrimaryWindow>>,
    bars: Query<&ComputedNode, With<MenuRoot>>,
    mut cameras: Query<(&mut Projection, &mut Transform), With<Camera2d>>,
    mut bar: Local<f32>,
) {
    match shell.screen {
        Screen::Creator => {
            let tallest = bars.iter().map(|node| node.size().y * node.inverse_scale_factor());
            *bar = tallest.fold(0.0, f32::max);
        }
        // The dialogs opened from the creator keep its framing.
        Screen::HabitatNameDialog | Screen::HabitatList => {}
        _ => *bar = 0.0,
    }
    let Ok(window) = windows.single() else { return };
    let (min_height, north) = framing(window.width(), window.height(), *bar);
    for (mut projection, mut transform) in &mut cameras {
        let framed = matches!(
            projection.as_ref(),
            Projection::Orthographic(lens) if matches!(
                lens.scaling_mode,
                ScalingMode::AutoMin { min_height: current, .. } if !moved(current, min_height)
            )
        );
        if !framed && let Projection::Orthographic(lens) = projection.as_mut() {
            lens.scaling_mode = ScalingMode::AutoMin { min_width: STANDARD_WIDTH, min_height };
        }
        if moved(transform.translation.y, north) {
            transform.translation.y = north;
        }
    }
}

/// The sprites of one rectangle, back to front.
fn sprites_of(art: &Art, layer: Layer, size: Vec2) -> Vec<Sprite> {
    match layer.surface() {
        Some(surface) => art.piece(surface, size).to_vec(),
        None if layer == Layer::Ground => vec![art.ground(size)],
        None => vec![Sprite::from_color(layer.color(), size)],
    }
}

/// Redraws the habitat whenever the rectangles to show have changed.
pub(crate) fn draw_stage(
    mut commands: Commands,
    shell: Res<Shell>,
    art: Res<Art>,
    lab: Option<Res<Lab>>,
    forward: Option<Res<Forward>>,
    mut drawn: Local<Vec<(Layer, Area)>>,
    sprites: Query<Entity, With<StageSprite>>,
) {
    // While the lab is away fast-forwarding, its habitat stays on screen.
    if forward.is_some() {
        return;
    }
    let wanted = stage(&shell, lab.as_deref());
    if *drawn == wanted {
        return;
    }
    for sprite in &sprites {
        commands.entity(sprite).despawn();
    }
    for (layer, area) in &wanted {
        let (x, y) = to_world(area.center());
        let mut depth = layer.depth();
        for sprite in sprites_of(&art, *layer, Vec2::new(area.width(), area.height())) {
            commands.spawn((StageSprite, sprite, Transform::from_xyz(x, y, depth)));
            depth += 0.1;
        }
    }
    *drawn = wanted;
}

/// Whether Evolies are drawn: an experiment is on screen and not fast-forwarding.
const fn evolies_visible(screen: Screen, playback: Playback) -> bool {
    matches!(screen, Screen::Lab | Screen::Pause | Screen::SaveDialog) && !playback.fast
}

/// The generation on screen, if there is one to look at.
#[derive(SystemParam)]
pub(crate) struct OnScreen<'w> {
    shell: Res<'w, Shell>,
    playback: Res<'w, Playback>,
    lab: Option<Res<'w, Lab>>,
}

impl OnScreen<'_> {
    fn lab(&self) -> Option<&Lab> {
        self.lab.as_deref().filter(|_| evolies_visible(self.shell.screen, *self.playback))
    }
}

/// Keeps one sprite per Evoly: respawns them when a new generation starts, moves them otherwise.
pub(crate) fn sync(
    mut commands: Commands,
    scene: OnScreen,
    art: Res<Art>,
    time: Res<Time>,
    mut shown: Local<Option<(u32, u32)>>,
    mut sprites: Query<(Entity, &EvolySprite, &mut Heading, &mut Transform, &mut Sprite)>,
) {
    let visible = scene.lab();
    let key =
        visible.map(|on_screen| (on_screen.id(), on_screen.experiment().upcoming_generation()));
    if *shown != key {
        *shown = key;
        for (entity, ..) in &sprites {
            commands.entity(entity).despawn();
        }
        if let Some(on_screen) = visible {
            hatch(&mut commands, &art, on_screen);
        }
        return;
    }
    let Some(on_screen) = visible else { return };
    let generation = on_screen.generation();
    let habitat = on_screen.experiment().habitat();
    let selected = on_screen.selected().map(|(index, _)| index);
    let millis = time.elapsed().as_millis();
    for (_, marker, mut heading, mut transform, mut sprite) in &mut sprites {
        let Some(evoly) = generation.evolies().get(marker.0) else { continue };
        let action = evoly.action(generation.tick(), generation.lifecycle(), habitat);
        if let Some(wanted) = facing(action.thrust) {
            heading.0 = turned(heading.0, wanted, TURN);
        }
        let (x, y) = to_world(evoly.position());
        let chosen = selected == Some(marker.0);
        transform.translation = Vec3::new(x, y, if chosen { Z_EVOLY + 1.0 } else { Z_EVOLY });
        transform.rotation = Quat::from_rotation_z(heading.0);
        transform.scale = Vec3::splat(if chosen { SELECTED_SCALE } else { 1.0 });
        let pose = Pose::at(generation.tick(), evoly.is_sheltered());
        let vigor = evoly.genome().temperament().vigor.get();
        let (image, atlas) = art.evoly(pose, vigor, millis, marker.0);
        sprite.image = image;
        sprite.texture_atlas = Some(atlas);
    }
}

/// One sprite per newborn Evoly, already facing where its first gene pushes.
fn hatch(commands: &mut Commands, art: &Art, lab: &Lab) {
    let generation = lab.generation();
    for (index, evoly) in generation.evolies().iter().enumerate() {
        let action =
            evoly.action(generation.tick(), generation.lifecycle(), lab.experiment().habitat());
        let heading = facing(action.thrust).unwrap_or(0.0);
        let vigor = evoly.genome().temperament().vigor.get();
        let pose = Pose::at(generation.tick(), evoly.is_sheltered());
        let (image, atlas) = art.evoly(pose, vigor, 0, index);
        let (x, y) = to_world(evoly.position());
        commands.spawn((
            EvolySprite(index),
            Heading(heading),
            Sprite {
                image,
                texture_atlas: Some(atlas),
                custom_size: Some(Vec2::splat(EVOLY_SIZE)),
                ..default()
            },
            Transform::from_xyz(x, y, Z_EVOLY).with_rotation(Quat::from_rotation_z(heading)),
        ));
    }
}

/// Puts the ring on the selected Evoly, and hides it while there is none.
pub(crate) fn mark_selected(
    scene: OnScreen,
    time: Res<Time>,
    mut rings: Query<(&mut Transform, &mut Visibility), With<SelectionRing>>,
) {
    let place = scene.lab().and_then(Lab::selected).map(|(_, evoly)| to_world(evoly.position()));
    for (mut transform, mut visibility) in &mut rings {
        *visibility = if place.is_some() { Visibility::Visible } else { Visibility::Hidden };
        if let Some((x, y)) = place {
            transform.translation = Vec3::new(x, y, Z_EVOLY + 2.0);
            transform.rotation = Quat::from_rotation_z(-0.6 * time.elapsed_secs());
        }
    }
}

/// A click on the habitat selects the Evoly under the pointer.
pub(crate) fn select(
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    lab: Option<ResMut<Lab>>,
) {
    if let Some(mut lab) = lab
        && mouse.just_pressed(MouseButton::Left)
        && !pointer.over_ui
        && let Some(point) = pointer.habitat
    {
        lab.select_at(point, PICK_REACH);
    }
}

/// Arrow up and down step through the ancestors of the selected Evoly.
pub(crate) fn trace(keys: Res<ButtonInput<KeyCode>>, lab: Option<ResMut<Lab>>) {
    let Some(mut lab) = lab else { return };
    for (key, older) in [(KeyCode::ArrowUp, true), (KeyCode::ArrowDown, false)] {
        if keys.just_pressed(key) {
            lab.step_ancestor(older);
        }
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
    fn the_camera_frames_the_habitat_below_a_bar() {
        assert_eq!(framing(1600.0, 900.0, 0.0), (900.0, 0.0), "no bar: the habitat is centred");
        let (visible, north) = framing(1600.0, 900.0, 180.0);
        assert!((visible - 1125.0).abs() < 0.01, "a fifth is covered, so more is shown: {visible}");
        // The bar covers the top fifth of what is visible; its lower edge is the habitat's north edge.
        let bar_bottom = north + visible / 2.0 - visible / 5.0;
        assert!(
            (bar_bottom - 450.0).abs() < 0.01,
            "the habitat ends where the bar ends: {bar_bottom}"
        );
        let (tall_visible, tall_north) = framing(800.0, 900.0, 90.0);
        assert!((tall_visible - 1000.0).abs() < 0.01, "what a narrow window needs: {tall_visible}");
        assert!(
            (tall_north - 90.0).abs() < 0.01,
            "a narrow window shows 1800 units, a tenth of them under the bar: {tall_north}"
        );
        assert_eq!(framing(0.0, 0.0, 50.0), (900.0, 0.0), "a window without a size is left alone");
        let (capped, _) = framing(1600.0, 900.0, 5000.0);
        assert!((capped - 1800.0).abs() < 0.01, "a bar never takes more than half: {capped}");
    }

    #[test]
    fn menus_show_no_habitat() {
        let lab = Lab::new(1, ExperimentConfig::default());
        for screen in [Screen::MainMenu, Screen::Setup, Screen::Load, Screen::Achievements] {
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

    #[test]
    fn a_miniature_is_the_habitat_scaled_down_with_north_at_the_top() {
        let habitat = HabitatId::TheWall.build();
        let (patches, height) = miniature(&habitat, 320.0);
        assert!((height - 180.0).abs() < 1e-3, "a fifth of 1600 x 900, got {height}");
        let (first, ground) = patches[0];
        assert_eq!(first, Layer::Ground, "the ground is drawn first");
        assert!(
            ground
                .iter()
                .zip([0.0, 0.0, 320.0, 180.0])
                .all(|(got, want)| (got - want).abs() < 1e-3),
            "and fills the picture: {ground:?}"
        );
        assert_eq!(patches.len(), habitat_stage(&habitat).len(), "every rectangle is there");
        let scale = 0.2;
        let refuge = habitat.refuge();
        let drawn = patches.iter().find(|(layer, _)| *layer == Layer::Refuge).expect("a refuge").1;
        let expected = [
            (refuge.center().x - refuge.width() / 2.0) * scale,
            (900.0 - refuge.center().y - refuge.height() / 2.0) * scale,
            refuge.width() * scale,
            refuge.height() * scale,
        ];
        assert!(
            drawn.iter().zip(expected).all(|(got, want)| (got - want).abs() < 1e-3),
            "the refuge sits where it is in the habitat, y flipped: {drawn:?} vs {expected:?}"
        );
        for (layer, [left, top, width, tall]) in &patches {
            assert!(
                *left >= -1e-3 && *top >= -1e-3 && left + width <= 320.001 && top + tall <= 180.001,
                "{layer:?} stays inside the picture"
            );
        }
    }
}
