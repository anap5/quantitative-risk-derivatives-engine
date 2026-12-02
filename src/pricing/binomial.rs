use crate::models::option::{EuropeanOption, OptionKind};

#[derive(Debug)]
pub enum BinomialError {
    ZeroSteps,
    InvalidProbability,
}

pub fn binomial_price(
    option: &EuropeanOption,
    steps: usize,
    kind: OptionKind,
) -> Result<f64, BinomialError> {
    if steps == 0 {
        return Err(BinomialError::ZeroSteps);
    }

    let dt = option.maturity / steps as f64;
    let u = (option.volatility * dt.sqrt()).exp();
    let d = 1.0 / u;

    let discount = (-option.rate * dt).exp();
    let growth = (option.rate * dt).exp();
    let p = (growth - d) / (u - d);

    if !(0.0..=1.0).contains(&p) {
        return Err(BinomialError::InvalidProbability);
    }

    let mut values = Vec::with_capacity(steps + 1);

    for j in 0..=steps {
        let stock_price = option.spot * u.powi(j as i32) * d.powi((steps - j) as i32);

        let payoff = match kind {
            OptionKind::Call => (stock_price - option.strike).max(0.0),
            OptionKind::Put => (option.strike - stock_price).max(0.0),
        };

        values.push(payoff);
    }

    for i in (0..steps).rev() {
        for j in 0..=i {
            values[j] = discount * (p * values[j + 1] + (1.0 - p) * values[j]);
        }
    }

    Ok(values[0])
}

/*
fn factorial(n: usize) -> f64 {
    let mut result = 1.0;

    for i in 1..=n {
        result *= i as f64;
    }

    result
}


pub fn alternativ_binaomial(
    option: &EuropeanOption,
    steps: usize,
    kind: OptionKind,
) -> f64 {

    let dt = option.maturity / steps as f64;
    let u = (option.volatility * dt.sqrt()).exp();
    let d = 1.0/u;

    let discount: f64 = (-option.rate * option.maturity).exp();
    let growth = (option.rate * dt).exp();
    let p = (growth - d)/(u - d);

    let mut value: f64 = 0.0;

    for k in 0..=steps {

        let x = steps - k;

        let stock_price = option.spot * u.powi(k as i32) * d.powi(x as i32);

        let payoff = match kind {
            OptionKind::Call => (stock_price - option.strike).max(0.0),
            OptionKind::Put => (option.strike - stock_price).max(0.0),
        };

        value += factorial(steps) / (factorial(k) * factorial(x))
                * (p.powi(k as i32) * (1.0 - p).powi(x as i32))
                * payoff;

    }

    discount * value

}

*/
