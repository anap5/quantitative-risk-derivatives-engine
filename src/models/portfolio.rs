#[derive(Debug)]
pub struct Portfolio {
    pub weights: Vec<f64>,
    pub expected_returns: Vec<f64>,
    pub covariance_matrix: Vec<Vec<f64>>,
}

pub fn expected_return(portfolio: &Portfolio) -> f64 {
    portfolio
        .weights
        .iter()
        .zip(portfolio.expected_returns.iter())
        .map(|(w, r)| w * r)
        .sum()
}

pub fn variance(portfolio: &Portfolio) -> f64 {
    let n = portfolio.weights.len();
    let mut result = 0.0;

    for i in 0..n {
        for j in 0..n {
            result +=
                portfolio.weights[i] * portfolio.weights[j] * portfolio.covariance_matrix[i][j];
        }
    }

    result
}

pub fn volatility(portfolio: &Portfolio) -> f64 {
    variance(portfolio).sqrt()
}
