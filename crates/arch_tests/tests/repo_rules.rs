//! The real repository respects its own rules.

use arch_tests::rules::RULES;
use arch_tests::{deps, refs, workspace_root};

#[test]
fn workspace_respects_the_dependency_matrix() {
    let crates =
        deps::from_workspace(&workspace_root()).expect("cargo metadata runs in the workspace");
    let violations = deps::check(&crates, RULES);
    assert!(violations.is_empty(), "dependency rule violations:\n{}", violations.join("\n"));
}

#[test]
fn every_crate_has_its_own_skill() {
    let crates =
        deps::from_workspace(&workspace_root()).expect("cargo metadata runs in the workspace");
    let missing: Vec<String> = crates
        .iter()
        .map(|krate| format!(".claude/skills/crate-{}/SKILL.md", krate.name.replace('_', "-")))
        .filter(|skill| !workspace_root().join(skill).exists())
        .collect();
    assert!(missing.is_empty(), "crates without a skill file:\n{}", missing.join("\n"));
}

#[test]
fn docs_quote_only_existing_paths() {
    let documents = refs::documents(&workspace_root());
    assert!(documents.len() > 2, "expected CLAUDE.md, skills and docs, found {documents:?}");
    let dangling = refs::dangling(&workspace_root());
    assert!(dangling.is_empty(), "dangling path references:\n{}", dangling.join("\n"));
}
