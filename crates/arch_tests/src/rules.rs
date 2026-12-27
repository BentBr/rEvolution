//! The dependency matrix data.

/// Dependency rule for one workspace crate. Names are package names.
#[derive(Debug, Clone, Copy)]
pub struct Rule {
    pub krate: &'static str,
    /// Workspace crates this crate may depend on.
    pub allowed_internal: &'static [&'static str],
    /// Whether this crate may depend on the engine (`bevy*`).
    pub may_use_engine: bool,
}

const fn pure(krate: &'static str, allowed_internal: &'static [&'static str]) -> Rule {
    Rule { krate, allowed_internal, may_use_engine: false }
}

/// What every `domain_*` crate may take from outside the workspace.
pub const PURE_EXTERNAL: &[&str] = &["serde"];

/// What single `domain_*` crates may take on top - each for one reason.
pub const PURE_EXTRA: &[(&str, &str)] = &[
    // A generation without attacks lives on every core; the result is the same on one
    // (pinned by a test in the crate).
    ("domain_simulation", "rayon"),
    // The texts are TOML files compiled into the binary.
    ("domain_i18n", "toml"),
];

/// The dependency matrix, lowest layer first.
///
/// `domain_*` crates are pure: no engine, no I/O. `infra_*` crates do I/O but
/// know no engine. Only `game_app` wires everything into Bevy. Dev-dependencies
/// are unrestricted.
pub const RULES: &[Rule] = &[
    pure("domain_math", &[]),
    pure("domain_prng", &["domain_math"]),
    pure("domain_genetics", &["domain_math", "domain_prng"]),
    pure("domain_habitat", &["domain_math", "domain_prng"]),
    pure("domain_simulation", &["domain_math", "domain_prng", "domain_genetics", "domain_habitat"]),
    pure("domain_selection", &["domain_prng", "domain_genetics"]),
    pure("domain_chronicle", &["domain_math"]),
    // An achievement per built-in habitat: the achievements have to know the habitats.
    pure("domain_achievements", &["domain_chronicle", "domain_habitat"]),
    pure("domain_census", &["domain_math", "domain_genetics"]),
    pure("domain_opening", &["domain_habitat"]),
    pure("domain_ancestry", &["domain_genetics"]),
    pure("domain_i18n", &[]),
    pure(
        "domain_experiment",
        &[
            "domain_math",
            "domain_prng",
            "domain_genetics",
            "domain_habitat",
            "domain_simulation",
            "domain_selection",
            "domain_chronicle",
            "domain_census",
            "domain_ancestry",
        ],
    ),
    pure(
        "infra_persistence",
        &[
            "domain_habitat",
            "domain_simulation",
            "domain_achievements",
            "domain_experiment",
            "domain_i18n",
        ],
    ),
    // The store knows nothing of the game: it is told names.
    pure("infra_store", &[]),
    Rule {
        krate: "game_app",
        allowed_internal: &[
            "domain_math",
            "domain_genetics",
            "domain_habitat",
            "domain_simulation",
            "domain_selection",
            "domain_chronicle",
            "domain_achievements",
            "domain_census",
            "domain_opening",
            "domain_ancestry",
            "domain_experiment",
            "domain_i18n",
            "infra_persistence",
            "infra_store",
        ],
        may_use_engine: true,
    },
    pure("arch_tests", &[]),
];
