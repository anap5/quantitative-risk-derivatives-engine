pub const Z_95: f64 = 1.644854;
pub const Z_99: f64 = 2.326348;

pub fn parametric_var(
    portfolio_value: f64,
    expected_return: f64,
    volatility: f64,
    z_score: f64,
) -> f64 {
    portfolio_value * (z_score * volatility - expected_return)
}

pub fn historical_var(returns: &[f64], portfolio_value: f64, confidence_level: f64) -> f64 {
    let mut losses: Vec<f64> = returns.iter().map(|r| -portfolio_value * r).collect();

    losses.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let n = losses.len();

    let index = (confidence_level * n as f64).ceil() as usize - 1;

    losses[index]
}
