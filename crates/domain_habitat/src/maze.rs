//! The Minotaur: a real maze. A grid of five by four chambers between the nursery in
//! the west and the refuge in the east, with one way through - east, south, east,
//! north, back west, north, east, south, east - and a dead end beside almost every
//! turn of it.
//!
//! Like the corridor mazes it is not adapted to by Evolies that come as they are. Its
//! training grounds are the same field with the walls put up one by one, each of them
//! growing from a stub to its full length.

use domain_math::{Rect, Vec2};

use crate::{Habitat, STANDARD_HEIGHT as HEIGHT, STANDARD_WIDTH as WIDTH};

/// The end of a wall that stands from the first lesson on: it grows away from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fixed {
    North,
    South,
    West,
    East,
}

/// One wall of the maze at its full length.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Wall {
    full: (f32, f32, f32, f32),
    fixed: Fixed,
}

/// A wall shorter than this is not built: it would be thin enough to step through.
const THINNEST: f32 = 40.0;

const fn wall(x0: f32, y0: f32, x1: f32, y1: f32, fixed: Fixed) -> Wall {
    Wall { full: (x0, y0, x1, y1), fixed }
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
}

impl Wall {
    /// This wall at `share` of its length (0 to 1), if that is long enough to stand.
    fn built(self, share: f32) -> Option<Rect> {
        let (x0, y0, x1, y1) = self.full;
        let (wide, high) = ((x1 - x0) * share, (y1 - y0) * share);
        let (long, grown) = match self.fixed {
            Fixed::North => (high, rect(x0, y0, x1, y0 + high)),
            Fixed::South => (high, rect(x0, y1 - high, x1, y1)),
            Fixed::West => (wide, rect(x0, y0, x0 + wide, y1)),
            Fixed::East => (wide, rect(x1 - wide, y0, x1, y1)),
        };
        (long >= THINNEST).then_some(grown)
    }
}

/// Every wall of the maze, in the order a lineage is taught them. The sixth is a
/// scaffold: it stands only during some lessons and is not part of the maze.
const WALLS: [Wall; 13] = [
    wall(720.0, 0.0, 760.0, 690.0, Fixed::North),
    wall(280.0, 430.0, 320.0, 900.0, Fixed::South),
    wall(500.0, 430.0, 540.0, 900.0, Fixed::South),
    wall(280.0, 0.0, 320.0, 250.0, Fixed::North),
    wall(500.0, 0.0, 540.0, 250.0, Fixed::North),
    wall(1160.0, 690.0, 1200.0, 900.0, Fixed::South),
    wall(1160.0, 210.0, 1200.0, 690.0, Fixed::South),
    wall(720.0, 650.0, 980.0, 690.0, Fixed::West),
    wall(1160.0, 650.0, 1400.0, 690.0, Fixed::East),
    wall(940.0, 430.0, 1200.0, 470.0, Fixed::East),
    wall(940.0, 210.0, 980.0, 470.0, Fixed::South),
    wall(1360.0, 0.0, 1400.0, 470.0, Fixed::North),
    wall(1360.0, 650.0, 1400.0, 900.0, Fixed::South),
];
/// The scaffold among [`WALLS`].
const SCAFFOLD: usize = 5;

/// The lessons: which wall changes, and to which share of its length. Each lesson
/// keeps everything the lessons before it built.
const LESSONS: [(usize, f32); 33] = [
    (0, 0.35),
    (0, 0.7),
    (0, 1.0),
    (1, 0.5),
    (1, 1.0),
    (2, 0.4),
    (2, 0.7),
    (2, 1.0),
    (3, 1.0),
    (4, 1.0),
    (SCAFFOLD, 1.0),
    (6, 0.35),
    (6, 0.7),
    (6, 1.0),
    (7, 0.5),
    (7, 1.0),
    (12, 1.0),
    (8, 1.0),
    (SCAFFOLD, 0.0),
    (9, 0.16),
    (9, 0.24),
    (9, 0.32),
    (9, 0.4),
    (9, 0.5),
    (9, 0.62),
    (9, 0.74),
    (9, 0.86),
    (9, 1.0),
    (10, 0.5),
    (10, 1.0),
    (11, 0.4),
    (11, 0.7),
    (11, 1.0),
];

fn field(shares: &[f32; 13]) -> Habitat {
    let barriers =
        WALLS.iter().zip(shares).filter_map(|(wall, share)| wall.built(*share)).collect();
    let nursery = rect(40.0, 270.0, 200.0, 410.0);
    let refuge = rect(1400.0, 100.0, WIDTH, 800.0);
    Habitat::new(rect(0.0, 0.0, WIDTH, HEIGHT), nursery, refuge, barriers, Vec::new())
}

/// The training grounds of the Minotaur, the maze itself last.
///
/// The field with one more wall, or one wall a bit longer, from ground to ground. This
/// is the way that is known to work - a player finds their own in the habitat creator.
#[must_use]
pub fn minotaur_lessons() -> Vec<Habitat> {
    let mut shares = [0.0; 13];
    LESSONS
        .iter()
        .map(|(changed, share)| {
            if let Some(slot) = shares.get_mut(*changed) {
                *slot = *share;
            }
            field(&shares)
        })
        .collect()
}

/// The Minotaur: every wall at its full length, the scaffold gone.
#[must_use]
pub fn minotaur() -> Habitat {
    let mut shares = [1.0; 13];
    if let Some(scaffold) = shares.get_mut(SCAFFOLD) {
        *scaffold = 0.0;
    }
    field(&shares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_training_ground_is_a_valid_habitat_and_the_last_is_the_maze() {
        let grounds = minotaur_lessons();
        assert_eq!(grounds.len(), LESSONS.len(), "one ground per lesson");
        for (number, ground) in grounds.iter().enumerate() {
            assert_eq!(ground.validate(), Ok(()), "lesson {number}");
        }
        assert_eq!(grounds.last(), Some(&minotaur()), "the lessons end in the maze itself");
        assert_eq!(minotaur().barriers().len(), 12, "every wall but the scaffold");
    }

    #[test]
    fn a_lesson_changes_one_wall_and_only_the_scaffold_ever_goes() {
        let grounds = minotaur_lessons();
        for (number, pair) in grounds.windows(2).enumerate() {
            let (before, after) = (pair[0].barriers(), pair[1].barriers());
            let kept = before.iter().filter(|wall| after.contains(wall)).count();
            let gone = before.len() - kept;
            let new = after.len() - kept;
            assert!(gone <= 1 && new <= 1, "lesson {number}: {gone} walls gone, {new} new");
            let scaffold = LESSONS[number + 1] == (SCAFFOLD, 0.0);
            assert_eq!(new == 0, scaffold, "lesson {number}: only the scaffold is taken away");
        }
    }

    #[test]
    fn a_wall_grows_from_its_fixed_end_and_a_stub_too_short_is_not_built() {
        let north = wall(0.0, 0.0, 40.0, 200.0, Fixed::North);
        assert_eq!(north.built(0.5), Some(rect(0.0, 0.0, 40.0, 100.0)), "from the north end");
        assert_eq!(north.built(0.1), None, "20 long: thin enough to step through");
        let east = wall(100.0, 0.0, 300.0, 40.0, Fixed::East);
        assert_eq!(east.built(0.25), Some(rect(250.0, 0.0, 300.0, 40.0)), "from the east end");
        let south = wall(0.0, 0.0, 40.0, 200.0, Fixed::South);
        assert_eq!(south.built(1.0), Some(rect(0.0, 0.0, 40.0, 200.0)), "the whole wall");
        let west = wall(100.0, 0.0, 300.0, 40.0, Fixed::West);
        assert_eq!(west.built(0.5), Some(rect(100.0, 0.0, 200.0, 40.0)), "from the west end");
    }

    #[test]
    fn the_way_through_is_open_and_the_dead_ends_are_shut() {
        let maze = minotaur();
        // One point in every chamber of the way, from the nursery to the refuge.
        let way = [
            (120.0, 340.0),
            (410.0, 340.0),
            (630.0, 340.0),
            (630.0, 560.0),
            (630.0, 800.0),
            (850.0, 800.0),
            (1070.0, 800.0),
            (1070.0, 560.0),
            (850.0, 560.0),
            (850.0, 340.0),
            (850.0, 100.0),
            (1070.0, 100.0),
            (1280.0, 100.0),
            (1280.0, 340.0),
            (1280.0, 560.0),
            (1500.0, 560.0),
        ];
        for pair in way.windows(2) {
            let (from, to) = (Vec2::new(pair[0].0, pair[0].1), Vec2::new(pair[1].0, pair[1].1));
            for step in 0..=20_u8 {
                let share = f32::from(step) / 20.0;
                let point = Vec2::new(
                    (to.x - from.x).mul_add(share, from.x),
                    (to.y - from.y).mul_add(share, from.y),
                );
                assert!(maze.is_passable(point), "the way is open at {point:?}");
            }
        }
        // Straight on where the way turns is a wall.
        for shut in
            [(740.0, 340.0), (1180.0, 560.0), (1070.0, 450.0), (1380.0, 100.0), (1280.0, 670.0)]
        {
            assert!(!maze.is_passable(Vec2::new(shut.0, shut.1)), "a wall at {shut:?}");
        }
    }
}
