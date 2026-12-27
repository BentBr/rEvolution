//! What the habitat view shows, as plain rectangles: the stage of each screen, small
//! pictures of a habitat, and how the camera frames the habitat between the panels.

use bevy::prelude::*;
use domain_habitat::{Habitat, HabitatId, PieceKind, STANDARD_HEIGHT, STANDARD_WIDTH};
use domain_math::{Rect as Area, Vec2 as Point};
use infra_persistence::Palette;

use super::art::Surface;
use super::theme::ABYSS;
use crate::lab::Lab;
use crate::shell::{Screen, Shell};

/// What a rectangle of the stage is, which decides its colour and depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    Ground,
    Impediment,
    /// An impediment that kills: drawn like one, but dark.
    TarPit,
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
            Self::TarPit => Color::srgb(0.118, 0.090, 0.106),
            Self::Nursery => Color::srgb(0.220, 0.271, 0.549),
            Self::Refuge => Color::srgb(0.141, 0.416, 0.282),
            Self::Barrier => Color::srgb(0.486, 0.541, 0.549),
            Self::Preview => Color::srgba(1.0, 1.0, 1.0, 0.35),
        }
    }

    pub(crate) const fn depth(self) -> f32 {
        match self {
            Self::Ground => -6.0,
            Self::Impediment => -5.0,
            Self::TarPit => -4.5,
            Self::Nursery => -4.0,
            Self::Refuge => -3.0,
            Self::Barrier => -2.0,
            Self::Preview => -1.0,
        }
    }

    /// The picture this layer is drawn with; the others are plain colours.
    pub(crate) const fn surface(self) -> Option<Surface> {
        match self {
            Self::Nursery => Some(Surface::Nursery),
            Self::Refuge => Some(Surface::Refuge),
            Self::Barrier => Some(Surface::Barrier),
            Self::Impediment => Some(Surface::Impediment),
            Self::TarPit => Some(Surface::TarPit),
            Self::Ground | Self::Preview => None,
        }
    }

    /// The repeating picture of this layer below `assets/`, for small pictures in menus.
    pub(crate) const fn tile(self) -> Option<&'static str> {
        match self {
            Self::Ground => Some("habitat/ground.png"),
            Self::Impediment => Some("habitat/impediment_tile.png"),
            Self::TarPit => Some("habitat/tar_pit_tile.png"),
            Self::Nursery => Some("habitat/nursery_tile.png"),
            Self::Refuge => Some("habitat/refuge_tile.png"),
            Self::Barrier => Some("habitat/barrier_tile.png"),
            Self::Preview => None,
        }
    }

    pub(crate) const fn of(kind: PieceKind) -> Self {
        match kind {
            PieceKind::Nursery => Self::Nursery,
            PieceKind::Refuge => Self::Refuge,
            PieceKind::Barrier => Self::Barrier,
            PieceKind::Impediment => Self::Impediment,
            PieceKind::TarPit => Self::TarPit,
        }
    }
}

/// The colours of a habitat's picture for others: those of the layers, as bytes.
pub(crate) fn palette() -> Palette {
    let bytes = |color: Color| {
        let [red, green, blue, _] = color.to_srgba().to_u8_array();
        [red, green, blue]
    };
    Palette {
        around: bytes(ABYSS),
        ground: bytes(Layer::Ground.color()),
        impediment: bytes(Layer::Impediment.color()),
        tar_pit: bytes(Layer::TarPit.color()),
        nursery: bytes(Layer::Nursery.color()),
        refuge: bytes(Layer::Refuge.color()),
        barrier: bytes(Layer::Barrier.color()),
    }
}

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
    stage.extend(habitat.tar_pits().iter().map(|area| (Layer::TarPit, *area)));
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
        Screen::Lab | Screen::Pause | Screen::SaveDialog | Screen::Extinct => {
            lab.map_or_else(Vec::new, |lab| habitat_stage(lab.experiment().habitat()))
        }
        // The pool behind the main menu: the plainest habitat there is.
        Screen::MainMenu => habitat_stage(&HabitatId::OpenPlain.build()),
        Screen::Setup
        | Screen::Load
        | Screen::HabitatPicker
        | Screen::FoundersPicker
        | Screen::HabitatChange
        | Screen::Retune
        | Screen::Refound
        | Screen::Achievements
        | Screen::AchievementsReset
        | Screen::Settings
        | Screen::Credits
        | Screen::ExperimentSettings => Vec::new(),
    }
}

/// How much of the window panels cover on each side, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Insets {
    pub(crate) top: f32,
    pub(crate) right: f32,
    pub(crate) bottom: f32,
    pub(crate) left: f32,
}

/// How the camera looks at the habitat: the world size that must be visible, and where
/// the camera stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Framing {
    pub(crate) min_width: f32,
    pub(crate) min_height: f32,
    pub(crate) x: f32,
    pub(crate) y: f32,
}

/// Two opposite insets, cut down together so that they leave at least half of `length`.
fn capped(first: f32, second: f32, length: f32) -> (f32, f32) {
    let covered = first + second;
    if covered <= length / 2.0 || covered <= 0.0 {
        return (first, second);
    }
    let share = length / 2.0 / covered;
    (first * share, second * share)
}

/// Frames the whole habitat into what `insets` leave free of a `width` x `height` window.
pub(crate) fn framing(width: f32, height: f32, insets: Insets) -> Framing {
    let whole = Framing { min_width: STANDARD_WIDTH, min_height: STANDARD_HEIGHT, x: 0.0, y: 0.0 };
    if width <= 0.0 || height <= 0.0 {
        return whole;
    }
    let (top, bottom) = capped(insets.top, insets.bottom, height);
    let (left, right) = capped(insets.left, insets.right, width);
    // Pixels per habitat unit: the tighter of the two directions decides.
    let scale =
        ((width - left - right) / STANDARD_WIDTH).min((height - top - bottom) / STANDARD_HEIGHT);
    Framing {
        min_width: width / scale,
        min_height: height / scale,
        x: (right - left) / 2.0 / scale,
        y: (top - bottom) / 2.0 / scale,
    }
}

/// The height of the creator's bar: the tallest one measured, or `before` while the bar
/// is being redrawn and has no size yet - otherwise the habitat would jump for a frame.
pub(crate) fn bar_height(before: f32, measured: impl Iterator<Item = f32>) -> f32 {
    let tallest = measured.fold(0.0, f32::max);
    if tallest > 0.0 { tallest } else { before }
}

#[cfg(test)]
mod tests {
    use domain_experiment::ExperimentConfig;
    use domain_habitat::HabitatId;
    use domain_i18n::Locale;

    use super::*;

    fn shell(screen: Screen) -> Shell {
        let mut shell = Shell::unlocked(Locale::En, &ExperimentConfig::default());
        shell.screen = screen;
        shell
    }

    fn layers(stage: &[(Layer, Area)]) -> Vec<Layer> {
        stage.iter().map(|(layer, _)| *layer).collect()
    }

    #[test]
    fn the_creator_bar_keeps_its_height_while_it_is_redrawn() {
        assert!((bar_height(0.0, [130.0, 90.0].into_iter()) - 130.0).abs() < 0.01, "the tallest");
        // Choosing a tool redraws the bar: for a frame it has no size, or does not exist.
        assert!((bar_height(130.0, [0.0].into_iter()) - 130.0).abs() < 0.01, "not laid out yet");
        assert!((bar_height(130.0, std::iter::empty()) - 130.0).abs() < 0.01, "not there yet");
        assert!((bar_height(130.0, [150.0].into_iter()) - 150.0).abs() < 0.01, "a new height");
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

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 0.01
    }

    #[test]
    fn the_camera_frames_the_habitat_below_a_bar() {
        let whole = framing(1600.0, 900.0, Insets::default());
        assert_eq!(
            whole,
            Framing { min_width: 1600.0, min_height: 900.0, x: 0.0, y: 0.0 },
            "no panel: the habitat is centred"
        );
        let below = framing(1600.0, 900.0, Insets { top: 180.0, ..Insets::default() });
        assert!(close(below.min_height, 1125.0), "a fifth is covered, so more is shown: {below:?}");
        // The bar covers the top fifth of what is visible; its lower edge is the habitat's north edge.
        let bar_bottom = below.y + below.min_height / 2.0 - below.min_height / 5.0;
        assert!(close(bar_bottom, 450.0), "the habitat ends where the bar ends: {bar_bottom}");
        assert!(close(below.x, 0.0), "and stays centred west to east: {below:?}");
        let narrow = framing(800.0, 900.0, Insets { top: 90.0, ..Insets::default() });
        assert!(close(narrow.min_height, 1800.0), "a narrow window shows 1800 units: {narrow:?}");
        assert!(close(narrow.y, 90.0), "a tenth of them under the bar: {narrow:?}");
        assert_eq!(
            framing(0.0, 0.0, Insets { top: 50.0, ..Insets::default() }),
            whole,
            "a window without a size is left alone"
        );
        let capped = framing(1600.0, 900.0, Insets { top: 5000.0, ..Insets::default() });
        assert!(close(capped.min_height, 1800.0), "panels never take more than half: {capped:?}");
    }

    #[test]
    fn the_camera_frames_the_habitat_between_panels_on_every_side() {
        let insets = Insets { top: 100.0, right: 400.0, bottom: 200.0, left: 0.0 };
        let framed = framing(1600.0, 900.0, insets);
        // 1200 x 600 pixels are free: the habitat fits at 2/3 pixel per unit (600 / 900).
        let scale = 1600.0 / framed.min_width;
        assert!(close(scale, 2.0 / 3.0), "the tighter side decides: {framed:?}");
        assert!(close(900.0 / framed.min_height, scale), "the same scale both ways: {framed:?}");
        // The habitat centre (the world origin) lands in the middle of the free area.
        let centre_x = (-framed.x).mul_add(scale, 800.0);
        let centre_y = framed.y.mul_add(scale, 450.0);
        assert!(close(centre_x, 600.0), "half of the 1200 free pixels: {centre_x}");
        assert!(close(centre_y, 400.0), "100 below the top bar plus half of 600: {centre_y}");
    }

    #[test]
    fn pages_show_no_habitat_and_the_main_menu_shows_the_open_plain() {
        let lab = Lab::new(1, ExperimentConfig::default());
        let pages =
            [Screen::Setup, Screen::Load, Screen::Achievements, Screen::Settings, Screen::Credits];
        for screen in pages {
            assert!(stage(&shell(screen), Some(&lab)).is_empty(), "{screen:?} is a plain page");
        }
        assert_eq!(
            stage(&shell(Screen::MainMenu), Some(&lab)),
            habitat_stage(&HabitatId::OpenPlain.build()),
            "the main menu lies over a pool: the open plain, whatever experiment is loaded"
        );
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
            Layer::TarPit,
            Layer::Nursery,
            Layer::Refuge,
            Layer::Barrier,
            Layer::Preview,
        ];
        assert!(order.windows(2).all(|pair| pair[0].depth() < pair[1].depth()), "back to front");
        assert!(
            Layer::Preview.depth() < super::super::view::Z_EVOLY,
            "Evolies are drawn above everything"
        );
        assert_eq!(
            Layer::of(PieceKind::Impediment),
            Layer::Impediment,
            "pieces map to their layer"
        );
    }

    #[test]
    fn a_tar_pit_is_drawn_above_the_impediments_with_its_own_picture() {
        let pit = Area::new(Point::new(600.0, 100.0), Point::new(700.0, 800.0));
        let habitat = HabitatId::TheMire.build().with_tar_pits(vec![pit]);
        assert_eq!(
            habitat_stage(&habitat),
            [
                (Layer::Ground, habitat.bounds()),
                (Layer::Impediment, habitat.impediments()[0]),
                (Layer::TarPit, pit),
                (Layer::Nursery, habitat.nursery()),
                (Layer::Refuge, habitat.refuge()),
            ],
            "ground, bog, tar, zones"
        );
        assert_eq!(Layer::of(PieceKind::TarPit), Layer::TarPit, "the piece maps to its layer");
        assert_eq!(Layer::TarPit.tile(), Some("habitat/tar_pit_tile.png"), "a picture of its own");
        assert_ne!(Layer::TarPit.tile(), Layer::Impediment.tile(), "not the impediment's");
        assert_eq!(Layer::TarPit.surface(), Some(Surface::TarPit), "and a frame of its own");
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
