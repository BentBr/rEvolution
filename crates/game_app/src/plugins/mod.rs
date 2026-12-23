//! Bevy plugins. Systems stay thin: they move data between ECS and the pure
//! helpers next to them, which carry the unit tests.

pub(crate) mod hud;
pub(crate) mod playback;
pub(crate) mod screenshot;
pub(crate) mod view;
