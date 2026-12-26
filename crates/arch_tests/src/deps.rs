//! Crate dependency matrix check.

use std::path::Path;

use crate::rules::{PURE_EXTERNAL, PURE_EXTRA, Rule};

/// A workspace crate and the names of its normal (non-dev, non-build) dependencies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateDeps {
    pub name: String,
    pub normal: Vec<String>,
}

fn is_engine(dependency: &str) -> bool {
    dependency == "bevy" || dependency.starts_with("bevy_")
}

/// Workspace members with their normal dependencies, read via `cargo metadata`.
///
/// # Errors
/// When `cargo metadata` cannot be run for `workspace_root`.
pub fn from_workspace(workspace_root: &Path) -> Result<Vec<CrateDeps>, cargo_metadata::Error> {
    let metadata = cargo_metadata::MetadataCommand::new()
        .manifest_path(workspace_root.join("Cargo.toml"))
        .no_deps()
        .exec()?;
    Ok(metadata
        .workspace_packages()
        .iter()
        .map(|package| CrateDeps {
            name: package.name.to_string(),
            normal: package
                .dependencies
                .iter()
                .filter(|dependency| dependency.kind == cargo_metadata::DependencyKind::Normal)
                .map(|dependency| dependency.name.clone())
                .collect(),
        })
        .collect())
}

/// Whether the pure crate `krate` may depend on `dependency` from outside the workspace.
fn may_take(krate: &str, dependency: &str) -> bool {
    PURE_EXTERNAL.contains(&dependency)
        || PURE_EXTRA.iter().any(|(who, what)| *who == krate && *what == dependency)
}

fn violations_of(krate: &CrateDeps, rule: &Rule, internal: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for dependency in &krate.normal {
        if is_engine(dependency) && !rule.may_use_engine {
            found.push(format!("{}: must not depend on the engine ({dependency})", krate.name));
        }
        // The engine has its own line above.
        let outside = !internal.contains(&dependency.as_str()) && !is_engine(dependency);
        if krate.name.starts_with("domain_") && outside && !may_take(&krate.name, dependency) {
            found.push(format!(
                "{}: a pure crate must not depend on {dependency} (see PURE_EXTERNAL and \
                 PURE_EXTRA in crates/arch_tests/src/rules.rs)",
                krate.name
            ));
        }
        if internal.contains(&dependency.as_str())
            && !rule.allowed_internal.contains(&dependency.as_str())
        {
            found.push(format!(
                "{}: must not depend on {dependency} (not in its allowed_internal list)",
                krate.name
            ));
        }
    }
    found
}

/// Violations of `rules` by `crates`, one human-readable line each.
#[must_use]
pub fn check(crates: &[CrateDeps], rules: &[Rule]) -> Vec<String> {
    if crates.is_empty() {
        return vec!["workspace: no crates found (wrong working directory?)".to_owned()];
    }
    let internal: Vec<&str> = crates.iter().map(|krate| krate.name.as_str()).collect();
    let mut found = Vec::new();
    for krate in crates {
        match rules.iter().find(|rule| rule.krate == krate.name) {
            Some(rule) => found.extend(violations_of(krate, rule, &internal)),
            None => found.push(format!(
                "{}: no dependency rule (add one to crates/arch_tests/src/rules.rs)",
                krate.name
            )),
        }
    }
    for rule in rules {
        if !internal.contains(&rule.krate) {
            found.push(format!("{}: rule for a crate that no longer exists", rule.krate));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &[Rule] = &[
        Rule { krate: "domain_a", allowed_internal: &[], may_use_engine: false },
        Rule { krate: "domain_b", allowed_internal: &["domain_a"], may_use_engine: false },
        Rule { krate: "app", allowed_internal: &["domain_a", "domain_b"], may_use_engine: true },
    ];

    fn krate(name: &str, normal: &[&str]) -> CrateDeps {
        CrateDeps {
            name: name.to_owned(),
            normal: normal.iter().map(|dep| (*dep).to_owned()).collect(),
        }
    }

    fn workspace(domain_a: &[&str], domain_b: &[&str], app: &[&str]) -> Vec<CrateDeps> {
        vec![krate("domain_a", domain_a), krate("domain_b", domain_b), krate("app", app)]
    }

    #[test]
    fn a_conforming_workspace_has_no_violations() {
        let crates = workspace(&["serde"], &["domain_a"], &["domain_a", "domain_b", "bevy"]);
        assert_eq!(check(&crates, RULES), Vec::<String>::new(), "everything is allowed");
    }

    #[test]
    fn an_upward_dependency_is_reported() {
        let found = check(&workspace(&["domain_b"], &["domain_a"], &[]), RULES);
        assert_eq!(found.len(), 1, "exactly one violation: {found:?}");
        assert!(
            found[0].contains("domain_a: must not depend on domain_b"),
            "names both crates: {found:?}"
        );
    }

    #[test]
    fn the_engine_is_reported_outside_the_app() {
        let found = check(&workspace(&[], &["bevy_ecs"], &["bevy"]), RULES);
        assert_eq!(found.len(), 1, "only the domain crate violates: {found:?}");
        assert!(
            found[0].contains("domain_b: must not depend on the engine (bevy_ecs)"),
            "names the dep: {found:?}"
        );
    }

    #[test]
    fn a_pure_crate_takes_only_what_is_listed_from_outside() {
        let found = check(&workspace(&["serde", "rand"], &["chrono"], &["rand", "chrono"]), RULES);
        assert_eq!(found.len(), 2, "one for each domain crate, none for the app: {found:?}");
        assert!(found[0].contains("domain_a: a pure crate must not depend on rand"), "{found:?}");
        assert!(found[1].contains("domain_b: a pure crate must not depend on chrono"), "{found:?}");
        assert!(may_take("domain_simulation", "rayon"), "the one crate that may use every core");
        assert!(!may_take("domain_genetics", "rayon"), "and no other");
        assert!(may_take("domain_i18n", "toml") && may_take("domain_i18n", "serde"), "its files");
    }

    #[test]
    fn a_crate_without_a_rule_is_reported() {
        let mut crates = workspace(&[], &[], &[]);
        crates.push(krate("domain_new", &[]));
        let found = check(&crates, RULES);
        assert!(
            found.iter().any(|line| line.starts_with("domain_new: no dependency rule")),
            "missing rule: {found:?}"
        );
    }

    #[test]
    fn a_stale_rule_is_reported() {
        let crates = vec![krate("domain_a", &[]), krate("app", &[])];
        let found = check(&crates, RULES);
        assert!(
            found.iter().any(|line| line.starts_with("domain_b: rule for a crate")),
            "stale rule: {found:?}"
        );
    }

    #[test]
    fn an_empty_workspace_is_itself_a_violation() {
        assert_eq!(
            check(&[], RULES).len(),
            1,
            "an empty crate list means the check ran in the wrong place"
        );
    }
}
