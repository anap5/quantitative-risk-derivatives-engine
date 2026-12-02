use std::f64::consts::PI;

fn normal_pdf(x: f64) -> f64 {
    let denominator = (2.0 * PI).sqrt();

    (-0.5 * x * x).exp() / denominator
}

pub fn parametric_expected_shortfall(
    portfolio_value: f64,
    expected_return: f64,
    volatility: f64,
    z_score: f64,
    confidence_level: f64,
) -> f64 {
    let density = normal_pdf(z_score);

    portfolio_value * (volatility * density / (1.0 - confidence_level) - expected_return)
}

pub fn historical_expected_shortfall(
    returns: &[f64],
    portfolio_value: f64,
    confidence_level: f64,
) -> f64 {
    let mut losses: Vec<f64> = returns.iter().map(|r| -portfolio_value * r).collect();

    losses.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let n = losses.len();

    let index = (confidence_level * n as f64).ceil() as usize - 1;

    let var = losses[index];

    let tail_losses: Vec<f64> = losses.into_iter().filter(|loss| *loss >= var).collect();

    tail_losses.iter().sum::<f64>() / tail_losses.len() as f64
}
