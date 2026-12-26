//! Repository rules enforced as tests.
//!
//! * [`deps`] - the crate dependency matrix ([`rules::RULES`]): which workspace
//!   crate may depend on which, and that only `game_app` touches the engine.
//! * [`purity`] - `domain_*` sources touch no file, clock, environment or thread and no
//!   platform math: the same seed replays the same history on every machine.
//! * [`refs`] - paths quoted in `CLAUDE.md`, the skills, agents and docs must exist.
//!
//! A failing test names the file and the broken rule. Change a rule deliberately,
//! with a reason - never add an exception just to get green.

pub mod deps;
pub mod purity;
pub mod refs;
pub mod rules;

use std::path::{Path, PathBuf};

/// The workspace root (two levels above this crate).
#[must_use]
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}
