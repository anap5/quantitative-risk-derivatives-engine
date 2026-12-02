use crate::models::option::EuropeanOption;

//normal distribution for density
fn normal_pdf(x: f64) -> f64 {
    let denom = (2.0 * std::f64::consts::PI).sqrt();

    (-0.5 * x * x).exp() / denom
}

//N(-x) = 1 - N(x)
fn normal_cdf(x: f64) -> f64 {
    if x < 0.0 {
        return 1.0 - normal_cdf(-x);
    }

    let p = 0.2316419;
    let b1 = 0.319381530;
    let b2 = -0.356563782;
    let b3 = 1.781477937;
    let b4 = -1.821255978;
    let b5 = 1.330274429;

    let t = 1.0 / (1.0 + p * x);

    let polynomial = b1 * t + b2 * t.powi(2) + b3 * t.powi(3) + b4 * t.powi(4) + b5 * t.powi(5);

    1.0 - normal_pdf(x) * polynomial
}

fn d1(option: &EuropeanOption) -> f64 {
    let s = option.spot;
    let k = option.strike;
    let r = option.rate;
    let sigma = option.volatility;
    let t = option.maturity;

    ((s / k).ln() + (r + 0.5 * sigma * sigma) * t) / (sigma * t.sqrt())
}

fn d2(option: &EuropeanOption) -> f64 {
    d1(option) - option.volatility * option.maturity.sqrt()
}

pub fn call_price(option: &EuropeanOption) -> f64 {
    let d1_value = d1(option);
    let d2_value = d2(option);

    option.spot * normal_cdf(d1_value)
        - option.strike * (-option.rate * option.maturity).exp() * normal_cdf(d2_value)
}

pub fn put_price(option: &EuropeanOption) -> f64 {
    let d1_value = d1(option);
    let d2_value = d2(option);

    option.strike * (-option.rate * option.maturity).exp() * normal_cdf(-d2_value)
        - option.spot * normal_cdf(-d1_value)
}

//Greeks
/*
de ce se modifica pretul optiunii
si cat de sensibil este la fiecare factor de risc
*/

//delta = sensibilitatea la pretul actiunii
pub fn call_delta(option: &EuropeanOption) -> f64 {
    normal_cdf(d1(option))
}

pub fn put_delta(option: &EuropeanOption) -> f64 {
    normal_cdf(d1(option)) - 1.0
}

//gamma = curbura pretului optiunii (viteza cu care se modifica delta)
pub fn gamma(option: &EuropeanOption) -> f64 {
    let d1_value = d1(option);

    normal_pdf(d1_value) / (option.spot * option.volatility * option.maturity.sqrt())
}

//vega = sensibilitatea la volatilitate
pub fn vega(option: &EuropeanOption) -> f64 {
    let d1_value = d1(option);

    option.spot * normal_pdf(d1_value) * option.maturity.sqrt()
}

pub fn vega_per_percent(option: &EuropeanOption) -> f64 {
    vega(option) / 100.0
}

//theta = sensibilitatea la dtrecerea timpului
pub fn call_theta(option: &EuropeanOption) -> f64 {
    let d1_value = d1(option);
    let d2_value = d2(option);

    let first_term =
        -option.spot * normal_pdf(d1_value) * option.volatility / (2.0 * option.maturity.sqrt());

    let second_term = -option.rate
        * option.strike
        * (-option.rate * option.maturity).exp()
        * normal_cdf(d2_value);

    first_term + second_term
}

pub fn put_theta(option: &EuropeanOption) -> f64 {
    let d1_value = d1(option);
    let d2_value = d2(option);

    let first_term =
        -option.spot * normal_pdf(d1_value) * option.volatility / (2.0 * option.maturity.sqrt());

    let second_term = option.rate
        * option.strike
        * (-option.rate * option.maturity).exp()
        * normal_cdf(-d2_value);

    first_term + second_term
}

pub fn call_rho(option: &EuropeanOption) -> f64 {
    let d2_value = d2(option);

    option.strike * option.maturity * (-option.rate * option.maturity).exp() * normal_cdf(d2_value)
}

pub fn put_rho(option: &EuropeanOption) -> f64 {
    let d2_value = d2(option);

    -option.strike
        * option.maturity
        * (-option.rate * option.maturity).exp()
        * normal_cdf(-d2_value)
}

pub fn call_rho_per_percent(option: &EuropeanOption) -> f64 {
    call_rho(option) / 100.0
}

pub fn put_rho_per_percent(option: &EuropeanOption) -> f64 {
    put_rho(option) / 100.0
}
