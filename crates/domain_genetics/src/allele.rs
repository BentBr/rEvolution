//! The value at one locus.

use domain_prng::Prng;

/// A heritable value, always within `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Allele(f32);

impl Allele {
    pub const MIN: Self = Self(0.0);
    pub const MAX: Self = Self(1.0);

    /// Clamps into `0..=1`; `NaN` becomes the neutral midpoint.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        if value.is_nan() { Self(0.5) } else { Self(value.clamp(0.0, 1.0)) }
    }

    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }

    #[must_use]
    pub fn random(prng: &mut Prng) -> Self {
        Self::new(prng.unit())
    }

    /// This allele shifted by `delta`, clamped back into range.
    #[must_use]
    pub const fn nudged(self, delta: f32) -> Self {
        Self::new(self.0 + delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_clamps_and_neutralises_nan() {
        assert_eq!(Allele::new(-0.3), Allele::MIN, "below range clamps to 0");
        assert_eq!(Allele::new(1.7), Allele::MAX, "above range clamps to 1");
        assert_eq!(Allele::new(f32::NAN), Allele::new(0.5), "NaN becomes neutral");
    }

    #[test]
    fn nudged_stays_in_range() {
        assert_eq!(Allele::new(0.9).nudged(0.5), Allele::MAX, "nudge past the top clamps");
        assert_eq!(Allele::new(0.1).nudged(-0.5), Allele::MIN, "nudge past the bottom clamps");
        assert!((Allele::new(0.4).nudged(0.1).get() - 0.5).abs() < 1e-6, "in-range nudge adds");
    }

    #[test]
    fn random_is_in_range() {
        let mut prng = Prng::from_seed(1);
        assert!(
            (0..1_000).all(|_| (0.0..=1.0).contains(&Allele::random(&mut prng).get())),
            "random alleles in range"
        );
    }
}
