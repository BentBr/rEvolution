//! Path references in the docs must point at files that exist.
//!
//! `CLAUDE.md`, the skills, the agents and the concept docs quote repo paths in
//! backticks. A renamed file would silently turn that guidance into fiction, so
//! every quoted path that starts with a known top-level directory is checked.

use std::fs;
use std::path::{Path, PathBuf};

/// Quoted tokens starting with one of these are treated as repo paths.
const ROOTS: &[&str] =
    &["crates/", "docs/", "scripts/", ".claude/", ".githooks/", ".docker/", ".rusty_dev_tool/"];

/// Repo paths quoted in backticks in `text`.
///
/// Skipped on purpose: patterns (`*`), placeholders (`<name>`) and anything with
/// whitespace. A trailing `:line` or `:line:col` suffix is stripped.
#[must_use]
pub fn quoted_paths(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|token| ROOTS.iter().any(|root| token.starts_with(root)))
        .filter(|token| !token.contains(['*', '<', '>', ' ', '\n', '{']))
        .map(|token| token.split(':').next().unwrap_or(token).trim_end_matches('/').to_owned())
        .collect()
}

fn markdown_files_in(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            markdown_files_in(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            found.push(path);
        }
    }
}

/// The documents whose path references are checked.
#[must_use]
pub fn documents(workspace_root: &Path) -> Vec<PathBuf> {
    let mut found = vec![workspace_root.join("CLAUDE.md"), workspace_root.join("README.md")];
    for dir in [".claude/skills", ".claude/agents", ".claude/commands", "docs"] {
        markdown_files_in(&workspace_root.join(dir), &mut found);
    }
    found.sort();
    found
}

/// One line per quoted path that does not exist, or per document that cannot be read.
#[must_use]
pub fn dangling(workspace_root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for document in documents(workspace_root) {
        let shown =
            document.strip_prefix(workspace_root).unwrap_or(&document).display().to_string();
        match fs::read_to_string(&document) {
            Ok(text) => found.extend(
                quoted_paths(&text)
                    .into_iter()
                    .filter(|path| !workspace_root.join(path).exists())
                    .map(|path| format!("{shown}: quotes `{path}`, which does not exist")),
            ),
            Err(error) => found.push(format!("{shown}: cannot be read ({error})")),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_backticked_repo_paths() {
        let text = "See `crates/game_app/src/main.rs` and `scripts/coverage.sh`, not `cargo test` or `Vec2`.";
        assert_eq!(
            quoted_paths(text),
            vec!["crates/game_app/src/main.rs", "scripts/coverage.sh"],
            "only repo paths"
        );
    }

    #[test]
    fn strips_line_suffix_and_trailing_slash() {
        let text = "`crates/domain_math/src/lib.rs:42` and `docs/concept/`";
        assert_eq!(
            quoted_paths(text),
            vec!["crates/domain_math/src/lib.rs", "docs/concept"],
            "normalised paths"
        );
    }

    #[test]
    fn skips_patterns_and_placeholders() {
        let text = "`crates/*/src/lib.rs`, `crates/<name>/Cargo.toml`, `crates/domain_{a,b}`, `docs/a b.md`";
        assert!(quoted_paths(text).is_empty(), "nothing checkable in: {:?}", quoted_paths(text));
    }

    #[test]
    fn ignores_paths_outside_backticks() {
        assert!(quoted_paths("plain crates/nope/lib.rs text").is_empty(), "unquoted text is prose");
    }
}
