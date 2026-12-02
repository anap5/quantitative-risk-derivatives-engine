mod models;
mod pricing;
mod risk;
mod actuarial;

use models::option::{EuropeanOption, OptionKind};
use pricing::black_scholes::{
    call_price, put_price,
    call_delta, put_delta,
    gamma, vega,
    call_theta, put_theta,
    call_rho, put_rho,
};
use pricing::implied_volatility::implied_vol_call;
use pricing::binomial::{
    binomial_price,
    //alternativ_binaomial,
};
use pricing::monte_carlo::monte_carlo;
use models::portfolio::{
    Portfolio,
    expected_return,
    variance,
    volatility,
};
use risk::var::{
    parametric_var,
    Z_95,
    Z_99,
    historical_var,
};
use risk::expected_shortfall::{
    parametric_expected_shortfall,
    historical_expected_shortfall,
};
use risk::monte_carlo::monte_carlo_var_es;
use actuarial::severity::
    lognormal_parameters;

use actuarial::aggregate_loss::{
    simulate_aggregate_loss,
    analyze_aggregate_losses,
    theoretical_aggregate_mean,
    theoretical_aggregate_variance,
};

fn main(){
    let option = EuropeanOption {
        spot: 100.0,
        strike: 105.0,
        rate: 0.04,
        volatility: 0.20,
        maturity: 1.0,
    };

    let call = call_price(&option);
    let put = put_price(&option);

    println!("Call price: {:.6}", call);
    println!("Put price: {:.6}", put);

    println!("Call Delta: {:.6}", call_delta(&option));
    println!("Put Delta: {:.6}", put_delta(&option));

    println!("Gamma: {:.6}", gamma(&option));

    println!("Vega: {:.6}", vega(&option));

    println!("Call Theta: {:.6}", call_theta(&option));
    println!("Put Theta: {:.6}", put_theta(&option));
    
    println!("Call Rho: {:.6}", call_rho(&option));
    println!("Put Rho: {:.6}", put_rho(&option));


    let market_price = call_price(&option);

    match implied_vol_call(
        &option, market_price,
        0.30, 1e-8, 100,
    ) {
        Ok(iv) => println!("Implied volatility: {:.6}", iv),
        Err(error) => println!("IV error: {:?}", error),

    }

    let call_binomial =
        binomial_price(&option, 1000, OptionKind::Call,).unwrap();
    
    let put_binomial =
        binomial_price(&option, 1000, OptionKind::Put,).unwrap();
    
    println!("Binomial Call: {:.6}", call_binomial);
    println!("Binomial Put: {:.6}", put_binomial);

    let mc_call = monte_carlo(
        &option,
        100_000,
        OptionKind::Call,
    );

    let mc_put = monte_carlo(
        &option,
        100_000,
        OptionKind::Put,
    );

    println!("Monte Carlo Call: {:.6}", mc_call.price);
    println!("Standard Error Call: {:.6}", mc_call.standard_error);
    println!(
        "95% CI Call: [{:.6}, {:.6}]",
        mc_call.ci_lower,
        mc_call.ci_upper
    );

    println!();

    println!("Monte Carlo Put: {:.6}", mc_put.price);
    println!("Standard Error Put: {:.6}", mc_put.standard_error);
    println!(
        "95% CI Put: [{:.6}, {:.6}]",
        mc_put.ci_lower,
        mc_put.ci_upper
    );


    let portfolio = Portfolio {
        weights: vec![
            0.5,
            0.3,
            0.2,
        ],

        expected_returns: vec![
            0.08,
            0.05,
            0.12,
        ],

        covariance_matrix: vec![
            vec![0.0400, 0.0100, 0.0150],
            vec![0.0100, 0.0225, 0.0080],
            vec![0.0150, 0.0080, 0.0900],
        ],
    };

    let portfolio_return =
        expected_return(&portfolio);

    let portfolio_variance =
        variance(&portfolio);

    let portfolio_volatility =
        volatility(&portfolio);


    println!();
    println!("--- Portfolio Risk ---");

    println!(
        "Expected Return: {:.4}%",
        portfolio_return * 100.0
    );

    println!(
        "Variance: {:.6}",
        portfolio_variance
    );

    println!(
        "Volatility: {:.4}%",
        portfolio_volatility * 100.0
    );

    let trading_days = 252.0;

    let daily_return =
        portfolio_return / trading_days;

    let daily_volatility =
        portfolio_volatility / trading_days.sqrt();

    let portfolio_value =
        1_000_000.0;


    let var_95 =
        parametric_var(
            portfolio_value,
            daily_return,
            daily_volatility,
            Z_95,
        );


    let var_99 =
        parametric_var(
            portfolio_value,
            daily_return,
            daily_volatility,
            Z_99,
        );


    println!();
    println!("--- Parametric VaR ---");

    println!(
        "Daily Expected Return: {:.6}%",
        daily_return * 100.0
    );

    println!(
        "Daily Volatility: {:.6}%",
        daily_volatility * 100.0
    );

    println!(
        "VaR 95%: {:.2}",
        var_95
    );

    println!(
        "VaR 99%: {:.2}",
        var_99
    );


    let es_95 =
    parametric_expected_shortfall(
        portfolio_value,
        daily_return,
        daily_volatility,
        Z_95,
        0.95,
    );


    let es_99 =
        parametric_expected_shortfall(
            portfolio_value,
            daily_return,
            daily_volatility,
            Z_99,
            0.99,
        );


    println!();
    println!("--- Parametric Expected Shortfall ---");

    println!(
        "ES 95%: {:.2}",
        es_95
    );

    println!(
        "ES 99%: {:.2}",
        es_99
    );


    let historical_returns = vec![
        0.012,
        -0.004,
        0.007,
        -0.015,
        0.003,
        -0.022,
        0.009,
        -0.031,
        0.005,
        -0.018,
        0.011,
        -0.027,
        0.002,
        -0.009,
        0.006,
        -0.041,
        0.008,
        -0.013,
        0.004,
        -0.025,
    ];

    let hist_var_95 =
        historical_var(
            &historical_returns,
            portfolio_value,
            0.95,
        );

    let hist_es_95 =
        historical_expected_shortfall(
            &historical_returns,
            portfolio_value,
            0.95,
        );

    println!();
    println!("--- Historical Risk ---");

    println!(
        "Historical VaR 95%: {:.2}",
        hist_var_95
    );

    println!(
        "Historical ES 95%: {:.2}",
        hist_es_95
    );

    let mc_risk_95 =
    monte_carlo_var_es(
        portfolio_value,
        daily_return,
        daily_volatility,
        0.95,
        100_000,
    );


    let mc_risk_99 =
        monte_carlo_var_es(
            portfolio_value,
            daily_return,
            daily_volatility,
            0.99,
            100_000,
        );


    println!();
    println!("--- Monte Carlo Risk ---");

    println!(
        "MC VaR 95%: {:.2}",
        mc_risk_95.var
    );

    println!(
        "MC ES 95%: {:.2}",
        mc_risk_95.expected_shortfall
    );

    println!(
        "MC VaR 99%: {:.2}",
        mc_risk_99.var
    );

    println!(
        "MC ES 99%: {:.2}",
        mc_risk_99.expected_shortfall
    );

    let lambda =
    10.0;

let average_claim =
    10_000.0;

let claim_std_dev =
    8_000.0;


let (severity_mu, severity_sigma) =
    lognormal_parameters(
        average_claim,
        claim_std_dev,
    );


let losses =
    simulate_aggregate_loss(
        lambda,
        severity_mu,
        severity_sigma,
        100_000,
    );


let actuarial_result =
    analyze_aggregate_losses(
        losses,
        0.995,
    );


let theoretical_mean =
    theoretical_aggregate_mean(
        lambda,
        severity_mu,
        severity_sigma,
    );


let theoretical_variance =
    theoretical_aggregate_variance(
        lambda,
        severity_mu,
        severity_sigma,
    );


    println!();
    println!("--- Actuarial Risk ---");

    println!(
        "Severity mu: {:.6}",
        severity_mu
    );

    println!(
        "Severity sigma: {:.6}",
        severity_sigma
    );

    println!(
        "Theoretical Aggregate Mean: {:.2}",
        theoretical_mean
    );

    println!(
        "Simulated Aggregate Mean: {:.2}",
        actuarial_result.mean_loss
    );

    println!(
        "Theoretical Aggregate SD: {:.2}",
        theoretical_variance.sqrt()
    );

    println!(
        "Simulated Aggregate SD: {:.2}",
        actuarial_result.standard_deviation
    );

    println!(
        "VaR 99.5%: {:.2}",
        actuarial_result.var
    );

    println!(
        "TVaR 99.5%: {:.2}",
        actuarial_result.tvar
    );
}
