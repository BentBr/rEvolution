---
name: crate-domain-selection
description: Use when touching crates/domain_selection - Reproduction settings (carrying capacity, max brood, mutation), brood_sizes (who gets how many children) or offspring. Symptoms - population exceeding capacity, unfair or surprising brood sizes, changing the selection algorithm, heirs/elitism, population growth after a crash.
paths:
  - "crates/domain_selection/**"
---

# crate-domain-selection (`domain_selection`)

From one generation's survivors to the next population. Depends on genetics and prng. All in
`crates/domain_selection/src/lib.rs`. Concept: `docs/concept/05-selection-and-reproduction.md`
(read it before changing the algorithm - it records why the alternatives were rejected).

## The algorithm

```
target      = min(K, survivors * max_brood)
base        = target / survivors
remainder   = target % survivors
brood(rank) = base + 1 for the `remainder` fittest, else base
```

A mutating child is `parent.mutated(mutation).grown(growth).pruned(deletion)` - in that
order, which is the order of the random draws. The `mutation` is the experiment's with its
step scaled by the parent's erraticism: `mutation.of_parent(parent erraticism,
Reproduction::erraticism)` - 0.5x for a calm parent to 1.5x for an erratic one where
`Reproduction::erraticism` (the weight, default 1.0) is 1; unchanged where it is 0. It draws
nothing extra. `Reproduction::deletion` is the chance to
lose a gene (0 = off, draws nothing).

`offspring(parents, rules, prng)`: per parent, the first child is `parent.mutated(..)`, the
second (`HEIR`) is its **heir** (exact clone), every further child mutates again. `parents` must already be ranked fittest first -
`domain_simulation` delivers them that way.

## Invariants (each has a test)

- The next generation never exceeds the carrying capacity.
- Brood sizes differ by at most one: survival is binary, so shares are equal.
- **The new first:** a survivor with one child leaves a mutated one, so a full habitat keeps
  evolving; with two or more children one of them is the exact heir. A working genome can
  therefore be lost to mutation when its carrier has a single child - that is decided, see
  the concept.
- No survivors -> no offspring. Recolonisation is `domain_experiment`'s decision, not this crate's.
- Deterministic per seed.

## Changing the algorithm

This is the heart of "does evolution work", so:

1. Update the concept file first, including why.
2. Keep or consciously replace each invariant above.
3. Re-run `cargo test -p domain_experiment --test evolution` - it proves populations still
   adapt on every habitat - and `cargo run -p game_app --release -- --headless 1000` on each
   habitat to see the effect in numbers.

Do **not** introduce a graded fitness score based on distance to the refuge: it contradicts
the game's core rule (see anti-goals in `docs/concept/01-vision.md`).
