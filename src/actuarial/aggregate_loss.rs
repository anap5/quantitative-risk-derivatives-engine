use rand::{SeedableRng, rngs::StdRng};

use crate::actuarial::frequency::sample_claim_count;

use crate::actuarial::severity::sample_claim_severity;

#[derive(Debug)]
pub struct AggregateLossResult {
    pub mean_loss: f64,
    pub standard_deviation: f64,
    pub var: f64,
    pub tvar: f64,
}

pub fn simulate_aggregate_loss(
    lambda: f64,
    severity_mu: f64,
    severity_sigma: f64,
    simulations: usize,
) -> Vec<f64> {
    assert!(simulations > 0, "Simulations must be positive");

    let mut rng = StdRng::seed_from_u64(42);

    let mut aggregate_losses = Vec::with_capacity(simulations);

    for _ in 0..simulations {
        let claim_count = sample_claim_count(lambda, &mut rng);

        let mut total_loss = 0.0;

        for _ in 0..claim_count {
            let severity = sample_claim_severity(severity_mu, severity_sigma, &mut rng);

            total_loss += severity;
        }

        aggregate_losses.push(total_loss);
    }

    aggregate_losses
}

use crate::actuarial::severity::{lognormal_mean, lognormal_variance};

pub fn theoretical_aggregate_mean(lambda: f64, severity_mu: f64, severity_sigma: f64) -> f64 {
    lambda * lognormal_mean(severity_mu, severity_sigma)
}

pub fn theoretical_aggregate_variance(lambda: f64, severity_mu: f64, severity_sigma: f64) -> f64 {
    let mean = lognormal_mean(severity_mu, severity_sigma);

    let variance = lognormal_variance(severity_mu, severity_sigma);

    lambda * (variance + mean.powi(2))
}

pub fn analyze_aggregate_losses(
    mut losses: Vec<f64>,
    confidence_level: f64,
) -> AggregateLossResult {
    assert!(!losses.is_empty());

    assert!(confidence_level > 0.0 && confidence_level < 1.0);

    let n = losses.len() as f64;

    let mean = losses.iter().sum::<f64>() / n;

    let variance = losses.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);

    let standard_deviation = variance.sqrt();

    losses.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let index = (confidence_level * losses.len() as f64).ceil() as usize - 1;

    let var = losses[index];

    let tail = &losses[index..];

    let tvar = tail.iter().sum::<f64>() / tail.len() as f64;

    AggregateLossResult {
        mean_loss: mean,
        standard_deviation,
        var,
        tvar,
    }
}
