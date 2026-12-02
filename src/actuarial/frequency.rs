use rand::Rng;
use rand_distr::{Distribution, Poisson};

pub fn sample_claim_count<R: Rng + ?Sized>(lambda: f64, rng: &mut R) -> usize {
    assert!(lambda > 0.0, "Lambda must be positive");

    let distribution = Poisson::new(lambda).expect("Invalid Poisson parameter");

    distribution.sample(rng) as usize
}
