use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::models::option::{EuropeanOption, OptionKind};

use crate::pricing::black_scholes::{
    call_delta, call_price, call_rho, call_theta, gamma, put_delta, put_price, put_rho, put_theta,
    vega,
};

use crate::pricing::binomial::binomial_price;
use crate::pricing::implied_volatility::implied_vol_call;
use crate::pricing::monte_carlo::monte_carlo;

#[derive(Debug, Deserialize)]
pub struct DerivativesRequest {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub volatility: f64,
    pub maturity: f64,

    pub market_call_price: f64,

    pub binomial_steps: usize,
    pub monte_carlo_simulations: usize,
}

#[derive(Debug, Serialize)]
pub struct DerivativesResponse {
    pub call_price: f64,
    pub put_price: f64,

    pub call_delta: f64,
    pub put_delta: f64,
    pub gamma: f64,
    pub vega: f64,

    pub call_theta: f64,
    pub put_theta: f64,

    pub call_rho: f64,
    pub put_rho: f64,

    pub implied_volatility: f64,

    pub binomial_call: f64,
    pub binomial_put: f64,

    pub monte_carlo_call: f64,
    pub monte_carlo_put: f64,

    pub mc_call_standard_error: f64,
    pub mc_put_standard_error: f64,

    pub mc_call_ci_lower: f64,
    pub mc_call_ci_upper: f64,

    pub mc_put_ci_lower: f64,
    pub mc_put_ci_upper: f64,
}

pub async fn analyze_derivatives(
    Json(request): Json<DerivativesRequest>,
) -> Result<Json<DerivativesResponse>, (StatusCode, String)> {
    if request.spot <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Spot price must be positive".to_string(),
        ));
    }

    if request.strike <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Strike must be positive".to_string(),
        ));
    }

    if request.volatility <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Volatility must be positive".to_string(),
        ));
    }

    if request.maturity <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Maturity must be positive".to_string(),
        ));
    }

    if request.binomial_steps == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Binomial steps must be positive".to_string(),
        ));
    }

    if request.monte_carlo_simulations < 2 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Monte Carlo requires at least 2 simulations".to_string(),
        ));
    }

    let option = EuropeanOption {
        spot: request.spot,
        strike: request.strike,
        rate: request.rate,
        volatility: request.volatility,
        maturity: request.maturity,
    };

    let implied_volatility = implied_vol_call(
        &option,
        request.market_call_price,
        request.volatility,
        1e-8,
        100,
    )
    .map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            format!("Implied volatility error: {:?}", error),
        )
    })?;

    let binomial_call =
        binomial_price(&option, request.binomial_steps, OptionKind::Call).map_err(|error| {
            (
                StatusCode::BAD_REQUEST,
                format!("Binomial error: {:?}", error),
            )
        })?;

    let binomial_put =
        binomial_price(&option, request.binomial_steps, OptionKind::Put).map_err(|error| {
            (
                StatusCode::BAD_REQUEST,
                format!("Binomial error: {:?}", error),
            )
        })?;

    let mc_call = monte_carlo(&option, request.monte_carlo_simulations, OptionKind::Call);

    let mc_put = monte_carlo(&option, request.monte_carlo_simulations, OptionKind::Put);

    let response = DerivativesResponse {
        call_price: call_price(&option),
        put_price: put_price(&option),

        call_delta: call_delta(&option),
        put_delta: put_delta(&option),
        gamma: gamma(&option),
        vega: vega(&option),

        call_theta: call_theta(&option),
        put_theta: put_theta(&option),

        call_rho: call_rho(&option),
        put_rho: put_rho(&option),

        implied_volatility,

        binomial_call,
        binomial_put,

        monte_carlo_call: mc_call.price,
        monte_carlo_put: mc_put.price,

        mc_call_standard_error: mc_call.standard_error,
        mc_put_standard_error: mc_put.standard_error,

        mc_call_ci_lower: mc_call.ci_lower,
        mc_call_ci_upper: mc_call.ci_upper,

        mc_put_ci_lower: mc_put.ci_lower,
        mc_put_ci_upper: mc_put.ci_upper,
    };

    Ok(Json(response))
}
