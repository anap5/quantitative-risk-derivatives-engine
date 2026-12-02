use rand::Rng;
use rand_distr::{Distribution, LogNormal};

pub fn sample_claim_severity<R: Rng + ?Sized>(mu: f64, sigma: f64, rng: &mut R) -> f64 {
    assert!(sigma > 0.0, "Sigma must be positive");

    let distribution = LogNormal::new(mu, sigma).expect("Invalid lognormal parameters");

    distribution.sample(rng)
}

pub fn lognormal_mean(mu: f64, sigma: f64) -> f64 {
    (mu + 0.5 * sigma.powi(2)).exp()
}

pub fn lognormal_variance(mu: f64, sigma: f64) -> f64 {
    let sigma2 = sigma.powi(2);

    (sigma2.exp() - 1.0) * (2.0 * mu + sigma2).exp()
}

pub fn lognormal_parameters(mean: f64, standard_deviation: f64) -> (f64, f64) {
    assert!(mean > 0.0);
    assert!(standard_deviation > 0.0);

    let variance = standard_deviation.powi(2);

    let sigma_squared = (1.0 + variance / mean.powi(2)).ln();

    let sigma = sigma_squared.sqrt();

    let mu = mean.ln() - 0.5 * sigma_squared;

    (mu, sigma)
}
