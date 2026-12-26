//! Heredity: alleles, genes, genomes and mutation.
//!
//! A [`Genome`] is everything an Evoly inherits. It has two chromosomes:
//! the *motor programme* (a sequence of [`MotorGene`]s, played back over the
//! lifespan) and the [`Temperament`] (scalar traits). Every heritable value is
//! an [`Allele`] in `0..=1`, so one mutation operator covers the whole genome.

mod allele;
mod deletion;
mod genome;
mod growth;
mod impact;
mod mutation;
mod schedule;

pub use allele::Allele;
pub use genome::{Genome, LocusCount, MotorGene, Temperament};
pub use growth::{Burst, Growth};
pub use impact::TraitImpact;
pub use mutation::MutationConfig;
pub use schedule::Schedule;
