//! The corridor maze: a narrow way east, crossed by walls. Each wall leaves a gap at
//! one end - south, north, south, ... - and may carry a shelf on its west face that
//! makes a dead end of the side away from the gap.
//!
//! The Warren and the Catacombs are built from it, and so is every easier version of
//! them: the same corridor with fewer walls, wider gaps or shorter shelves. Those are
//! the training grounds a lineage needs before it gets through the real thing.

use domain_math::{Rect, Vec2};

use crate::{Habitat, STANDARD_HEIGHT as HEIGHT, STANDARD_WIDTH as WIDTH};

/// One wall across the corridor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    /// How much of the corridor the wall leaves open at its end.
    pub gap: f32,
    /// How far the shelf on its west face reaches; below [`Turn::THINNEST`] there is none.
    pub shelf: f32,
}

impl Turn {
    /// The gap of a wall in the built-in mazes.
    pub const GAP: f32 = 100.0;
    /// The shelf of a wall in the built-in mazes.
    pub const SHELF: f32 = 100.0;
    /// The shortest shelf that is built: a shorter one would be a barrier thin enough
    /// to step through.
    pub const THINNEST: f32 = 40.0;
    /// A wall as the built-in mazes have it from the second one on.
    pub const SHUT: Self = Self { gap: Self::GAP, shelf: Self::SHELF };
    /// The first wall of the built-in mazes: the gap, and no dead end before it.
    pub const PLAIN: Self = Self { gap: Self::GAP, shelf: 0.0 };
}

/// North and south edge of the corridor.
const NORTH: f32 = 300.0;
const SOUTH: f32 = 600.0;
/// Where the walls stand, from west to east: a maze has at most this many.
const WALLS: [f32; 5] = [300.0, 520.0, 740.0, 960.0, 1180.0];
const THICK: f32 = 40.0;
/// North and south face of a shelf: it juts out at the middle of the corridor.
const SHELF: (f32, f32) = (430.0, 470.0);
/// Where the corridor ends and the refuge begins.
const EAST: f32 = 1400.0;

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
}

/// The corridor maze with these walls, from west to east; the first has its gap in
/// the south, the next in the north, and so on. Walls beyond the fifth are left out.
#[must_use]
pub fn corridor(turns: &[Turn]) -> Habitat {
    let mut barriers = vec![rect(0.0, 0.0, EAST, NORTH), rect(0.0, SOUTH, EAST, HEIGHT)];
    let southern = [true, false].into_iter().cycle();
    for ((x, turn), south) in WALLS.into_iter().zip(turns).zip(southern) {
        barriers.push(if south {
            rect(x, NORTH, x + THICK, SOUTH - turn.gap)
        } else {
            rect(x, NORTH + turn.gap, x + THICK, SOUTH)
        });
        if turn.shelf >= Turn::THINNEST {
            barriers.push(rect(x - turn.shelf, SHELF.0, x, SHELF.1));
        }
    }
    let nursery = rect(40.0, NORTH + 20.0, 200.0, SOUTH - 20.0);
    let refuge = rect(EAST, 100.0, WIDTH, 800.0);
    Habitat::new(rect(0.0, 0.0, WIDTH, HEIGHT), nursery, refuge, barriers, Vec::new())
}

/// How a new wall is taught, from the gentlest to the wall of the maze: first with a
/// wide gap, then a narrower one, then the gap of the maze, then its dead end growing.
/// A whole wall at once, or a dead end at once, is more than a lineage survives.
const TEACHING: [Turn; 7] = [
    Turn { gap: 250.0, shelf: 0.0 },
    Turn { gap: 180.0, shelf: 0.0 },
    Turn::PLAIN,
    Turn { gap: Turn::GAP, shelf: 40.0 },
    Turn { gap: Turn::GAP, shelf: 60.0 },
    Turn { gap: Turn::GAP, shelf: 80.0 },
    Turn::SHUT,
];

/// The training grounds for the built-in maze of `walls` walls, the maze itself last.
///
/// One plain wall, then every further wall in seven gentle steps. This is the way
/// that is known to work - a player finds their own in the habitat creator.
#[must_use]
pub fn lessons(walls: usize) -> Vec<Vec<Turn>> {
    let mut learnt = vec![Turn::PLAIN];
    let mut grounds = vec![learnt.clone()];
    for _ in 1..walls.min(WALLS.len()) {
        grounds.extend(TEACHING.iter().map(|step| {
            let mut ground = learnt.clone();
            ground.push(*step);
            ground
        }));
        learnt.push(Turn::SHUT);
    }
    grounds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_corridor_a_training_ground_could_be_is_a_valid_habitat() {
        for walls in 0..=6 {
            for gap in [100.0, 180.0, 250.0] {
                for shelf in [0.0, 10.0, 20.0, 40.0, 60.0, 80.0, 100.0] {
                    let maze = corridor(&vec![Turn { gap, shelf }; walls]);
                    assert_eq!(maze.validate(), Ok(()), "{walls} walls, gap {gap}, shelf {shelf}");
                }
            }
        }
    }

    #[test]
    fn walls_alternate_and_a_shelf_too_short_is_left_out() {
        let open = corridor(&[]);
        assert_eq!(open.barriers().len(), 2, "the corridor itself: north and south of it");
        let maze = corridor(&[Turn::PLAIN, Turn::SHUT, Turn { gap: 250.0, shelf: 10.0 }]);
        let [_, _, first, second, shelf, third] = maze.barriers() else {
            panic!("two bands, three walls, one shelf: {:?}", maze.barriers())
        };
        assert!((first.min().y - 300.0).abs() < 1e-3, "the first wall starts in the north");
        assert!((first.max().y - 500.0).abs() < 1e-3, "and leaves its gap in the south");
        assert!((second.min().y - 400.0).abs() < 1e-3, "the second leaves its gap in the north");
        assert!((shelf.max().x - second.min().x).abs() < 1e-3, "the shelf is on its west face");
        assert!((third.max().y - 350.0).abs() < 1e-3, "a wider gap: a shorter wall");
        assert_eq!(corridor(&[Turn::SHUT; 9]).barriers().len(), 12, "five walls at most");
    }

    #[test]
    fn the_lessons_end_in_the_maze_itself_and_never_ask_for_two_things_at_once() {
        assert_eq!(lessons(0), lessons(1), "the first wall is always taught");
        assert_eq!(lessons(1), vec![vec![Turn::PLAIN]], "one plain wall");
        let four = lessons(4);
        assert_eq!(four.len(), 22, "one ground, then seven for each further wall");
        assert_eq!(
            four.last().map(Vec::as_slice),
            Some([Turn::PLAIN, Turn::SHUT, Turn::SHUT, Turn::SHUT].as_slice()),
            "the last ground is the maze"
        );
        assert_eq!(four.get(..15), Some(lessons(3).as_slice()), "three walls come first");
        for pair in four.windows(2) {
            let [easier, harder] = pair else { panic!("pairs") };
            let kept = easier.len().min(harder.len()).saturating_sub(1);
            assert_eq!(easier.get(..kept), harder.get(..kept), "only the last wall changes");
            assert_eq!(corridor(harder).validate(), Ok(()), "and every ground is a habitat");
        }
        assert_eq!(lessons(9).len(), lessons(5).len(), "five walls at most");
    }
}
