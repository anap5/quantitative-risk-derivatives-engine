use rand::{SeedableRng, rngs::StdRng};
use rand_distr::{Distribution, StandardNormal};

#[derive(Debug)]
pub struct MonteCarloRiskResult {
    pub var: f64,
    pub expected_shortfall: f64,
}

pub fn monte_carlo_var_es(
    portfolio_value: f64,
    expected_return: f64,
    volatility: f64,
    confidence_level: f64,
    simulations: usize,
) -> MonteCarloRiskResult {
    assert!(simulations > 0, "Number of simulations must be positive");

    assert!(
        confidence_level > 0.0 && confidence_level < 1.0,
        "Confidence level must be between 0 and 1"
    );

    let mut rng = StdRng::seed_from_u64(42);

    let mut losses = Vec::with_capacity(simulations);

    for _ in 0..simulations {
        let z: f64 = StandardNormal.sample(&mut rng);

        let portfolio_return = expected_return + volatility * z;

        let loss = -portfolio_value * portfolio_return;

        losses.push(loss);
    }

    losses.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let index = (confidence_level * simulations as f64).ceil() as usize - 1;

    let var = losses[index];

    let tail = &losses[index..];

    let expected_shortfall = tail.iter().sum::<f64>() / tail.len() as f64;

    MonteCarloRiskResult {
        var,
        expected_shortfall,
    }
}
