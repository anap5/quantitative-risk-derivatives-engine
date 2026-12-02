#[derive(Debug, Clone, Copy)]
pub struct EuropeanOption {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub volatility: f64,
    pub maturity: f64,
}

#[derive(Debug, Clone, Copy)]
pub enum OptionKind {
    Call,
    Put,
}

//financial contract: (S_0, K, r, sigma, T)

/*
cat valoreaza astazi, la t=0,
un payoff care va depinde de valoarea aleatoare S_T
Black-Scholes presupune ca pretul activului urmeaza un Geometric Brownian Motion
*/
