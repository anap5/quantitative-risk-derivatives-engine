use crate::models::option::EuropeanOption;
use crate::pricing::black_scholes::{call_price, vega};

#[derive(Debug)]
pub enum ImpliedVolError {
    InvalidMarketPrice,
    InvalidInitialGuess,
    VegaTooSmall,
    NonPositiveVolatility,
    DidNotConverge,
}

pub fn implied_vol_call(
    option: &EuropeanOption,
    market_price: f64,
    initial_guess: f64,
    tolerance: f64,
    max_iterations: usize,
) -> Result<f64, ImpliedVolError> {
    if initial_guess <= 0.0 {
        return Err(ImpliedVolError::InvalidInitialGuess);
    }

    let discounted_strike = option.strike * (-option.rate * option.maturity).exp();

    let lower_bound = (option.spot - discounted_strike).max(0.0);
    let upper_bound = option.spot;

    if market_price < lower_bound || market_price > upper_bound {
        return Err(ImpliedVolError::InvalidMarketPrice);
    }

    let mut sigma = initial_guess;

    for _ in 0..max_iterations {
        let mut trial_option = *option;

        trial_option.volatility = sigma;

        let model_price = call_price(&trial_option);
        let error = model_price - market_price;

        if error.abs() < tolerance {
            return Ok(sigma);
        }

        let current_vega = vega(&trial_option);

        if current_vega.abs() < 1e-10 {
            return Err(ImpliedVolError::VegaTooSmall);
        }

        sigma = sigma - error / current_vega;

        if !sigma.is_finite() || sigma <= 0.0 {
            return Err(ImpliedVolError::NonPositiveVolatility);
        }
    }

    Err(ImpliedVolError::DidNotConverge)
}
