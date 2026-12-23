//! Seeded pseudo random number generator (xoshiro256++ seeded via `SplitMix64`).
//!
//! Hand-rolled on purpose: integer-only state transitions and no `libm` calls,
//! so a seed replays the same evolution bit-for-bit on every platform and no
//! dependency upgrade can silently change the random stream.

use domain_math::ratio;
use serde::{Deserialize, Serialize};

/// Number of random bits used for a unit float: f32 represents 2^24 exactly.
const UNIT_BITS: u32 = 1 << 24;
/// `sqrt(3)`: scales the sum of four centred uniforms to unit variance.
const SQRT_3: f32 = 1.732_050_8;

/// Deterministic random stream. Clone it to replay; [`Prng::fork`] to branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prng {
    state: [u64; 4],
}

const fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mixed = (*state ^ (*state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mixed_again = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed_again ^ (mixed_again >> 31)
}

impl Prng {
    #[must_use]
    pub const fn from_seed(seed: u64) -> Self {
        let mut mixer = seed;
        Self {
            state: [
                splitmix(&mut mixer),
                splitmix(&mut mixer),
                splitmix(&mut mixer),
                splitmix(&mut mixer),
            ],
        }
    }

    pub const fn next_u64(&mut self) -> u64 {
        let [s0, s1, s2, s3] = self.state;
        let result = s0.wrapping_add(s3).rotate_left(23).wrapping_add(s0);
        let shifted = s1 << 17;
        let mixed_two = s2 ^ s0;
        let mixed_three = s3 ^ s1;
        self.state =
            [s0 ^ mixed_three, s1 ^ mixed_two, mixed_two ^ shifted, mixed_three.rotate_left(45)];
        result
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        let bits = u32::try_from(self.next_u64() >> 40).unwrap_or(0);
        ratio(bits, UNIT_BITS)
    }

    /// Uniform in `[low, high)`.
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        (high - low).mul_add(self.unit(), low)
    }

    /// A whole number in `0..bound`; `0` when `bound` is `0`.
    ///
    /// Integer arithmetic only, so it is the same on every machine. The remainder
    /// favours low numbers by less than one part in four billion.
    pub fn below(&mut self, bound: u32) -> u32 {
        let drawn = self.next_u64().checked_rem(u64::from(bound)).unwrap_or(0);
        u32::try_from(drawn).unwrap_or(0)
    }

    /// `true` with the given probability (`<= 0` never, `>= 1` always).
    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }

    /// Bell-shaped sample with mean 0 and variance 1, bounded to about ±3.46.
    ///
    /// Sum of four uniforms (Irwin-Hall) instead of Box-Muller: no `ln`/`cos`,
    /// so it stays platform-independent. Bounded tails suit mutation steps.
    pub fn bell(&mut self) -> f32 {
        let sum = self.unit() + self.unit() + self.unit() + self.unit();
        (sum - 2.0) * SQRT_3
    }

    /// An independent stream derived from this one.
    #[must_use]
    pub const fn fork(&mut self) -> Self {
        Self::from_seed(self.next_u64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_replays_the_same_stream() {
        let mut a = Prng::from_seed(42);
        let mut b = Prng::from_seed(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64(), "streams with equal seeds must match");
        }
    }

    #[test]
    fn matches_the_published_xoshiro256_plus_plus_reference() {
        // Reference vector of xoshiro256++ for state [1, 2, 3, 4] (as used by the
        // reference C implementation's test and the `rand_xoshiro` crate).
        let mut prng = Prng { state: [1, 2, 3, 4] };
        let first = [prng.next_u64(), prng.next_u64(), prng.next_u64(), prng.next_u64()];
        assert_eq!(
            first,
            [41_943_041, 58_720_359, 3_588_806_011_781_223, 3_591_011_842_654_386],
            "xoshiro256++ reference output"
        );
    }

    #[test]
    fn stream_is_pinned_across_platforms_and_versions() {
        // Golden values: changing the generator silently would invalidate every
        // recorded seed. Update only together with a deliberate format bump.
        let mut prng = Prng::from_seed(0);
        let first = [prng.next_u64(), prng.next_u64(), prng.next_u64()];
        assert_eq!(
            first,
            [0x5317_5d61_490b_23df, 0x61da_6f3d_c380_d507, 0x5c0f_df91_ec9a_7bfc],
            "xoshiro256++ seeded by SplitMix64(0) reference output"
        );
    }

    #[test]
    fn different_seeds_diverge() {
        assert_ne!(Prng::from_seed(1).next_u64(), Prng::from_seed(2).next_u64(), "seeds 1 and 2");
    }

    #[test]
    fn unit_stays_in_half_open_interval() {
        let mut prng = Prng::from_seed(7);
        for _ in 0..10_000 {
            let value = prng.unit();
            assert!((0.0..1.0).contains(&value), "unit() produced {value}");
        }
    }

    #[test]
    fn range_respects_bounds() {
        let mut prng = Prng::from_seed(9);
        for _ in 0..1_000 {
            let value = prng.range(-3.0, 5.0);
            assert!((-3.0..5.0).contains(&value), "range() produced {value}");
        }
    }

    #[test]
    fn chance_extremes_are_certain() {
        let mut prng = Prng::from_seed(3);
        assert!((0..100).all(|_| !prng.chance(0.0)), "probability 0 never fires");
        assert!((0..100).all(|_| prng.chance(1.0)), "probability 1 always fires");
    }

    #[test]
    fn bell_is_centred_with_unit_variance() {
        let mut prng = Prng::from_seed(11);
        let samples: Vec<f32> = (0..20_000).map(|_| prng.bell()).collect();
        let n = ratio(1, 1) * 20_000.0;
        let mean = samples.iter().sum::<f32>() / n;
        let variance = samples.iter().map(|s| (s - mean) * (s - mean)).sum::<f32>() / n;
        assert!(mean.abs() < 0.05, "mean {mean}");
        assert!((variance - 1.0).abs() < 0.05, "variance {variance}");
        assert!(samples.iter().all(|s| s.abs() < 3.5), "samples are bounded");
    }

    #[test]
    fn fork_is_independent_of_parent() {
        let mut parent = Prng::from_seed(5);
        let mut child = parent.fork();
        assert_ne!(parent.next_u64(), child.next_u64(), "fork must not mirror the parent");
    }

    #[test]
    fn below_stays_under_its_bound_and_reaches_every_number() {
        let mut prng = Prng::from_seed(3);
        let mut seen = [0_u32; 5];
        for _ in 0..5000 {
            let drawn = prng.below(5);
            assert!(drawn < 5, "{drawn} is not below 5");
            seen[usize::try_from(drawn).unwrap()] += 1;
        }
        assert!(seen.iter().all(|count| (850..=1150).contains(count)), "evenly spread: {seen:?}");
        assert_eq!(prng.below(1), 0, "below one there is only zero");
        assert_eq!(prng.below(0), 0, "an empty range gives zero instead of failing");
        assert_eq!(
            Prng::from_seed(8).below(1000),
            Prng::from_seed(8).below(1000),
            "the same seed draws the same number"
        );
    }
}
