//! Bevy plugins. Systems stay thin: they move data between ECS and the pure
//! modules (`lab`, `shell`, `texts`, `session`), which carry the unit tests.

pub(crate) mod art;
pub(crate) mod ask;
pub(crate) mod awards;
pub(crate) mod backdrop;
pub(crate) mod bars;
pub(crate) mod bubble;
pub(crate) mod callout;
pub(crate) mod cards;
pub(crate) mod chart;
pub(crate) mod controls;
pub(crate) mod creator;
pub(crate) mod dialog;
pub(crate) mod display;
pub(crate) mod dropping;
pub(crate) mod dropscene;
pub(crate) mod effects;
pub(crate) mod extinct;
pub(crate) mod field;
pub(crate) mod form;
pub(crate) mod hit;
pub(crate) mod hud;
pub(crate) mod icon;
pub(crate) mod icons;
pub(crate) mod keep;
pub(crate) mod looks;
mod market;
pub(crate) mod menu;
pub(crate) mod music;
pub(crate) mod opening;
pub(crate) mod overlay;
pub(crate) mod paused;
pub(crate) mod playback;
pub(crate) mod pointer;
pub(crate) mod press;
pub(crate) mod rail;
pub(crate) mod screens;
pub(crate) mod screenshot;
pub(crate) mod scroll;
pub(crate) mod selection;
pub(crate) mod shelf;
pub(crate) mod sidepanel;
pub(crate) mod stage;
pub(crate) mod stepper;
pub(crate) mod theme;
pub(crate) mod toast;
pub(crate) mod tooltip;
pub(crate) mod tuned;
pub(crate) mod tuning;
pub(crate) mod view;
pub(crate) mod widgets;
pub(crate) mod workbench;

use bevy::prelude::*;
use domain_experiment::TICKS_PER_SECOND;

/// Wires every system of the windowed game in the order one frame needs:
/// read the pointer, turn input into actions, carry out their effects, then draw.
pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        // What no panel and no habitat covers is the deepest ground of the design.
        .insert_resource(ClearColor(theme::ABYSS))
        .init_resource::<toast::Toasts>()
        .init_resource::<market::Parting>()
        .init_resource::<dropping::Dropping>()
        .init_resource::<awards::Unpaused>()
        .init_resource::<scroll::GeneScroll>()
        .init_resource::<scroll::PageScroll>()
        .add_systems(
            Startup,
            (
                (art::load, view::spawn_ring).chain(),
                view::setup,
                (
                    theme::load,
                    (bars::setup, sidepanel::setup, ask::setup, tooltip::setup, toast::setup),
                )
                    .chain(),
            ),
        )
        .add_systems(
            FixedUpdate,
            playback::advance.run_if(playback::playing).run_if(callout::quiet),
        )
        .add_systems(
            Update,
            (
                (theme::scale, theme::follow_language, display::apply, display::follow).chain(),
                icon::set,
                pointer::track,
                (
                    press::stage,
                    menu::clicks,
                    (press::press, controls::drag).chain().run_if(callout::quiet),
                )
                    .chain(),
                menu::keys,
                creator::input,
                (playback::controls, selection::select, selection::trace)
                    .chain()
                    .run_if(playback::playing)
                    .run_if(callout::quiet),
                (
                    callout::begin.run_if(playback::playing),
                    extinct::ask.run_if(playback::playing),
                    extinct::history,
                    playback::fast_forward,
                )
                    .chain(),
                (dropping::watch, effects::perform, market::trade, dropping::stage).chain(),
                (awards::clock, awards::record).chain(),
                (toast::show, toast::badge, field::blink, tuning::forget),
                (overlay::show, overlay::play).chain(),
                menu::render,
                tooltip::follow,
                view::frame,
                view::draw_stage,
                backdrop::drift,
                view::sync,
                selection::mark_selected,
                (
                    hud::refresh,
                    hud::gauges,
                    chart::chart,
                    sidepanel::draw,
                    scroll::wheel,
                    ask::show,
                    callout::draw,
                ),
            )
                .chain(),
        )
        .init_resource::<music::Cues>()
        .add_systems(Startup, (music::load, awards::greet))
        .add_systems(Update, (music::play, music::sound));
}
