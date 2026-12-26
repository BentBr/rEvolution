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
use domain_habitat::{STANDARD_HEIGHT, STANDARD_WIDTH};
use domain_i18n::Locale;
use domain_math::Rect as Area;

use super::art::{Art, EVOLY_SIZE, Pose, depth};
use super::form::{build, mark_color};
use super::hud;
use super::menu::MenuRoot;
use super::playback::Forward;
use super::stage::{Insets, Layer, bar_height, framing, stage, to_world};
use crate::lab::{Lab, Playback};
use crate::shell::{Screen, Shell};
use crate::turning::{facing, turn_in, turned};

const SELECTED_SCALE: f32 = 1.5;
pub(crate) const Z_EVOLY: f32 = 0.0;

#[derive(Debug, Component)]
pub(crate) struct StageSprite;

/// Index of the Evoly a sprite shows, within the generation on screen.
#[derive(Debug, Component)]
pub(crate) struct EvolySprite(usize);

/// The spots on the back of the Evoly with this index.
#[derive(Debug, Component)]
pub(crate) struct MarkSprite(usize);

/// How far above its body the spots of an Evoly are drawn: less than the step between
/// two Evolies.
const MARK_ABOVE: f32 = 0.0004;

/// The direction a sprite currently faces, in radians counter-clockwise from east.
#[derive(Debug, Component)]
pub(crate) struct Heading(f32);

/// The ring around the selected Evoly.
#[derive(Debug, Component)]
pub(crate) struct SelectionRing;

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

/// Whether two world lengths differ by more than anyone could see.
fn moved(from: f32, to: f32) -> bool {
    (from - to).abs() > 0.01
}

/// Keeps the habitat clear of whatever covers the window: the creator's tool bar, the
/// panels of a run. Every other screen sees it centred.
pub(crate) fn frame(
    shell: Res<Shell>,
    scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    bars: Query<&ComputedNode, With<MenuRoot>>,
    mut cameras: Query<(&mut Projection, &mut Transform), With<Camera2d>>,
    mut bar: Local<f32>,
) {
    match shell.screen {
        Screen::Creator => {
            // A node's own factor undoes the interface scale too: put that back to get
            // the bar's height in window pixels.
            let measured = bars.iter().map(|node| node.size().y * node.inverse_scale_factor());
            *bar = bar_height(*bar, measured.map(|height| height * scale.0));
        }
        // The dialogs opened from the creator keep its framing.
        Screen::HabitatNameDialog | Screen::HabitatList => {}
        _ => *bar = 0.0,
    }
    let Ok(window) = windows.single() else { return };
    let panels = hud::insets(shell.screen);
    let insets = Insets {
        top: panels.top.mul_add(scale.0, *bar),
        right: panels.right * scale.0,
        bottom: panels.bottom * scale.0,
        left: panels.left * scale.0,
    };
    let wanted = framing(window.width(), window.height(), insets);
    for (mut projection, mut transform) in &mut cameras {
        let framed = matches!(
            projection.as_ref(),
            Projection::Orthographic(lens) if matches!(
                lens.scaling_mode,
                ScalingMode::AutoMin { min_width, min_height }
                    if !moved(min_width, wanted.min_width) && !moved(min_height, wanted.min_height)
            )
        );
        if !framed && let Projection::Orthographic(lens) = projection.as_mut() {
            lens.scaling_mode =
                ScalingMode::AutoMin { min_width: wanted.min_width, min_height: wanted.min_height };
        }
        if moved(transform.translation.x, wanted.x) || moved(transform.translation.y, wanted.y) {
            transform.translation.x = wanted.x;
            transform.translation.y = wanted.y;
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
    hud::on_run(screen) && !playback.fast
}

/// The generation on screen, if there is one to look at.
#[derive(SystemParam)]
pub(crate) struct OnScreen<'w> {
    shell: Res<'w, Shell>,
    playback: Res<'w, Playback>,
    lab: Option<Res<'w, Lab>>,
}

impl OnScreen<'_> {
    pub(crate) fn lab(&self) -> Option<&Lab> {
        self.lab.as_deref().filter(|_| evolies_visible(self.shell.screen, *self.playback))
    }

    pub(crate) fn locale(&self) -> Locale {
        self.shell.locale
    }

    /// How far the game has opened for this player.
    pub(crate) fn step(&self) -> domain_opening::Step {
        self.shell.step()
    }
}

/// Keeps one sprite per Evoly: respawns them when a new generation starts, moves them otherwise.
pub(crate) fn sync(
    mut commands: Commands,
    scene: OnScreen,
    art: Res<Art>,
    time: Res<Time>,
    mut shown: Local<Option<(u32, u32)>>,
    mut sprites: Query<
        (Entity, &EvolySprite, &mut Heading, &mut Transform, &mut Sprite),
        Without<MarkSprite>,
    >,
    mut marks: Query<(&MarkSprite, &mut Sprite), Without<EvolySprite>>,
) {
    let visible = scene.lab();
    let key = visible.map(|on_screen| (on_screen.id(), on_screen.births()));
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
        let mired = evoly.is_dead();
        let action = || evoly.action(generation.tick(), generation.lifecycle(), habitat);
        if !mired && let Some(wanted) = facing(action().thrust) {
            heading.0 = turned(heading.0, wanted, turn_in(time.delta_secs()));
        }
        // Dead or alive, it is drawn where it is (several ticks pass between two
        // frames) - and written only on change: paused, nothing is placed anew.
        let (x, y) = to_world(evoly.position());
        let chosen = selected == Some(marker.0);
        let above = if chosen { 1.0 } else { 0.0 };
        transform.set_if_neq(Transform {
            translation: Vec3::new(x, y, depth(Z_EVOLY, marker.0) + above),
            rotation: Quat::from_rotation_z(heading.0),
            scale: Vec3::splat(if chosen { SELECTED_SCALE } else { 1.0 }),
        });
        let (image, atlas) = if mired {
            // Dead: the picture of the slain, or of the one stuck in the tar.
            art.dead(build(evoly), evoly.is_slain())
        } else {
            let pose = Pose::at(generation.tick(), evoly.is_sheltered());
            art.evoly(pose, build(evoly), millis, marker.0)
        };
        if sprite.image != image || sprite.texture_atlas.as_ref() != Some(&atlas) {
            sprite.image = image;
            sprite.texture_atlas = Some(atlas);
        }
    }
    for (marker, mut sprite) in &mut marks {
        let Some(evoly) = generation.evolies().get(marker.0) else { continue };
        let wanted = mark_color(evoly.is_sheltered());
        if sprite.color != wanted {
            sprite.color = wanted;
        }
    }
}

/// One sprite per newborn Evoly, already facing where its first gene pushes.
fn hatch(commands: &mut Commands, art: &Art, lab: &Lab) {
    let generation = lab.generation();
    for (index, evoly) in generation.evolies().iter().enumerate() {
        let action =
            evoly.action(generation.tick(), generation.lifecycle(), lab.experiment().habitat());
        let heading = facing(action.thrust).unwrap_or(0.0);
        let (image, atlas) = if evoly.is_dead() {
            art.dead(build(evoly), evoly.is_slain())
        } else {
            let pose = Pose::at(generation.tick(), evoly.is_sheltered());
            art.evoly(pose, build(evoly), 0, index)
        };
        let (x, y) = to_world(evoly.position());
        let size = Some(Vec2::splat(EVOLY_SIZE));
        let spots = art.marks(build(evoly), evoly.is_sheltered());
        let mut body = commands.spawn((
            EvolySprite(index),
            Heading(heading),
            Sprite { image, texture_atlas: Some(atlas), custom_size: size, ..default() },
            Transform::from_xyz(x, y, depth(Z_EVOLY, index))
                .with_rotation(Quat::from_rotation_z(heading)),
        ));
        // The spots lie on the back: same size, same turn, a hair above the body.
        if let Some((marks, cell, color)) = spots {
            let sprite = Sprite {
                image: marks,
                texture_atlas: Some(cell),
                custom_size: size,
                color,
                ..default()
            };
            body.with_child((MarkSprite(index), sprite, Transform::from_xyz(0.0, 0.0, MARK_ABOVE)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
