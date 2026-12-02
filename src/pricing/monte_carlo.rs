use crate::models::option::{EuropeanOption, OptionKind};
use rand::{SeedableRng, rngs::StdRng};
use rand_distr::{Distribution, StandardNormal};

#[derive(Debug)]
pub struct MonteCarloResult {
    pub price: f64,
    pub standard_error: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
}

pub fn monte_carlo(
    option: &EuropeanOption,
    simulations: usize,
    kind: OptionKind,
) -> MonteCarloResult {
    let mut rng = StdRng::seed_from_u64(42);

    let drift = (option.rate - 0.5 * option.volatility.powi(2)) * option.maturity;

    let diffusion = option.volatility * option.maturity.sqrt();

    let discount = (-option.rate * option.maturity).exp();

    let mut sum_payoff = 0.0;
    let mut sum_squared_payoff = 0.0;

    for _ in 0..simulations {
        let z: f64 = StandardNormal.sample(&mut rng);

        let stock_price = option.spot * (drift + diffusion * z).exp();

        let payoff = match kind {
            OptionKind::Call => (stock_price - option.strike).max(0.0),

            OptionKind::Put => (option.strike - stock_price).max(0.0),
        };

        sum_payoff += payoff;
        sum_squared_payoff += payoff * payoff;
    }

    let n = simulations as f64;

    let mean_payoff = sum_payoff / n;

    let variance = (sum_squared_payoff - n * mean_payoff * mean_payoff) / (n - 1.0);

    let price = discount * mean_payoff;

    let standard_error = discount * (variance / n).sqrt();

    let margin = 1.96 * standard_error;

    MonteCarloResult {
        price,
        standard_error,
        ci_lower: price - margin,
        ci_upper: price + margin,
    }
}
