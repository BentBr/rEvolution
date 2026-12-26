---
name: crate-domain-prng
description: Use when touching crates/domain_prng or anything random - seeding, drawing random numbers, mutation noise, spawn positions. Symptoms - wanting the rand crate, a seed that no longer replays the same run, a failing golden-value test, needing a normal distribution.
paths:
  - "crates/domain_prng/**"
---

# crate-domain-prng (`domain_prng`)

The only source of randomness in the game: a hand-rolled xoshiro256++ seeded through
SplitMix64, in `crates/domain_prng/src/lib.rs`.

| Method | Returns |
|---|---|
| `Prng::from_seed(u64)` | A stream. Same seed, same stream, on every platform. |
| `next_u64()` | Raw 64 bits. |
| `unit()` | Uniform `f32` in `[0, 1)` (24 random bits, exact in f32). |
| `range(low, high)` | Uniform in `[low, high)`. |
| `below(bound)` | Uniform whole number in `0..bound`. |
| `chance(p)` | `true` with probability `p`. |
| `bell()` | Mean 0, variance 1, bounded to about +-3.46 (sum of four uniforms). |
| `fork()` | An independent stream derived from this one. |

## Why hand-rolled

Reproducibility is a product promise (same seed + settings = same history). A dependency could
change its stream in an upgrade; this cannot. Do **not** replace it with `rand`.

## Invariants

- **The stream is frozen.** Two tests pin it: the published xoshiro256++ reference vector for
  state `[1, 2, 3, 4]`, and golden values for seed 0. If either fails you changed the generator -
  that invalidates every recorded seed. Only do that deliberately, together with a save-format
  version bump (see `docs/concept/12-open-questions.md`).
- **`bell` uses no `ln`/`cos`.** Box-Muller would call the platform math library. The
  Irwin-Hall sum is deterministic, and bounded tails suit mutation steps.
- **Consumption order is part of the result.** Adding, removing or reordering a `prng` call
  anywhere in the domain changes every history. That is fine during development, but say so in
  the change, and never do it "in passing".
- A `Prng` is always passed in as `&mut Prng`. No global, no thread-local, no `Default`.

## Adding a distribution

Build it from `unit()` with basic arithmetic only, bound its output, and test range plus a
statistical property (mean/variance over many samples) with a fixed seed.
