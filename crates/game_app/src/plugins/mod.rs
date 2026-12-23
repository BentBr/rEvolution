//! Bevy plugins. Systems stay thin: they move data between ECS and the pure
//! modules (`lab`, `shell`, `texts`, `session`), which carry the unit tests.

pub(crate) mod art;
pub(crate) mod awards;
pub(crate) mod backdrop;
pub(crate) mod cards;
pub(crate) mod creator;
pub(crate) mod effects;
pub(crate) mod hud;
pub(crate) mod menu;
pub(crate) mod opening;
pub(crate) mod playback;
pub(crate) mod pointer;
pub(crate) mod screens;
pub(crate) mod screenshot;
pub(crate) mod stage;
pub(crate) mod theme;
pub(crate) mod toast;
pub(crate) mod tooltip;
pub(crate) mod view;
pub(crate) mod widgets;

use bevy::prelude::*;
use bevy::text::{FontSource, GenericFontFamily};
use domain_experiment::TICKS_PER_SECOND;

/// The font of every text: the system's monospace font. Bevy's built-in font
/// covers ASCII only, and the German texts need umlauts.
pub(crate) fn font(size: f32) -> TextFont {
    TextFont {
        font: FontSource::Generic(GenericFontFamily::Monospace),
        ..TextFont::from_font_size(size)
    }
}

/// Wires every system of the windowed game in the order one frame needs:
/// read the pointer, turn input into actions, carry out their effects, then draw.
pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        // What no panel and no habitat covers is the deepest ground of the design.
        .insert_resource(ClearColor(theme::ABYSS))
        .init_resource::<toast::Toasts>()
        .add_systems(
            Startup,
            (
                (art::load, view::spawn_ring).chain(),
                view::setup,
                (theme::load, (hud::setup, tooltip::setup, toast::setup)).chain(),
            ),
        )
        .add_systems(FixedUpdate, playback::advance.run_if(playback::playing))
        .add_systems(
            Update,
            (
                theme::scale,
                pointer::track,
                menu::clicks,
                menu::keys,
                creator::input,
                (playback::controls, view::select, view::trace).chain().run_if(playback::playing),
                playback::fast_forward,
                effects::perform,
                awards::record,
                toast::show,
                toast::badge,
                menu::render,
                tooltip::follow,
                view::frame,
                view::draw_stage,
                backdrop::drift,
                view::sync,
                view::mark_selected,
                hud::refresh,
                hud::chart,
            )
                .chain(),
        );
}
