//! The look of the habitat and its Evolies: which picture, which frame, which way it faces.
//!
//! Every sprite in `assets/` faces east. Rotation is counter-clockwise from east in the
//! world (`+y` is north) and clockwise in the UI (`+y` is down).

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy system parameters (Res, Query, ...) are taken by value by design"
)]

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::sprite::{BorderRect, TextureSlicer};
use domain_math::Vec2 as Point;

use super::form::{
    Build, FORMS, MOST_SPOTS, STATE_SLAIN, STATE_TAR, STATES, form, form_folder, mark_color, spots,
};

/// Edge length of one cell in the Evoly sheets, in pixels.
const CELL: u32 = 128;
/// Frames per row in the swimming and sheltered sheets.
const FRAMES: usize = 8;
/// Frames in the hatching sheet.
const HATCH_FRAMES: u32 = 6;
/// Simulation ticks each hatching frame is shown for.
const HATCH_TICKS: u32 = 3;
/// How large a cell is drawn, in habitat units. The body fills about 40 % of it.
pub(crate) const EVOLY_SIZE: f32 = 66.0;
/// Below this net thrust an Evoly rests and keeps facing where it faced.
const REST: f32 = 0.1;
/// The habitat pictures have two pixels per habitat unit.
const UNITS_PER_PIXEL: f32 = 0.5;

/// What an Evoly is shown doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pose {
    Hatching { tick: u32 },
    Swimming,
    Sheltered,
}

impl Pose {
    /// The pose of an Evoly `tick` ticks into its life.
    pub(crate) const fn at(tick: u32, sheltered: bool) -> Self {
        if sheltered {
            Self::Sheltered
        } else if tick < HATCH_FRAMES * HATCH_TICKS {
            Self::Hatching { tick }
        } else {
            Self::Swimming
        }
    }
}

/// A habitat piece that has a picture of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Surface {
    Nursery,
    Refuge,
    Barrier,
    Impediment,
    TarPit,
}

/// The sheets of one form.
#[derive(Debug)]
struct Form {
    swim: Handle<Image>,
    sheltered: Handle<Image>,
    hatch: Handle<Image>,
    states: Handle<Image>,
}

#[derive(Debug)]
struct Texture {
    tile: Handle<Image>,
    frame: Handle<Image>,
}

/// Every picture the habitat view needs, loaded once at start.
#[derive(Debug, Resource)]
pub(crate) struct Art {
    /// One entry per form, the first form first.
    forms: Vec<Form>,
    marks: Handle<Image>,
    adult: Handle<TextureAtlasLayout>,
    egg: Handle<TextureAtlasLayout>,
    ailing: Handle<TextureAtlasLayout>,
    spotted: Handle<TextureAtlasLayout>,
    ground: Handle<Image>,
    nursery: Texture,
    refuge: Texture,
    barrier: Texture,
    impediment: Texture,
    tar_pit: Texture,
    pub(crate) ring: Handle<Image>,
}

pub(crate) fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture = |name: &str| Texture {
        tile: server.load(format!("habitat/{name}_tile.png")),
        frame: server.load(format!("habitat/{name}_frame.png")),
    };
    let grid = |columns, rows| {
        TextureAtlasLayout::from_grid(UVec2::splat(CELL), columns, rows, None, None)
    };
    commands.insert_resource(Art {
        forms: (1..=FORMS)
            .map(|form| {
                let sheet = |name: &str| server.load(format!("{}/{name}.png", form_folder(form)));
                Form {
                    swim: sheet("swim"),
                    sheltered: sheet("sheltered"),
                    hatch: sheet("hatch"),
                    states: sheet("states"),
                }
            })
            .collect(),
        marks: server.load("evoly/marks.png"),
        adult: layouts.add(grid(8, 3)),
        egg: layouts.add(grid(HATCH_FRAMES, 1)),
        ailing: layouts.add(grid(STATES, 3)),
        spotted: layouts.add(grid(9, 3)),
        ground: server.load("habitat/ground.png"),
        nursery: texture("nursery"),
        refuge: texture("refuge"),
        barrier: texture("barrier"),
        impediment: texture("impediment"),
        tar_pit: texture("tar_pit"),
        ring: server.load("evoly/select_ring.png"),
    });
}

/// How far apart in depth two Evolies are drawn.
const DEPTH_STEP: f32 = 0.0009;
/// After this many Evolies the depths start over: all of them stay within one unit.
const DEPTH_SLOTS: u16 = 1_000;

/// The depth of the Evoly with this index, from `base` up to less than one unit above.
///
/// Every Evoly needs a depth of its own: two overlapping sprites at the same depth are
/// drawn in an order that changes from frame to frame, which flickers.
pub(crate) fn depth(base: f32, index: usize) -> f32 {
    let slot =
        index.checked_rem(usize::from(DEPTH_SLOTS)).and_then(|slot| u16::try_from(slot).ok());
    let slot = slot.unwrap_or(0);
    f32::from(slot).mul_add(DEPTH_STEP, base)
}

/// The direction `thrust` points in, in radians counter-clockwise from east.
/// `None` while resting: there is no direction to face.
pub(crate) fn facing(thrust: Point) -> Option<f32> {
    let strength = thrust.x.hypot(thrust.y);
    (strength >= REST).then(|| thrust.y.atan2(thrust.x))
}

/// Turns from `current` towards `wanted` the short way round, by at most `most` radians.
pub(crate) fn turned(current: f32, wanted: f32, most: f32) -> f32 {
    let gap = (wanted - current + PI).rem_euclid(TAU) - PI;
    current + gap.clamp(-most, most)
}

/// The sheet row for a body build: slim, medium or stout.
fn build_row(vitality: f32) -> usize {
    if vitality < 0.34 {
        0
    } else if vitality < 0.67 {
        1
    } else {
        2
    }
}

/// The frame to show after `millis`; `offset` keeps a crowd from moving in step.
fn frame(millis: u128, millis_per_frame: u128, offset: usize) -> usize {
    let shown = millis.checked_div(millis_per_frame).unwrap_or(0);
    let count = u128::try_from(FRAMES).unwrap_or(1);
    let step = usize::try_from(shown.checked_rem(count).unwrap_or(0)).unwrap_or(0);
    step.saturating_add(offset).checked_rem(FRAMES).unwrap_or(0)
}

impl Art {
    fn sheets(&self, genes: usize) -> Option<&Form> {
        self.forms.get(form(genes).saturating_sub(1)).or_else(|| self.forms.first())
    }

    /// The picture and cell for a dead Evoly: slain, or stuck in the tar.
    pub(crate) fn dead(
        &self,
        (genes, vitality): Build,
        slain: bool,
    ) -> (Handle<Image>, TextureAtlas) {
        let state = if slain { STATE_SLAIN } else { STATE_TAR };
        let index = build_row(vitality).saturating_mul(5).saturating_add(state);
        let image = self.sheets(genes).map_or_default(|form| form.states.clone());
        (image, TextureAtlas { layout: self.ailing.clone(), index })
    }

    /// The spots on the back of an Evoly, their cell and their colour; none for the
    /// first gene of a form.
    pub(crate) fn marks(
        &self,
        (genes, vitality): Build,
        sheltered: bool,
    ) -> Option<(Handle<Image>, TextureAtlas, Color)> {
        let column = spots(genes).checked_sub(1)?;
        let index = build_row(vitality).saturating_mul(MOST_SPOTS).saturating_add(column);
        let atlas = TextureAtlas { layout: self.spotted.clone(), index };
        Some((self.marks.clone(), atlas, mark_color(sheltered)))
    }

    /// The picture and cell for an Evoly.
    pub(crate) fn evoly(
        &self,
        pose: Pose,
        (genes, vitality): Build,
        millis: u128,
        offset: usize,
    ) -> (Handle<Image>, TextureAtlas) {
        let Some(sheets) = self.sheets(genes) else {
            return (Handle::default(), TextureAtlas::default());
        };
        let row = build_row(vitality).saturating_mul(FRAMES);
        let adult = |index: usize| TextureAtlas {
            layout: self.adult.clone(),
            index: row.saturating_add(index),
        };
        match pose {
            Pose::Swimming => (sheets.swim.clone(), adult(frame(millis, 85, offset))),
            Pose::Sheltered => (sheets.sheltered.clone(), adult(frame(millis, 170, offset))),
            Pose::Hatching { tick } => {
                let index = tick.checked_div(HATCH_TICKS).unwrap_or(0);
                let index = usize::try_from(index).unwrap_or(0);
                (sheets.hatch.clone(), TextureAtlas { layout: self.egg.clone(), index })
            }
        }
    }

    fn tiled(image: &Handle<Image>, size: Vec2) -> Sprite {
        Sprite {
            image: image.clone(),
            custom_size: Some(size),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: UNITS_PER_PIXEL,
            },
            ..default()
        }
    }

    pub(crate) fn ground(&self, size: Vec2) -> Sprite {
        Self::tiled(&self.ground, size)
    }

    /// A piece of any size: the repeating surface, and the frame that goes on top.
    pub(crate) fn piece(&self, surface: Surface, size: Vec2) -> [Sprite; 2] {
        let texture = match surface {
            Surface::Nursery => &self.nursery,
            Surface::Refuge => &self.refuge,
            Surface::Barrier => &self.barrier,
            Surface::Impediment => &self.impediment,
            Surface::TarPit => &self.tar_pit,
        };
        let frame = Sprite {
            image: texture.frame.clone(),
            custom_size: Some(size),
            image_mode: SpriteImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(20.0),
                max_corner_scale: UNITS_PER_PIXEL,
                ..default()
            }),
            ..default()
        };
        [Self::tiled(&texture.tile, size), frame]
    }
}

/// Which arrow picture shows a push of this strength; `None` is the dot for none.
pub(crate) fn arrow_picture(thrust: Point) -> (&'static str, f32) {
    let strength = thrust.x.hypot(thrust.y);
    match facing(thrust) {
        None => ("genes/rest.png", 0.0),
        Some(angle) if strength < 0.35 => ("genes/arrow_weak.png", angle),
        Some(angle) if strength < 0.75 => ("genes/arrow_medium.png", angle),
        Some(angle) => ("genes/arrow_strong.png", angle),
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;
    use std::path::Path;

    use super::*;

    #[test]
    fn every_evoly_has_a_depth_of_its_own_within_one_unit() {
        // Bug: all Evolies shared one depth, and where two overlapped the one on top
        // changed from frame to frame.
        let depths: Vec<f32> = (0..1_000).map(|index| depth(5.0, index)).collect();
        assert!(depths.windows(2).all(|pair| pair[0] < pair[1]), "each above the one before");
        assert!((depths[0] - 5.0).abs() < 1e-6, "the first at the base");
        assert!(depths[999] < 6.0, "the last still below whatever is drawn one unit above");
        assert!(depth(5.0, 4_321) < 6.0, "and so is any Evoly of a larger population");
    }

    #[test]
    fn evolies_face_the_way_they_push() {
        assert_eq!(facing(Point::new(0.8, 0.0)), Some(0.0), "east is how the pictures are drawn");
        assert_eq!(facing(Point::new(0.0, 0.8)), Some(FRAC_PI_2), "north is a quarter turn");
        assert_eq!(facing(Point::new(0.0, -0.8)), Some(-FRAC_PI_2), "south turns the other way");
        assert_eq!(facing(Point::new(0.05, 0.05)), None, "too weak to have a direction");
        assert_eq!(facing(Point::ZERO), None, "resting");
    }

    #[test]
    fn turning_takes_the_short_way() {
        assert!((turned(0.0, 1.0, 0.2) - 0.2).abs() < 1e-5, "limited per frame");
        assert!((turned(0.0, 0.1, 0.2) - 0.1).abs() < 1e-5, "stops at the goal");
        assert!(turned(3.0, -3.0, 0.2) > 3.0, "from just north of west on to the south");
    }

    #[test]
    fn poses_follow_the_life_of_an_evoly() {
        assert_eq!(Pose::at(0, false), Pose::Hatching { tick: 0 }, "birth");
        assert_eq!(Pose::at(17, false), Pose::Hatching { tick: 17 }, "last hatching tick");
        assert_eq!(Pose::at(18, false), Pose::Swimming, "on its way");
        assert_eq!(Pose::at(400, true), Pose::Sheltered, "home");
        assert_eq!(Pose::at(2, true), Pose::Sheltered, "born next to the refuge");
    }

    #[test]
    fn frames_loop_and_stay_in_the_sheet() {
        assert_eq!(frame(0, 85, 0), 0, "start");
        assert_eq!(frame(85, 85, 0), 1, "next frame");
        assert_eq!(frame(85 * 8, 85, 0), 0, "loops");
        assert_eq!(frame(85, 0, 0), 0, "a frame time of zero does not crash");
        for millis in 0..2000 {
            assert!(frame(millis, 85, 1999) < FRAMES, "in the sheet at {millis} ms");
        }
        assert_eq!([0.0, 0.5, 1.0].map(build_row), [0, 1, 2], "slim, medium, stout");
    }

    #[test]
    fn every_picture_is_in_the_repository() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut files = vec!["evoly/select_ring.png".to_owned(), "evoly/marks.png".to_owned()];
        for form in 1..=FORMS {
            for sheet in ["swim", "sheltered", "hatch", "states", "portrait", "portrait_sheltered"]
            {
                files.push(format!("{}/{sheet}.png", form_folder(form)));
            }
        }
        files.push("habitat/ground.png".to_owned());
        for piece in ["nursery", "refuge", "barrier", "impediment", "tar_pit"] {
            files.push(format!("habitat/{piece}_tile.png"));
            files.push(format!("habitat/{piece}_frame.png"));
        }
        for file in files {
            assert!(assets.join(&file).is_file(), "{file} is missing");
        }
    }

    #[test]
    fn a_gene_arrow_grows_with_the_push_and_turns_where_it_goes() {
        assert_eq!(arrow_picture(Point::new(0.0, 0.0)).0, "genes/rest.png", "no push: a dot");
        assert_eq!(arrow_picture(Point::new(0.2, 0.0)).0, "genes/arrow_weak.png", "a weak one");
        assert_eq!(arrow_picture(Point::new(0.0, -0.5)).0, "genes/arrow_medium.png", "medium");
        assert_eq!(arrow_picture(Point::new(-0.9, 0.0)).0, "genes/arrow_strong.png", "strong");
        let (_, east) = arrow_picture(Point::new(0.9, 0.0));
        let (_, north) = arrow_picture(Point::new(0.0, 0.9));
        assert!(east.abs() < 1e-6, "the pictures face east: {east}");
        assert!((north - FRAC_PI_2).abs() < 1e-6, "north is a quarter turn");
    }
}
