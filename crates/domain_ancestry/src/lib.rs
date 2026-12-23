//! Descent: where an Evoly comes from.
//!
//! Reproduction is clonal, so every Evoly has exactly one parent. Two records
//! of that exist, and an experiment chooses how much it keeps:
//!
//! - [`Ancestry`], a note of a few bytes on every Evoly: its founder, the length
//!   of its line, what its own birth changed. Its size never grows.
//! - [`Pedigree`], the family tree of everyone alive: every ancestor with its
//!   genome, dead ends dropped. It grows with the length of an experiment.
//!
//! Neither is ever read by the simulation: recording descent cannot change it.

mod note;
mod pedigree;

pub use note::Ancestry;
pub use pedigree::{Ancestor, Pedigree};
