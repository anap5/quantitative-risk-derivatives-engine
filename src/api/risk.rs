use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::models::portfolio::{Portfolio, expected_return, variance, volatility};

use crate::risk::var::{Z_95, Z_99, historical_var, parametric_var};

use crate::risk::expected_shortfall::{
    historical_expected_shortfall, parametric_expected_shortfall,
};

use crate::risk::monte_carlo::monte_carlo_var_es;

#[derive(Debug, Deserialize)]
pub struct RiskRequest {
    pub portfolio_value: f64,

    pub weights: Vec<f64>,
    pub expected_returns: Vec<f64>,
    pub covariance_matrix: Vec<Vec<f64>>,

    pub historical_returns: Vec<f64>,

    pub confidence_level: f64,
    pub monte_carlo_simulations: usize,
}

#[derive(Debug, Serialize)]
pub struct RiskResponse {
    pub expected_return_annual: f64,
    pub variance_annual: f64,
    pub volatility_annual: f64,

    pub expected_return_daily: f64,
    pub volatility_daily: f64,

    pub parametric_var: f64,
    pub parametric_es: f64,

    pub historical_var: f64,
    pub historical_es: f64,

    pub monte_carlo_var: f64,
    pub monte_carlo_es: f64,
}

pub async fn analyze_risk(
    Json(request): Json<RiskRequest>,
) -> Result<Json<RiskResponse>, (StatusCode, String)> {
    let n = request.weights.len();

    if n == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Portfolio cannot be empty".to_string(),
        ));
    }

    if request.expected_returns.len() != n {
        return Err((
            StatusCode::BAD_REQUEST,
            "Weights and expected returns must have the same length".to_string(),
        ));
    }

    if request.covariance_matrix.len() != n {
        return Err((
            StatusCode::BAD_REQUEST,
            "Covariance matrix has invalid size".to_string(),
        ));
    }

    for row in &request.covariance_matrix {
        if row.len() != n {
            return Err((
                StatusCode::BAD_REQUEST,
                "Covariance matrix must be square".to_string(),
            ));
        }
    }

    if request.historical_returns.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Historical returns cannot be empty".to_string(),
        ));
    }

    if request.portfolio_value <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Portfolio value must be positive".to_string(),
        ));
    }

    if request.monte_carlo_simulations == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Monte Carlo simulations must be positive".to_string(),
        ));
    }

    let weights_sum: f64 = request.weights.iter().sum();

    if (weights_sum - 1.0).abs() > 1e-6 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Portfolio weights must sum to 1".to_string(),
        ));
    }

    let z_score = if (request.confidence_level - 0.95).abs() < 1e-8 {
        Z_95
    } else if (request.confidence_level - 0.99).abs() < 1e-8 {
        Z_99
    } else {
        return Err((
            StatusCode::BAD_REQUEST,
            "Confidence level must be 0.95 or 0.99".to_string(),
        ));
    };

    let portfolio = Portfolio {
        weights: request.weights,
        expected_returns: request.expected_returns,
        covariance_matrix: request.covariance_matrix,
    };

    let annual_return = expected_return(&portfolio);
    let annual_variance = variance(&portfolio);
    let annual_volatility = volatility(&portfolio);

    let trading_days: f64 = 252.0;

    let daily_return = annual_return / trading_days;
    let daily_volatility = annual_volatility / trading_days.sqrt();

    let param_var = parametric_var(
        request.portfolio_value,
        daily_return,
        daily_volatility,
        z_score,
    );

    let param_es = parametric_expected_shortfall(
        request.portfolio_value,
        daily_return,
        daily_volatility,
        z_score,
        request.confidence_level,
    );

    let hist_var = historical_var(
        &request.historical_returns,
        request.portfolio_value,
        request.confidence_level,
    );

    let hist_es = historical_expected_shortfall(
        &request.historical_returns,
        request.portfolio_value,
        request.confidence_level,
    );

    let mc = monte_carlo_var_es(
        request.portfolio_value,
        daily_return,
        daily_volatility,
        request.confidence_level,
        request.monte_carlo_simulations,
    );

    let response = RiskResponse {
        expected_return_annual: annual_return,
        variance_annual: annual_variance,
        volatility_annual: annual_volatility,

        expected_return_daily: daily_return,
        volatility_daily: daily_volatility,

        parametric_var: param_var,
        parametric_es: param_es,

        historical_var: hist_var,
        historical_es: hist_es,

        monte_carlo_var: mc.var,
        monte_carlo_es: mc.expected_shortfall,
    };

    Ok(Json(response))
}
