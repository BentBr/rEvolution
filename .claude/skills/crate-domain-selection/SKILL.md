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

`offspring(parents, rules, prng)`: per parent, the first child is its **heir** (exact clone),
every further child is `parent.mutated(..)`. `parents` must already be ranked fittest first -
`domain_simulation` delivers them that way.

## Invariants (each has a test)

- The next generation never exceeds the carrying capacity.
- Brood sizes differ by at most one: survival is binary, so shares are equal.
- **Heirs:** a genome is only ever removed by the cull, never by reproduction.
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
