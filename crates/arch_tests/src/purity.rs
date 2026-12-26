//! What a pure crate must not do in its own source.
//!
//! The dependency matrix keeps the engine and the wrong crates out of `domain_*`. It
//! cannot see what the standard library offers to everybody: files, the clock, the
//! environment, threads - and the platform's math functions, whose last bit differs
//! from machine to machine. One of those in a rule of the game and the same seed no
//! longer replays the same history everywhere.

use std::fs;
use std::path::{Path, PathBuf};

/// Parts of the standard library a pure crate has no business with.
const AMBIENT: &[&str] =
    &["std::fs", "std::net", "std::process", "std::thread", "std::time", "std::env"];

/// Collections whose order differs from one start of the program to the next: whatever
/// walks through one of them draws, sums or records in another order each time.
const UNORDERED: &[&str] = &["HashMap", "HashSet"];

/// Float functions the platform's math library answers: not the same everywhere.
/// (`sqrt` and `mul_add` are exact by the standard and stay allowed.)
const PLATFORM_MATH: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "exp2",
    "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "powi", "hypot", "cbrt",
];

/// The lines of `source` that break the purity of a `domain_*` crate, as
/// `(line number, what is wrong)`. Comments and the test module are not looked at:
/// a test may time itself or read a file.
#[must_use]
pub fn offences(source: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut marker = false;
    for (number, line) in source.lines().enumerate() {
        if marker && line.starts_with("mod tests") {
            break;
        }
        marker = line.starts_with("#[cfg(test)]");
        let code = line.split("//").next().unwrap_or(line);
        for ambient in AMBIENT {
            if code.contains(ambient) {
                found.push((
                    number.saturating_add(1),
                    format!("{ambient} (no I/O, clock or environment)"),
                ));
            }
        }
        for unordered in UNORDERED {
            if code.contains(unordered) {
                found.push((
                    number.saturating_add(1),
                    format!("{unordered} (its order is random: use BTreeMap or BTreeSet)"),
                ));
            }
        }
        for function in PLATFORM_MATH {
            // As a method (`x.sin()`) or by its path (`f32::sin(x)`).
            if code.contains(&format!(".{function}(")) || code.contains(&format!("::{function}(")) {
                found.push((
                    number.saturating_add(1),
                    format!(".{function}() (platform math differs from machine to machine)"),
                ));
            }
        }
    }
    found
}

fn sources_in(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources_in(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The source files of every `domain_*` crate below `workspace_root`.
#[must_use]
pub fn pure_sources(workspace_root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(crates) = fs::read_dir(workspace_root.join("crates")) else { return found };
    for krate in crates.flatten() {
        if krate.file_name().to_string_lossy().starts_with("domain_") {
            sources_in(&krate.path().join("src"), &mut found);
        }
    }
    found.sort();
    found
}

/// Every breach of purity in the `domain_*` crates, one human-readable line each.
#[must_use]
pub fn breaches(workspace_root: &Path) -> Vec<String> {
    pure_sources(workspace_root)
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).unwrap_or_default();
            let shown = path.strip_prefix(workspace_root).unwrap_or(path).display().to_string();
            offences(&source)
                .into_iter()
                .map(move |(line, what)| format!("{shown}:{line}: {what}"))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_files_and_platform_math_are_found_with_their_line() {
        let source =
            "use std::time::Instant;\nfn f(x: f32) -> f32 {\n    x.sin() + x.powf(2.0)\n}\n";
        let found = offences(source);
        let lines: Vec<usize> = found.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [1, 3, 3], "the clock in line 1, two functions in line 3: {found:?}");
        assert!(found[0].1.contains("std::time"), "names what it found: {found:?}");
        assert!(found[1].1.contains(".sin()"), "names the function: {found:?}");
        assert_eq!(offences("let dir = std::fs::read_dir(\".\");").len(), 1, "files are I/O");
        assert_eq!(offences("let y = f32::sin(x);").len(), 1, "a function by its path");
        let hashed = offences("use std::collections::HashMap;\nlet seen = HashSet::new();");
        assert_eq!(hashed.len(), 2, "collections of random order: {hashed:?}");
        assert_eq!(offences("let kept = BTreeMap::new();"), [], "the ordered ones are fine");
    }

    #[test]
    fn exact_arithmetic_comments_and_tests_are_left_alone() {
        let fine = "fn f(x: f32) -> f32 {\n    x.sqrt().mul_add(2.0, 1.0).min(3.0).signum()\n}\n";
        assert_eq!(offences(fine), [], "sqrt, mul_add, min and signum are exact");
        assert_eq!(offences("// never x.sin() here\n/// nor std::time\n"), [], "comments");
        let tested = "fn f() {}\n\n#[cfg(test)]\nmod tests {\n    use std::time::Instant;\n}\n";
        assert_eq!(offences(tested), [], "a test may look at the clock");
        let early = "#[cfg(test)]\nmod witness;\nuse std::env;\n";
        assert_eq!(
            offences(early).len(),
            1,
            "only the test module ends the look, not any cfg(test)"
        );
        assert_eq!(offences("let single = x.single();"), [], "a name that only starts alike");
    }

    #[test]
    fn only_the_pure_crates_are_looked_at() {
        let sources = pure_sources(&crate::workspace_root());
        assert!(sources.len() > 20, "the domain crates have sources: {}", sources.len());
        assert!(
            sources.iter().all(|path| path.to_string_lossy().contains("domain_")),
            "nothing but domain crates"
        );
    }
}
