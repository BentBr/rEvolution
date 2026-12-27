//! The picture of a habitat for those who have not opened it yet: its zones as plain
//! colours, written as a PNG file beside a shared habitat.

use std::io::Write;

use domain_habitat::Habitat;
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};

use crate::PersistenceError;

/// The size of the picture in pixels.
pub const PREVIEW_WIDTH: u32 = 640;
pub const PREVIEW_HEIGHT: u32 = 360;
/// The same two numbers to reckon with.
const WIDE: f32 = 640.0;
const TALL: f32 = 360.0;

/// The colours of a picture, each as red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// What is left of the picture beside a habitat of another shape.
    pub around: [u8; 3],
    pub ground: [u8; 3],
    pub impediment: [u8; 3],
    pub tar_pit: [u8; 3],
    pub nursery: [u8; 3],
    pub refuge: [u8; 3],
    pub barrier: [u8; 3],
}

/// The colour of the habitat at fraction `(u, v)` of its bounds, from the south-west.
fn colour(habitat: &Habitat, palette: &Palette, (u, v): (f32, f32)) -> [u8; 3] {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
        return palette.around;
    }
    let point = habitat.bounds().at(u, v);
    // Front to back, as the game draws them.
    if habitat.barriers().iter().any(|area| area.contains(point)) {
        palette.barrier
    } else if habitat.refuge().contains(point) {
        palette.refuge
    } else if habitat.nursery().contains(point) {
        palette.nursery
    } else if habitat.tar_pits().iter().any(|area| area.contains(point)) {
        palette.tar_pit
    } else if habitat.impediments().iter().any(|area| area.contains(point)) {
        palette.impediment
    } else {
        palette.ground
    }
}

/// The picture of `habitat`, row by row from the north, three bytes a pixel. The
/// habitat fills the picture as far as its shape allows and stands in its middle.
#[must_use]
pub fn pixels(habitat: &Habitat, palette: &Palette) -> Vec<u8> {
    let bounds = habitat.bounds();
    // Pixels per habitat unit; a habitat without a size shows nothing.
    let scale = (WIDE / bounds.width()).min(TALL / bounds.height());
    let (wide, tall) = (bounds.width() * scale, bounds.height() * scale);
    let mut picture = Vec::new();
    let mut down = 0.5_f32;
    for _ in 0..PREVIEW_HEIGHT {
        let v = 0.5 + (TALL / 2.0 - down) / tall;
        let mut across = 0.5_f32;
        for _ in 0..PREVIEW_WIDTH {
            let u = 0.5 + (across - WIDE / 2.0) / wide;
            picture.extend(colour(habitat, palette, (u, v)));
            across += 1.0;
        }
        down += 1.0;
    }
    picture
}

/// One chunk of a PNG file: its length, its kind, its content and their checksum.
fn chunk(file: &mut Vec<u8>, kind: [u8; 4], content: &[u8]) {
    let mut sum = Crc::new();
    sum.update(&kind);
    sum.update(content);
    file.extend(u32::try_from(content.len()).unwrap_or(u32::MAX).to_be_bytes());
    file.extend(kind);
    file.extend(content);
    file.extend(sum.sum().to_be_bytes());
}

/// The picture of `habitat` as a PNG file.
///
/// # Errors
/// [`PersistenceError::Io`] when the picture cannot be packed.
pub fn png(habitat: &Habitat, palette: &Palette) -> Result<Vec<u8>, PersistenceError> {
    let row = usize::try_from(PREVIEW_WIDTH).unwrap_or(1).saturating_mul(3);
    let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
    for line in pixels(habitat, palette).chunks(row) {
        // Every row says how it is filtered: not at all.
        zlib.write_all(&[0])?;
        zlib.write_all(line)?;
    }
    let packed = zlib.finish()?;
    let mut head = Vec::new();
    head.extend(PREVIEW_WIDTH.to_be_bytes());
    head.extend(PREVIEW_HEIGHT.to_be_bytes());
    // Eight bits a colour, red-green-blue, the one way of packing, no filter, no interlace.
    head.extend([8, 2, 0, 0, 0]);
    let mut file = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    chunk(&mut file, *b"IHDR", &head);
    chunk(&mut file, *b"IDAT", &packed);
    chunk(&mut file, *b"IEND", &[]);
    Ok(file)
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use domain_habitat::HabitatId;
    use domain_math::{Rect, Vec2};
    use flate2::read::ZlibDecoder;

    use super::*;

    const PALETTE: Palette = Palette {
        around: [0, 0, 0],
        ground: [1, 1, 1],
        impediment: [2, 2, 2],
        tar_pit: [3, 3, 3],
        nursery: [4, 4, 4],
        refuge: [5, 5, 5],
        barrier: [6, 6, 6],
    };

    /// The colour of the pixel in column `x` of row `y`.
    fn at(picture: &[u8], x: usize, y: usize) -> u8 {
        picture[y.saturating_mul(640).saturating_add(x).saturating_mul(3)]
    }

    #[test]
    fn the_numbers_to_reckon_with_are_the_size_of_the_picture() {
        assert_eq!(format!("{WIDE:.0}"), PREVIEW_WIDTH.to_string(), "the width");
        assert_eq!(format!("{TALL:.0}"), PREVIEW_HEIGHT.to_string(), "the height");
    }

    #[test]
    fn a_picture_shows_every_zone_where_the_habitat_has_it() {
        let wall = HabitatId::TheWall.build();
        let picture = pixels(&wall, &PALETTE);
        assert_eq!(picture.len(), 640 * 360 * 3, "three bytes for every pixel");
        let seen: std::collections::BTreeSet<u8> = picture.iter().copied().collect();
        for zone in [PALETTE.ground, PALETTE.nursery, PALETTE.refuge, PALETTE.barrier] {
            assert!(seen.contains(&zone[0]), "zone {zone:?} is in the picture");
        }
        // A habitat of the picture's shape fills it: nursery west, refuge east.
        let area = |west: f32, east: f32| Rect::new(Vec2::new(west, 0.0), Vec2::new(east, 720.0));
        let plain = Habitat::new(
            area(0.0, 1280.0),
            area(0.0, 100.0),
            area(1180.0, 1280.0),
            Vec::new(),
            Vec::new(),
        );
        let filled = pixels(&plain, &PALETTE);
        assert_eq!(at(&filled, 4, 180), PALETTE.nursery[0], "the nursery lies in the west");
        assert_eq!(at(&filled, 320, 4), PALETTE.ground[0], "open ground up to the edge");
        assert_eq!(at(&filled, 635, 355), PALETTE.refuge[0], "the refuge in the east");
        let tar = HabitatId::TarFields.build();
        let pits = pixels(&tar, &PALETTE);
        assert!(pits.contains(&PALETTE.tar_pit[0]), "tar pits are drawn");
        let mire = pixels(&HabitatId::TheMire.build(), &PALETTE);
        assert!(mire.contains(&PALETTE.impediment[0]), "and so are impediments");
    }

    #[test]
    fn the_north_is_at_the_top_and_another_shape_stands_in_the_middle() {
        let area = |west: f32, south: f32, east: f32, north: f32| {
            Rect::new(Vec2::new(west, south), Vec2::new(east, north))
        };
        // A square habitat with one barrier in its north-east corner.
        let square = Habitat::new(
            area(0.0, 0.0, 400.0, 400.0),
            area(0.0, 0.0, 60.0, 400.0),
            area(340.0, 0.0, 400.0, 300.0),
            vec![area(300.0, 340.0, 400.0, 400.0)],
            Vec::new(),
        );
        let picture = pixels(&square, &PALETTE);
        assert_eq!(at(&picture, 10, 180), PALETTE.around[0], "nothing left of a square");
        assert_eq!(at(&picture, 630, 180), PALETTE.around[0], "and nothing right of it");
        assert_eq!(at(&picture, 320, 180), PALETTE.ground[0], "the habitat in the middle");
        assert_eq!(at(&picture, 480, 10), PALETTE.barrier[0], "the north-east is top right");
        assert_eq!(at(&picture, 480, 350), PALETTE.refuge[0], "the south-east is bottom right");
    }

    #[test]
    fn the_file_is_a_png_that_unpacks_to_the_picture() {
        let wall = HabitatId::TheWall.build();
        let file = png(&wall, &PALETTE).expect("a picture");
        assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n", "the signature of a PNG file");
        assert_eq!(&file[12..16], b"IHDR", "the head comes first");
        assert_eq!(&file[16..24], &[0, 0, 2, 128, 0, 0, 1, 104], "640 by 360");
        assert_eq!(&file[file.len() - 8..file.len() - 4], b"IEND", "and the end last");
        let length = u32::from_be_bytes(file[33..37].try_into().expect("four bytes"));
        assert_eq!(&file[37..41], b"IDAT", "the picture between them");
        let packed = &file[41..41 + usize::try_from(length).expect("fits")];
        let mut rows = Vec::new();
        ZlibDecoder::new(packed).read_to_end(&mut rows).expect("unpacks");
        assert_eq!(rows.len(), 360 * (1 + 640 * 3), "every row with its filter byte");
        let plain: Vec<u8> = rows.chunks(1 + 640 * 3).flat_map(|row| row[1..].to_vec()).collect();
        assert_eq!(plain, pixels(&wall, &PALETTE), "the very picture");
        // The checksum of the head, as every reader of PNG files checks it.
        let mut sum = Crc::new();
        sum.update(&file[12..29]);
        assert_eq!(&file[29..33], &sum.sum().to_be_bytes(), "the checksum of the head");
    }
}
