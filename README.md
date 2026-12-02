# Quantitative Risk & Derivatives Engine

**A quantitative finance project developed in Rust, implementing analytical and numerical methods for derivatives pricing and risk analysis.**

## Overview

This project explores the mathematical foundations and practical implementation of financial derivatives valuation.

It combines analytical pricing models, numerical algorithms and Monte Carlo simulation to price European options and analyze their sensitivity to market parameters.

The project also demonstrates the use of Rust for computational finance, emphasizing type safety, reproducibility and numerical reliability.

## Implemented Models

### 1. Black–Scholes Model
- Analytical pricing of European call and put options.
- Implementation of the Black–Scholes formulas.
- Standard normal cumulative distribution calculations.

### 2. Option Greeks
- Delta — sensitivity to the underlying asset price.
- Gamma — sensitivity of Delta to the underlying price.
- Vega — sensitivity to volatility.
- Theta — sensitivity to time decay.
- Rho — sensitivity to interest rates.

### 3. Cox–Ross–Rubinstein Binomial Model
- Discrete-time option pricing using recombining binomial trees.
- Risk-neutral probabilities and backward induction.
- Configurable number of time steps.

### 4. Monte Carlo Simulation
- Geometric Brownian Motion simulation.
- European option pricing using simulated terminal asset prices.
- Standard error estimation and confidence intervals.
- Reproducible simulations using a fixed random seed.

### 5. Implied Volatility
- Numerical estimation of volatility from observed option prices.
- Comparison between theoretical and market-implied valuations.

## Mathematical Foundations

The project uses concepts from:

- Stochastic processes and Geometric Brownian Motion.
- Risk-neutral valuation and no-arbitrage pricing.
- Numerical methods and iterative algorithms.
- Monte Carlo estimation and statistical inference.
- Sensitivity analysis through option Greeks.

## Technology Stack

- **Language:** Rust
- **Build system:** Cargo
- **Core concepts:** Structs, enums, modules, traits and error handling
- **Numerical methods:** Analytical formulas, binomial trees and stochastic simulation

## Getting Started

**Requirements:** Rust and Cargo.

Run the project with `cargo run`.

Run available tests with `cargo test`.

## Limitations

The initial pricing models focus on European-style options under simplified market assumptions, including constant volatility and interest rates.

Monte Carlo results are subject to sampling error. The numerical estimates depend on the simulation parameters and model assumptions.

## Future Extensions

- American option pricing.
- Dividend-adjusted valuation.
- Additional stochastic volatility models.
- Extended portfolio risk analytics.

## Purpose

This project was developed to connect mathematical finance theory with practical numerical implementation in a systems programming language, with applications in derivatives pricing, quantitative research and financial risk management.