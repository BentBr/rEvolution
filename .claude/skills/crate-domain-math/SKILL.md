---
name: crate-domain-math
description: Use when touching crates/domain_math - Vec2, Rect, or integer/float conversion (ratio, count). Symptoms - needing vector math in a domain crate, a clippy as_conversions or arithmetic_side_effects hit on geometry, wanting sin/cos/sqrt/hypot in simulation code.
paths:
  - "crates/domain_math/**"
---

# crate-domain-math (`domain_math`)

The bottom of the dependency graph: a tiny deterministic 2D kernel. No dependencies.
Everything lives in `crates/domain_math/src/lib.rs`.

| Item | Purpose |
|---|---|
| `Vec2 { x, y }` | Point or displacement. `+x` east, `+y` north. `plus`, `scaled`, `ZERO`. |
| `Rect` | Axis-aligned, edge-inclusive. `new` accepts corners in any order. `contains`, `center`, `at(u, v)`, `width`, `height`. |
| `ratio(n, d) -> f32` | The one integer-to-float door. `0.0` for a zero denominator. |
| `count(len) -> u32` | `usize` to `u32`, saturating. |

## Invariants

- **Platform-identical results.** Only `+ - * /`, comparisons, `min`/`max`, `mul_add`. Never
  add `sin`, `cos`, `ln`, `powf`, `hypot` or anything else backed by the platform math
  library: a last-bit difference between macOS and Windows forks a 10 000-generation history.
  If a feature seems to need one, raise it instead of adding it.
- **No operator overloads.** `Vec2` has named methods, not `impl Add`. That keeps
  `clippy::arithmetic_side_effects` meaningful and avoids an allow-list in `clippy.toml`.
- **`ratio` is the only `as` cast** in the domain crates (it carries the `#[expect]`). Need a
  float from a count elsewhere? Call `ratio`, do not add another cast.
- Everything is `const fn` where the compiler allows it; clippy's `missing_const_for_fn` insists.

## Adding to it

Add only what two or more domain crates need. Geometry specific to habitats belongs in
`crate-domain-habitat`. Every new function gets tests for the boundary cases (zero, negative,
swapped corners, NaN where relevant).
