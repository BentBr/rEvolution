---
name: rust-foundations
description: "The rules every Rust change in rEvolution must follow - the strict lint regime (pedantic + nursery at deny, no unwrap/expect/panic/indexing/as/unchecked arithmetic, #[expect] instead of #[allow]), the determinism contract, how tests are written, and the gate commands. Load before writing or reviewing any Rust in this repository, or when a clippy error is unclear."
---

# Rust foundations

## The gate

```bash
./scripts/gate.sh          # fmt + clippy + tests + machete + file size  (rdt gate)
./scripts/gate.sh quick    # fmt + clippy                                (rdt lint)
cargo test -p <crate>      # one crate while iterating
./scripts/coverage.sh all  # coverage with threshold                      (rdt coverage)
```

Who runs it, the clippy command line, exit codes and where local `cargo` is allowed: the
"Gates" and "Running things" sections of `CLAUDE.md`. Run `cargo fmt --all` before the gate,
and never two cargo commands at once.

## Lint regime

Denied outside tests: `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `dbg!`,
`println!`/`eprintln!`, indexing and slicing (`a[i]`), `as` conversions, unchecked integer
arithmetic, unrelated shadowing, `unsafe`. Plus all of clippy `pedantic` and `nursery`.

What to write instead:

| Instead of | Write |
|---|---|
| `x.unwrap()` | `?`, `let ... else`, `map_or`, `unwrap_or`, `ok_or` |
| `a[i]` | `a.get(i)`, iterators, `first()`/`last()` |
| `a + b` on integers | `saturating_add`, `checked_div(..).unwrap_or(0)` |
| `n as f32` | `domain_math::ratio(n, d)` - the one sanctioned cast |
| `x as u32` | `u32::try_from(x).unwrap_or(..)`, `u64::from(x)` |
| `a * b + c` on floats | `a.mul_add(b, c)` |
| `println!` | `writeln!(out, ..)?` to a passed-in `impl Write` |
| `match x { .., _ => }` on our enums | list every variant |

Suppressing a lint: **`#[allow]` is itself denied.** Use
`#[expect(clippy::the_lint, reason = "why it cannot be fixed")]`. An `expect` that stops
firing is an error, so suppressions cannot go stale. Fix the code first; apart from the
module-level `needless_pass_by_value` of the Bevy plugin files there are five expects in
the whole workspace and each new one needs a real reason.

Also: `#[must_use]` on pure getters and constructors; `const fn` wherever the compiler allows
(clippy insists); `pub(crate)` rather than `pub` for anything not exported; every public type
derives `Debug`.

Lints that bite again and again:

| Lint | What it wants |
|---|---|
| `shadow_unrelated` | a new name - also for a closure parameter named like a later binding, and for a second `let effects` in one test |
| `unused_qualifications` | `HabitatId`, not `domain_habitat::HabitatId`, once it is imported |
| `too_many_lines` | a function of at most 100 lines: extract a helper |
| `wrong_self_convention` | no `to_*` taking `&mut self`: name it for what it does |
| `too_long_first_doc_paragraph` | one short first sentence, a blank `///`, then the rest |
| `literal_string_with_formatting_args` | `{name}` in a plain string: in a test of patterns, an `#[expect]` with the reason |
| `dead_code` | an enum variant nobody builds yet: build its use in the same change |

Float arithmetic is allowed (the simulation needs it). Float *comparison* with `==` is fine
only for values that were never computed; otherwise compare with a tolerance.

## Determinism contract (domain crates)

Same inputs -> same result on every machine. So in `domain_*`:

- no `sin`/`cos`/`ln`/`powf`/`hypot` or any other function of the platform's math library;
  only `+ - * /`, `mul_add`, `clamp`, `min`/`max` (`sqrt` is exact and allowed);
- randomness only via a `&mut domain_prng::Prng` parameter;
- no `Instant::now`, `SystemTime::now`, `chrono::Local::now`, `std::env::var` (banned in
  `clippy.toml`; the two exceptions are in `game_app`: the stamp of an unlocked achievement
  and the seed of a new experiment);
- no `HashMap`/`HashSet`, and no result that depends on threads;
- no `std::fs`/`net`/`process`/`thread`/`time`/`env`, and from outside the workspace only
  `serde` (`rayon` for the simulation, `toml` for the texts).

`cargo test -p arch_tests` reads the sources and the dependencies of every `domain_*`
crate for these (`crates/arch_tests/src/purity.rs`, `crates/arch_tests/src/rules.rs`).

## Tests

- **Every code change ships with tests**: the main path plus the important boundary and error
  cases. A bug fix includes a test that fails without the fix.
- Unit tests: `#[cfg(test)] mod tests` at the bottom of the file. Integration tests: `tests/`
  in the crate. Repository rules: `crates/arch_tests`.
- **Every assertion needs a message** (`missing_assert_message` is denied): say what should be
  true, so a failure reads as a sentence.
- Tests may `unwrap`/`expect`/index/panic (allowances in `clippy.toml`); the arithmetic and
  cast lints still apply in tests.
- Test names are sentences: `a_missing_file_is_no_save_not_an_error`.
- Assert **properties** of evolution, not exact numbers, unless the point of the test is to
  pin a value (PRNG golden values).
- Removing a test is only legitimate together with the behaviour it covers, or when a
  broader check replaces it - and the commit says which.

## Files and dependencies

- Source files: soft limit 300 lines, hard 500, test module excluded (`scripts/check-file-size.sh`:
  a file counts up to the `#[cfg(test)]` directly above `mod tests`).
  A file near the limit wants to be two modules.
- Dependencies are declared once in `[workspace.dependencies]`; crates use `name.workspace = true`.
  `cargo machete` fails the gate on an unused one. A changed dependency means a `Cargo.lock`
  change in the same commit.
- Which crate may depend on which: `crates/arch_tests/src/rules.rs`.

## Commits

See the `git` skill.
