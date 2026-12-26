//! The callout over a paused experiment: a frame around what it explains, a shade over
//! everything else, and a bubble with one button. What it says comes from `shell::tour`.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::{UiGlobalTransform, UiTransform};
use bevy::window::PrimaryWindow;
use domain_habitat::Habitat;
use domain_math::Vec2 as Point;

use super::bubble::{BUBBLE, POINTER, Place, place, shades, turn};
use super::menu::Clickable;
use super::stage::to_world;
use super::theme::{EVOLY, Fonts, INK, SHELL};
use super::widgets::{rounded, words};
use crate::lab::{Lab, Playback};
use crate::shell::{Callout, Screen, Shell, Target, UiAction};

const SHADE: Color = Color::srgba(0.031, 0.102, 0.122, 0.62);
const INK_BRIGHT: Color = Color::srgb_u8(0x4a, 0x2c, 0x0a);

/// A part of the interface a callout can point at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub(crate) struct Explained(pub(crate) Target);

#[derive(Debug, Component)]
pub(crate) struct CalloutRoot;

/// The part of the habitat a callout points at, if it points at one.
const fn habitat_part(target: Target, habitat: &Habitat) -> Option<(Point, Point)> {
    let part = match target {
        Target::Nursery => habitat.nursery(),
        Target::Refuge => habitat.refuge(),
        Target::Habitat => habitat.bounds(),
        Target::Lifespan
        | Target::Counter
        | Target::Sidebar
        | Target::Controls
        | Target::Nothing => return None,
    };
    Some((part.min(), part.max()))
}

/// Run condition: no callout holds the experiment.
pub(crate) fn quiet(shell: Res<Shell>) -> bool {
    shell.tour.is_none()
}

/// Begins the tour that is due: at most one per generation, never while fast-forwarding
/// or while the game asks for a number.
pub(crate) fn begin(mut shell: ResMut<Shell>, lab: Option<Res<Lab>>, playback: Res<Playback>) {
    let Some(lab) = lab else { return };
    if playback.fast || playback.entry.is_some() {
        return;
    }
    let generation = lab.generation_number();
    if shell.tour_due(generation).is_some() {
        shell.begin_tour(generation);
    }
}

/// A length in another unit: both parts times `factor`.
fn scaled(length: Vec2, factor: f32) -> Vec2 {
    Vec2::new(length.x * factor, length.y * factor)
}

fn boxed(area: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(area.min.x),
        top: Val::Px(area.min.y),
        width: Val::Px(area.width()),
        height: Val::Px(area.height()),
        ..default()
    }
}

fn spawn(
    commands: &mut Commands,
    (fonts, server): (&Fonts, &AssetServer),
    callout: &Callout,
    place: &Place,
    window: Vec2,
) {
    let cover = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    };
    commands.spawn((CalloutRoot, cover, GlobalZIndex(85))).with_children(|root| {
        for shade in shades(place.frame, window) {
            root.spawn((boxed(shade), BackgroundColor(SHADE)));
        }
        if let Some(frame) = place.frame {
            let slicer = TextureSlicer { border: BorderRect::all(32.0), ..default() };
            let picture = ImageNode {
                image_mode: NodeImageMode::Sliced(slicer),
                ..ImageNode::new(server.load("ui/callout_frame.png")).with_color(EVOLY)
            };
            root.spawn((boxed(frame), picture));
        }
        if let Some(centre) = place.pointer {
            let node = boxed(Rect::from_center_size(centre, POINTER));
            let picture = ImageNode::new(server.load("ui/callout_pointer.png")).with_color(SHELL);
            let turned = UiTransform::from_rotation(Rot2::degrees(turn(place.side)));
            root.spawn((node, picture, turned));
        }
        let bubble = Node {
            position_type: PositionType::Absolute,
            left: Val::Px(place.left),
            top: place.top.map_or(Val::Auto, Val::Px),
            bottom: place.bottom.map_or(Val::Auto, Val::Px),
            width: Val::Px(BUBBLE),
            padding: UiRect::axes(Val::Px(20.0), Val::Px(18.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(10.0),
            border_radius: rounded(16.0),
            ..default()
        };
        root.spawn((bubble, BackgroundColor(SHELL))).with_children(|bubble| {
            bubble.spawn(words(&callout.title, fonts.display(19.0), INK));
            bubble.spawn(words(&callout.text, fonts.text(15.0), INK));
            let foot = Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            };
            bubble.spawn(foot).with_children(|foot| {
                let count = callout.count.as_deref().unwrap_or_default();
                foot.spawn(words(count, fonts.text(13.0), INK));
                let button = Node {
                    min_height: Val::Px(44.0),
                    padding: UiRect::horizontal(Val::Px(20.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: rounded(10.0),
                    ..default()
                };
                let click = Clickable::new(UiAction::CalloutNext, INK, INK_BRIGHT);
                foot.spawn((click, button, BackgroundColor(INK))).with_children(|button| {
                    button.spawn(words(&callout.button, fonts.display(15.0), SHELL));
                });
            });
        });
    });
}

/// The window and the camera that shows the habitat in it.
type Sight<'w, 's> = (
    Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera2d>>,
);
/// What a callout can point at in the interface, and the callout on screen.
type Drawn<'w, 's> = (
    Query<'w, 's, (&'static Explained, &'static ComputedNode, &'static UiGlobalTransform)>,
    Query<'w, 's, Entity, With<CalloutRoot>>,
);

/// Draws the callout of the tour being told, and takes it away when the tour is over.
pub(crate) fn draw(
    mut commands: Commands,
    shell: Res<Shell>,
    lab: Option<Res<Lab>>,
    (fonts, server, scale): (Res<Fonts>, Res<AssetServer>, Res<UiScale>),
    (windows, cameras): Sight,
    (marks, roots): Drawn,
    mut drawn: Local<Option<(Callout, Place)>>,
) {
    let wanted = windows.single().ok().and_then(|window| {
        let callout = (shell.screen == Screen::Lab).then(|| shell.callout()).flatten()?;
        let shrink = scale.0.recip();
        let size = scaled(Vec2::new(window.width(), window.height()), shrink);
        let on_stage = lab.as_ref().and_then(|lab| {
            let (from, to) = habitat_part(callout.target, lab.experiment().habitat())?;
            let (camera, at) = cameras.single().ok()?;
            let seen = |point: Point| {
                let (x, y) = to_world(point);
                camera.world_to_viewport(at, Vec3::new(x, y, 0.0)).ok()
            };
            Some(Rect::from_corners(scaled(seen(from)?, shrink), scaled(seen(to)?, shrink)))
        });
        let on_panels = marks
            .iter()
            .filter(|(mark, ..)| mark.0 == callout.target)
            .map(|(_, node, at)| {
                let factor = node.inverse_scale_factor();
                Rect::from_center_size(scaled(at.translation, factor), scaled(node.size(), factor))
            })
            .reduce(|all, one| all.union(one));
        let place = place(on_stage.or(on_panels), size);
        Some((callout, place, size))
    });
    let (state, size) = match wanted {
        Some((callout, place, size)) => (Some((callout, place)), size),
        None => (None, Vec2::ZERO),
    };
    if *drawn == state {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    if let Some((callout, place)) = &state {
        spawn(&mut commands, (&fonts, &server), callout, place, size);
    }
    *drawn = state;
}
