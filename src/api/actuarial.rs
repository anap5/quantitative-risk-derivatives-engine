use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::actuarial::severity::lognormal_parameters;

use crate::actuarial::aggregate_loss::{
    analyze_aggregate_losses, simulate_aggregate_loss, theoretical_aggregate_mean,
    theoretical_aggregate_variance,
};

#[derive(Debug, Deserialize)]
pub struct ActuarialRequest {
    pub lambda: f64,

    pub average_claim: f64,
    pub claim_standard_deviation: f64,

    pub simulations: usize,
    pub confidence_level: f64,
}

#[derive(Debug, Serialize)]
pub struct ActuarialResponse {
    pub severity_mu: f64,
    pub severity_sigma: f64,

    pub theoretical_mean: f64,
    pub simulated_mean: f64,

    pub theoretical_standard_deviation: f64,
    pub simulated_standard_deviation: f64,

    pub var: f64,
    pub tvar: f64,
}

pub async fn analyze_actuarial(
    Json(request): Json<ActuarialRequest>,
) -> Result<Json<ActuarialResponse>, (StatusCode, String)> {
    if request.lambda <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Lambda must be positive".to_string(),
        ));
    }

    if request.average_claim <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Average claim must be positive".to_string(),
        ));
    }

    if request.claim_standard_deviation <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Claim standard deviation must be positive".to_string(),
        ));
    }

    if request.simulations < 2 {
        return Err((
            StatusCode::BAD_REQUEST,
            "At least 2 simulations are required".to_string(),
        ));
    }

    if request.confidence_level <= 0.0 || request.confidence_level >= 1.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Confidence level must be between 0 and 1".to_string(),
        ));
    }

    let (severity_mu, severity_sigma) =
        lognormal_parameters(request.average_claim, request.claim_standard_deviation);

    let theoretical_mean = theoretical_aggregate_mean(request.lambda, severity_mu, severity_sigma);

    let theoretical_variance =
        theoretical_aggregate_variance(request.lambda, severity_mu, severity_sigma);

    let losses = simulate_aggregate_loss(
        request.lambda,
        severity_mu,
        severity_sigma,
        request.simulations,
    );

    let result = analyze_aggregate_losses(losses, request.confidence_level);

    let response = ActuarialResponse {
        severity_mu,
        severity_sigma,

        theoretical_mean,
        simulated_mean: result.mean_loss,

        theoretical_standard_deviation: theoretical_variance.sqrt(),
        simulated_standard_deviation: result.standard_deviation,

        var: result.var,
        tvar: result.tvar,
    };

    Ok(Json(response))
}
