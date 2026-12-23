//! The look of the window as data: the colours, type and sizes of `docs/design/tokens.json`,
//! the two font families, and the scale that keeps every screen in proportion.
//!
//! Colour carries meaning: [`EVOLY`] is "alive now" (the primary button, the current
//! tool), [`KELP`] survival, [`SPAWN`] birth, [`EMBER`] loss. Nothing else uses them.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use bevy::prelude::*;
use bevy::text::FontSource;
use bevy::window::PrimaryWindow;

use super::hud;
use crate::shell::Shell;

/// Deepest ground: the window behind pages, wells, tracks.
pub(crate) const ABYSS: Color = Color::srgb_u8(0x0b, 0x22, 0x29);
/// Ground of the habitat and of full-screen overlays.
pub(crate) const WATER: Color = Color::srgb_u8(0x12, 0x38, 0x40);
/// Panels: sidebar, dialogs, cards.
pub(crate) const HULL: Color = Color::srgb_u8(0x18, 0x47, 0x50);
/// Secondary buttons and hovered rows.
pub(crate) const LIFT: Color = Color::srgb_u8(0x23, 0x60, 0x6a);
/// Borders of empty slots and inputs.
pub(crate) const EDGE: Color = Color::srgb_u8(0x5f, 0xa3, 0xaa);
/// Main text and icons on every dark surface; the tooltip's background.
pub(crate) const SHELL: Color = Color::srgb_u8(0xf3, 0xf1, 0xe2);
/// Secondary text.
pub(crate) const MIST: Color = Color::srgb_u8(0xb4, 0xcd, 0xca);
/// Text and icons on `EVOLY`, `EMBER` and `SHELL`.
pub(crate) const INK: Color = Color::srgb_u8(0x2b, 0x17, 0x03);
/// Alive now: the Evolies and whatever is active.
pub(crate) const EVOLY: Color = Color::srgb_u8(0xff, 0xc2, 0x4d);
/// `EVOLY` under the pointer.
pub(crate) const EVOLY_BRIGHT: Color = Color::srgb_u8(0xff, 0xd2, 0x7a);
/// Survival.
pub(crate) const KELP: Color = Color::srgb_u8(0x7f, 0xe0, 0xa0);
/// Loss.
pub(crate) const EMBER: Color = Color::srgb_u8(0xff, 0x8a, 0x70);
/// `EMBER` under the pointer.
pub(crate) const EMBER_BRIGHT: Color = Color::srgb_u8(0xff, 0xa8, 0x94);
/// What lies behind a dialog, dimmed.
pub(crate) const VEIL: Color = Color::srgba(0.031, 0.102, 0.122, 0.8);

/// Corner radius of buttons and steppers.
pub(crate) const RADIUS_CONTROL: f32 = 10.0;
/// Corner radius of cards, hints and dialogs.
pub(crate) const RADIUS_CARD: f32 = 14.0;
/// Corner radius of large panels.
pub(crate) const RADIUS_PANEL: f32 = 18.0;

/// The window size every screen is drawn for; larger and smaller windows scale it.
pub(crate) const DESIGN_WIDTH: f32 = 1280.0;
pub(crate) const DESIGN_HEIGHT: f32 = 720.0;

/// The two families of the design: Fredoka for titles, buttons and counters, Atkinson
/// Hyperlegible Next for everything read closely. Neither has arrow characters: a
/// direction is drawn as a picture (`sidepanel::arrow_picture`), never written.
#[derive(Debug, Resource)]
pub(crate) struct Fonts {
    display: Handle<Font>,
    medium: Handle<Font>,
    text: Handle<Font>,
    strong: Handle<Font>,
}

fn sized(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont { font: FontSource::Handle(font.clone()), ..TextFont::from_font_size(size) }
}

impl Fonts {
    /// Titles, counters and the one main action.
    pub(crate) fn display(&self, size: f32) -> TextFont {
        sized(&self.display, size)
    }

    /// Buttons and menu entries.
    pub(crate) fn medium(&self, size: f32) -> TextFont {
        sized(&self.medium, size)
    }

    /// Everything read closely.
    pub(crate) fn text(&self, size: f32) -> TextFont {
        sized(&self.text, size)
    }

    /// Values and emphasis within running text.
    pub(crate) fn strong(&self, size: f32) -> TextFont {
        sized(&self.strong, size)
    }
}

pub(crate) fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        display: server.load("fonts/Fredoka-SemiBold.ttf"),
        medium: server.load("fonts/Fredoka-Medium.ttf"),
        text: server.load("fonts/AtkinsonHyperlegibleNext-Regular.ttf"),
        strong: server.load("fonts/AtkinsonHyperlegibleNext-Bold.ttf"),
    });
}

/// The pictures of `assets/icons`: white, 24 px, tinted by whoever shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    Back,
    Barrier,
    Check,
    Erase,
    Impediment,
    Language,
    Move,
    Nursery,
    Open,
    Play,
    Plus,
    Minus,
    Quit,
    Refuge,
    Reset,
    Save,
    Trophy,
    Undo,
    Menu,
    Settings,
    Info,
    Next,
    Pause,
    Close,
    Until,
    Sound,
    Muted,
}

impl Icon {
    /// Where the picture is, below `assets/`.
    pub(crate) const fn path(self) -> &'static str {
        match self {
            Self::Back => "icons/back.png",
            Self::Barrier => "icons/barrier.png",
            Self::Check => "icons/check.png",
            Self::Erase => "icons/erase.png",
            Self::Impediment => "icons/impediment.png",
            Self::Language => "icons/language.png",
            Self::Move => "icons/move.png",
            Self::Nursery => "icons/nursery.png",
            Self::Open => "icons/open.png",
            Self::Play => "icons/play.png",
            Self::Plus => "icons/plus.png",
            Self::Minus => "icons/minus.png",
            Self::Quit => "icons/quit.png",
            Self::Refuge => "icons/refuge.png",
            Self::Reset => "icons/reset.png",
            Self::Save => "icons/save.png",
            Self::Trophy => "icons/trophy.png",
            Self::Undo => "icons/undo.png",
            Self::Menu => "icons/menu.png",
            Self::Settings => "icons/settings.png",
            Self::Info => "icons/info.png",
            Self::Next => "icons/next.png",
            Self::Pause => "icons/pause.png",
            Self::Close => "icons/close.png",
            Self::Until => "icons/until.png",
            Self::Sound => "icons/sound.png",
            Self::Muted => "icons/muted.png",
        }
    }
}

/// How much larger than designed everything is drawn in a `width` x `height` window:
/// the whole design must fit, so the tighter direction decides.
pub(crate) fn scale_for(width: f32, height: f32) -> f32 {
    if width <= 0.0 || height <= 0.0 {
        return 1.0;
    }
    (width / DESIGN_WIDTH).min(height / DESIGN_HEIGHT)
}

/// The share of the fitting size the player asked for. A menu fills the window at 100%
/// and would not fit any larger: only the panels around a habitat (`roomy`) grow
/// beyond that, because the habitat takes whatever they leave.
pub(crate) fn chosen_scale(percent: u8, roomy: bool) -> f32 {
    let percent = if roomy { percent } else { percent.min(100) };
    f32::from(percent) / 100.0
}

/// Keeps the interface in proportion to the window and to the chosen scale.
pub(crate) fn scale(
    windows: Query<&Window, With<PrimaryWindow>>,
    shell: Res<Shell>,
    mut ui: ResMut<UiScale>,
) {
    let Ok(window) = windows.single() else { return };
    let roomy = hud::on_run(shell.screen);
    let wanted =
        scale_for(window.width(), window.height()) * chosen_scale(shell.settings.ui_scale, roomy);
    if (ui.0 - wanted).abs() > 0.001 {
        ui.0 = wanted;
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn the_interface_scales_with_the_tighter_side_of_the_window() {
        assert!((scale_for(1280.0, 720.0) - 1.0).abs() < 1e-6, "the designed size");
        assert!((scale_for(1600.0, 900.0) - 1.25).abs() < 1e-6, "the default window");
        assert!((scale_for(2560.0, 720.0) - 1.0).abs() < 1e-6, "a wide window: the height decides");
        assert!((scale_for(640.0, 720.0) - 0.5).abs() < 1e-6, "a narrow one: the width decides");
        assert!((scale_for(0.0, 0.0) - 1.0).abs() < 1e-6, "a window without a size");
    }

    #[test]
    fn the_chosen_scale_shrinks_everything_but_enlarges_only_the_run_screen() {
        assert!((chosen_scale(100, false) - 1.0).abs() < 1e-6, "as designed");
        assert!((chosen_scale(70, false) - 0.7).abs() < 1e-6, "menus can be made smaller");
        assert!((chosen_scale(70, true) - 0.7).abs() < 1e-6, "and so can the panels of a run");
        assert!((chosen_scale(120, true) - 1.2).abs() < 1e-6, "those can grow too");
        assert!((chosen_scale(120, false) - 1.0).abs() < 1e-6, "a menu would not fit: it stays");
    }

    #[test]
    fn every_icon_and_font_exists_in_the_assets_folder() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let icons = [
            Icon::Back,
            Icon::Barrier,
            Icon::Check,
            Icon::Erase,
            Icon::Impediment,
            Icon::Language,
            Icon::Move,
            Icon::Nursery,
            Icon::Open,
            Icon::Play,
            Icon::Plus,
            Icon::Minus,
            Icon::Quit,
            Icon::Refuge,
            Icon::Reset,
            Icon::Save,
            Icon::Trophy,
            Icon::Undo,
            Icon::Menu,
            Icon::Settings,
            Icon::Info,
            Icon::Next,
            Icon::Pause,
            Icon::Close,
            Icon::Until,
            Icon::Sound,
            Icon::Muted,
        ];
        for icon in icons {
            assert!(assets.join(icon.path()).is_file(), "{icon:?} has no picture: {}", icon.path());
        }
        for font in [
            "fonts/Fredoka-SemiBold.ttf",
            "fonts/Fredoka-Medium.ttf",
            "fonts/AtkinsonHyperlegibleNext-Regular.ttf",
            "fonts/AtkinsonHyperlegibleNext-Bold.ttf",
        ] {
            assert!(assets.join(font).is_file(), "the font {font} is missing");
        }
    }
}
