//navigation
const navButtons =
    document.querySelectorAll(".nav-button");

const pages =
    document.querySelectorAll(".page");


navButtons.forEach(button => {

    button.addEventListener("click", () => {

        const pageId =
            button.dataset.page;


        navButtons.forEach(item =>
            item.classList.remove("active")
        );


        pages.forEach(page =>
            page.classList.remove("active-page")
        );


        button.classList.add("active");


        document
            .getElementById(pageId)
            .classList.add("active-page");


        window.scrollTo({
            top: 0,
            behavior: "smooth",
        });

    });

});


let derivativesChart = null;
let riskChart = null;

let actuarialValidationChart = null;
let actuarialTailChart = null;


//derivatives
const derivativesForm =
    document.getElementById("derivatives-form");

const derivativesResults =
    document.getElementById("derivatives-results");

const derivativesError =
    document.getElementById("derivatives-error");


derivativesForm.addEventListener(
    "submit",
    async function (event) {

        event.preventDefault();

        derivativesError.textContent = "";


        const data = {
            spot: numberValue("spot"),
            strike: numberValue("strike"),
            rate: numberValue("rate"),
            volatility: numberValue("volatility"),
            maturity: numberValue("maturity"),

            market_call_price:
                numberValue("market-call-price"),

            binomial_steps:
                numberValue("binomial-steps"),

            monte_carlo_simulations:
                numberValue("mc-simulations"),
        };


        try {

            const result =
                await postJson(
                    "/api/derivatives",
                    data
                );


            showDerivativesResults(result);

        }
        catch (error) {

            derivativesResults
                .classList
                .add("hidden");

            derivativesError.textContent =
                error.message;
        }

    }
);



function showDerivativesResults(result) {

    setText(
        "call-price",
        number(result.call_price)
    );

    setText(
        "put-price",
        number(result.put_price)
    );


    setText(
        "call-delta",
        number(result.call_delta)
    );

    setText(
        "put-delta",
        number(result.put_delta)
    );

    setText(
        "gamma",
        number(result.gamma)
    );

    setText(
        "vega",
        number(result.vega)
    );

    setText(
        "call-theta",
        number(result.call_theta)
    );

    setText(
        "put-theta",
        number(result.put_theta)
    );

    setText(
        "call-rho",
        number(result.call_rho)
    );

    setText(
        "put-rho",
        number(result.put_rho)
    );


    setText(
        "implied-volatility",
        percent(result.implied_volatility)
    );


    setText(
        "binomial-call",
        number(result.binomial_call)
    );

    setText(
        "binomial-put",
        number(result.binomial_put)
    );


    setText(
        "mc-call",
        number(result.monte_carlo_call)
    );

    setText(
        "mc-put",
        number(result.monte_carlo_put)
    );


    setText(
        "mc-call-se",
        number(result.mc_call_standard_error)
    );

    setText(
        "mc-put-se",
        number(result.mc_put_standard_error)
    );


    setText(
        "mc-call-ci",
        interval(
            result.mc_call_ci_lower,
            result.mc_call_ci_upper
        )
    );

    setText(
        "mc-put-ci",
        interval(
            result.mc_put_ci_lower,
            result.mc_put_ci_upper
        )
    );


    derivativesResults
        .classList
        .remove("hidden");

    drawDerivativesChart(result);
    showDerivativesInterpretation(result);
}


function drawDerivativesChart(result) {

    const canvas =
        document.getElementById(
            "derivatives-chart"
        );


    if (derivativesChart) {
        derivativesChart.destroy();
    }


    derivativesChart =
        new Chart(
            canvas,
            {
                type: "bar",

                data: {

                    labels: [
                        "Black-Scholes",
                        "Binomial CRR",
                        "Monte Carlo"
                    ],

                    datasets: [

                        {
                            label: "Call",

                            data: [
                                result.call_price,
                                result.binomial_call,
                                result.monte_carlo_call
                            ],
                        },

                        {
                            label: "Put",

                            data: [
                                result.put_price,
                                result.binomial_put,
                                result.monte_carlo_put
                            ],
                        }

                    ]
                },


                options: {

                    responsive: true,
                    maintainAspectRatio: false,

                    scales: {

                        y: {
                            beginAtZero: true,

                            title: {
                                display: true,
                                text: "Option Price"
                            }
                        }
                    },

                    plugins: {

                        legend: {
                            position: "top"
                        }
                    }
                }
            }
        );
}

function showDerivativesInterpretation(result) {

    const bsMcDifference =
        Math.abs(
            result.call_price -
            result.monte_carlo_call
        );

    const bsMcRelativeDifference =
        bsMcDifference /
        result.call_price *
        100;


    const bsBinomialDifference =
        Math.abs(
            result.call_price -
            result.binomial_call
        );

    const bsBinomialRelativeDifference =
        bsBinomialDifference /
        result.call_price *
        100;


    const callDirection =
        result.call_delta > 0
            ? "increases"
            : "decreases";


    const putDirection =
        result.put_delta < 0
            ? "decreases"
            : "increases";


    const gammaInterpretation =
        result.gamma > 0
            ? "The positive Gamma indicates convexity: the option's Delta changes as the underlying price changes."
            : "The Gamma is non-positive, indicating unusual curvature for a standard European option.";


    const thetaInterpretation =
        result.call_theta < 0
            ? "The negative Call Theta indicates time decay: holding the other parameters constant, the call tends to lose value as maturity approaches."
            : "The Call Theta is positive, meaning time decay currently increases the option value under these parameters.";


    const mcInsideCI =
        result.call_price >= result.mc_call_ci_lower &&
        result.call_price <= result.mc_call_ci_upper;


    const mcInterpretation =
        mcInsideCI
            ? "The Black-Scholes call price lies inside the Monte Carlo 95% confidence interval, showing that the simulation is statistically consistent with the analytical model."
            : "The Black-Scholes call price lies outside the Monte Carlo 95% confidence interval, suggesting that more simulations or further investigation may be required.";


    document
        .getElementById(
            "derivatives-interpretation"
        )
        .innerHTML = `

            <p>
                The Black-Scholes call price is
                <strong>${number(result.call_price)}</strong>,
                while the Binomial CRR estimate is
                <strong>${number(result.binomial_call)}</strong>.
                Their relative difference is only
                <strong>${bsBinomialRelativeDifference.toFixed(4)}%</strong>,
                indicating strong numerical convergence of the binomial model
                toward the analytical Black-Scholes result.
            </p>

            <p>
                The Monte Carlo call estimate is
                <strong>${number(result.monte_carlo_call)}</strong>,
                corresponding to a relative difference of
                <strong>${bsMcRelativeDifference.toFixed(4)}%</strong>
                compared with Black-Scholes.
                ${mcInterpretation}
            </p>

            <p>
                The call Delta is
                <strong>${number(result.call_delta)}</strong>.
                This means that, locally, the call option value
                ${callDirection} when the underlying asset price increases.
                The put Delta is
                <strong>${number(result.put_delta)}</strong>,
                so the put value generally ${putDirection}
                as the underlying price rises.
            </p>

            <p>
                ${gammaInterpretation}
                Vega is
                <strong>${number(result.vega)}</strong>,
                measuring the option's sensitivity to changes in volatility.
                ${thetaInterpretation}
            </p>

            <p>
                The implied volatility is
                <strong>${percent(result.implied_volatility)}</strong>.
                This is the volatility level which, when inserted into the
                Black-Scholes model, reproduces the observed market call price.
            </p>
        `;
}

//portofolio risk
const riskForm =
    document.getElementById("risk-form");

const riskResults =
    document.getElementById("risk-results");

const riskError =
    document.getElementById("risk-error");


riskForm.addEventListener(
    "submit",
    async function (event) {

        event.preventDefault();

        riskError.textContent = "";


        try {

            const data = {

                portfolio_value:
                    numberValue(
                        "portfolio-value"
                    ),

                weights:
                    parseVector(
                        document
                            .getElementById(
                                "weights"
                            )
                            .value
                    ),

                expected_returns:
                    parseVector(
                        document
                            .getElementById(
                                "expected-returns"
                            )
                            .value
                    ),

                covariance_matrix:
                    parseMatrix(
                        document
                            .getElementById(
                                "covariance-matrix"
                            )
                            .value
                    ),

                historical_returns:
                    parseVector(
                        document
                            .getElementById(
                                "historical-returns"
                            )
                            .value
                    ),

                confidence_level:
                    numberValue(
                        "risk-confidence"
                    ),

                monte_carlo_simulations:
                    numberValue(
                        "risk-simulations"
                    ),
            };


            const result =
                await postJson(
                    "/api/risk",
                    data
                );


            showRiskResults(result);

        }
        catch (error) {

            riskResults
                .classList
                .add("hidden");

            riskError.textContent =
                error.message;
        }

    }
);



function showRiskResults(result) {

    setText(
        "risk-return",
        percent(
            result.expected_return_annual
        )
    );


    setText(
        "risk-variance",
        number(
            result.variance_annual
        )
    );


    setText(
        "risk-volatility",
        percent(
            result.volatility_annual
        )
    );


    setText(
        "parametric-var",
        money(
            result.parametric_var
        )
    );


    setText(
        "parametric-es",
        money(
            result.parametric_es
        )
    );


    setText(
        "historical-var",
        money(
            result.historical_var
        )
    );


    setText(
        "historical-es",
        money(
            result.historical_es
        )
    );


    setText(
        "risk-mc-var",
        money(
            result.monte_carlo_var
        )
    );


    setText(
        "risk-mc-es",
        money(
            result.monte_carlo_es
        )
    );


    riskResults
        .classList
        .remove("hidden");

    drawRiskChart(result);
    showRiskInterpretation(result);
}

function drawRiskChart(result) {

    const canvas =
        document.getElementById(
            "risk-chart"
        );


    if (riskChart) {
        riskChart.destroy();
    }


    riskChart =
        new Chart(
            canvas,
            {
                type: "bar",

                data: {

                    labels: [
                        "Parametric",
                        "Historical",
                        "Monte Carlo"
                    ],

                    datasets: [

                        {
                            label: "VaR",

                            data: [
                                result.parametric_var,
                                result.historical_var,
                                result.monte_carlo_var
                            ],
                        },

                        {
                            label: "Expected Shortfall",

                            data: [
                                result.parametric_es,
                                result.historical_es,
                                result.monte_carlo_es
                            ],
                        }

                    ]
                },


                options: {

                    responsive: true,
                    maintainAspectRatio: false,

                    scales: {

                        y: {

                            beginAtZero: true,

                            title: {
                                display: true,
                                text: "Loss"
                            }
                        }
                    },

                    plugins: {

                        legend: {
                            position: "top"
                        }
                    }
                }
            }
        );
}

function showRiskInterpretation(result) {

    const parametricMcVarDifference =
        Math.abs(
            result.parametric_var -
            result.monte_carlo_var
        );

    const parametricMcVarRelative =
        parametricMcVarDifference /
        result.parametric_var *
        100;


    const parametricMcEsDifference =
        Math.abs(
            result.parametric_es -
            result.monte_carlo_es
        );

    const parametricMcEsRelative =
        parametricMcEsDifference /
        result.parametric_es *
        100;


    const historicalVarDifference =
        result.historical_var -
        result.parametric_var;

    const historicalVarRelative =
        historicalVarDifference /
        result.parametric_var *
        100;


    const historicalEsDifference =
        result.historical_es -
        result.parametric_es;

    const historicalEsRelative =
        historicalEsDifference /
        result.parametric_es *
        100;


    const historicalVarInterpretation =
        historicalVarDifference > 0
            ? `The Historical VaR is ${Math.abs(historicalVarRelative).toFixed(2)}% higher than the Parametric VaR, indicating that the historical sample contains more severe downside observations than predicted by the normal model.`
            : `The Historical VaR is ${Math.abs(historicalVarRelative).toFixed(2)}% lower than the Parametric VaR, indicating that the observed historical tail is less severe than the normal-model estimate.`;


    const historicalEsInterpretation =
        historicalEsDifference > 0
            ? `Historical Expected Shortfall is also ${Math.abs(historicalEsRelative).toFixed(2)}% higher than the parametric estimate, suggesting greater observed tail severity.`
            : `Historical Expected Shortfall is ${Math.abs(historicalEsRelative).toFixed(2)}% lower than the parametric estimate, suggesting a less severe observed tail.`;


    const esInterpretation =
        result.parametric_es > result.parametric_var
            ? "Expected Shortfall is greater than VaR, as expected, because it measures the average loss once the portfolio has entered the tail beyond the VaR threshold."
            : "Expected Shortfall is not greater than VaR, which would be unusual and should be investigated.";


    document
        .getElementById(
            "risk-interpretation"
        )
        .innerHTML = `

            <p>
                The portfolio has an expected annual return of
                <strong>${percent(result.expected_return_annual)}</strong>
                and an annual volatility of
                <strong>${percent(result.volatility_annual)}</strong>.
                This means that the expected return is positive, while the
                volatility measures the overall uncertainty of portfolio returns.
            </p>

            <p>
                The Parametric VaR is
                <strong>${money(result.parametric_var)}</strong>,
                while the corresponding Expected Shortfall is
                <strong>${money(result.parametric_es)}</strong>.
                ${esInterpretation}
            </p>

            <p>
                The Monte Carlo VaR is
                <strong>${money(result.monte_carlo_var)}</strong>,
                only
                <strong>${parametricMcVarRelative.toFixed(2)}%</strong>
                different from the Parametric VaR.
                The Monte Carlo Expected Shortfall differs by
                <strong>${parametricMcEsRelative.toFixed(2)}%</strong>.
                This close agreement is expected because both approaches
                currently rely on the same normal-return assumption.
            </p>

            <p>
                The Historical VaR is
                <strong>${money(result.historical_var)}</strong>,
                and Historical Expected Shortfall is
                <strong>${money(result.historical_es)}</strong>.
                ${historicalVarInterpretation}
                ${historicalEsInterpretation}
            </p>
        `;
}



//actuarial risk
const actuarialForm =
    document.getElementById("actuarial-form");

const actuarialResults =
    document.getElementById("actuarial-results");

const actuarialError =
    document.getElementById("actuarial-error");


actuarialForm.addEventListener(
    "submit",
    async function (event) {

        event.preventDefault();

        actuarialError.textContent = "";


        const data = {

            lambda:
                numberValue(
                    "actuarial-lambda"
                ),

            average_claim:
                numberValue(
                    "average-claim"
                ),

            claim_standard_deviation:
                numberValue(
                    "claim-sd"
                ),

            simulations:
                numberValue(
                    "actuarial-simulations"
                ),

            confidence_level:
                numberValue(
                    "actuarial-confidence"
                ),
        };


        try {

            const result =
                await postJson(
                    "/api/actuarial",
                    data
                );


            showActuarialResults(result);

        }
        catch (error) {

            actuarialResults
                .classList
                .add("hidden");

            actuarialError.textContent =
                error.message;
        }

    }
);



function showActuarialResults(result) {

    setText(
        "severity-mu",
        number(result.severity_mu)
    );


    setText(
        "severity-sigma",
        number(result.severity_sigma)
    );


    setText(
        "theoretical-mean",
        money(result.theoretical_mean)
    );


    setText(
        "simulated-mean",
        money(result.simulated_mean)
    );


    setText(
        "theoretical-sd",
        money(
            result.theoretical_standard_deviation
        )
    );


    setText(
        "simulated-sd",
        money(
            result.simulated_standard_deviation
        )
    );


    setText(
        "actuarial-var",
        money(result.var)
    );


    setText(
        "actuarial-tvar",
        money(result.tvar)
    );


    actuarialResults
        .classList
        .remove("hidden");

    drawActuarialValidationChart(result);
    drawActuarialTailChart(result);
    showActuarialInterpretation(result);
}


function drawActuarialValidationChart(result) {

    const canvas =
        document.getElementById(
            "actuarial-validation-chart"
        );


    if (actuarialValidationChart) {
        actuarialValidationChart.destroy();
    }


    actuarialValidationChart =
        new Chart(
            canvas,
            {
                type: "bar",

                data: {

                    labels: [
                        "Mean",
                        "Standard Deviation"
                    ],

                    datasets: [

                        {
                            label: "Theoretical",

                            data: [
                                result.theoretical_mean,
                                result.theoretical_standard_deviation
                            ],
                        },

                        {
                            label: "Simulated",

                            data: [
                                result.simulated_mean,
                                result.simulated_standard_deviation
                            ],
                        }

                    ]
                },


                options: {

                    responsive: true,
                    maintainAspectRatio: false,

                    scales: {

                        y: {

                            beginAtZero: true,

                            title: {
                                display: true,
                                text: "Aggregate Loss"
                            }
                        }
                    },

                    plugins: {

                        legend: {
                            position: "top"
                        }
                    }
                }
            }
        );
}

function drawActuarialTailChart(result) {

    const canvas =
        document.getElementById(
            "actuarial-tail-chart"
        );


    if (actuarialTailChart) {
        actuarialTailChart.destroy();
    }


    actuarialTailChart =
        new Chart(
            canvas,
            {
                type: "bar",

                data: {

                    labels: [
                        "VaR",
                        "TVaR"
                    ],

                    datasets: [

                        {
                            label: "Tail Risk",

                            data: [
                                result.var,
                                result.tvar
                            ],
                        }

                    ]
                },


                options: {

                    responsive: true,
                    maintainAspectRatio: false,

                    scales: {

                        y: {

                            beginAtZero: true,

                            title: {
                                display: true,
                                text: "Loss"
                            }
                        }
                    },

                    plugins: {

                        legend: {
                            display: false
                        }
                    }
                }
            }
        );
}

function showActuarialInterpretation(result) {

    const meanDifference =
        Math.abs(
            result.simulated_mean -
            result.theoretical_mean
        );

    const meanRelativeDifference =
        meanDifference /
        result.theoretical_mean *
        100;


    const sdDifference =
        Math.abs(
            result.simulated_standard_deviation -
            result.theoretical_standard_deviation
        );

    const sdRelativeDifference =
        sdDifference /
        result.theoretical_standard_deviation *
        100;


    const tailDifference =
        result.tvar -
        result.var;

    const tailRelativeDifference =
        tailDifference /
        result.var *
        100;


    const meanInterpretation =
        meanRelativeDifference < 1
            ? "The simulated mean is very close to the theoretical mean, indicating excellent agreement between the Monte Carlo simulation and the compound loss model."
            : meanRelativeDifference < 5
            ? "The simulated mean is reasonably close to the theoretical mean, indicating good agreement between simulation and theory."
            : "The simulated mean differs noticeably from the theoretical mean, which may indicate that more Monte Carlo simulations are required.";


    const sdInterpretation =
        sdRelativeDifference < 1
            ? "The simulated standard deviation also closely matches the theoretical value, confirming that the simulation reproduces the variability of aggregate losses well."
            : sdRelativeDifference < 5
            ? "The simulated standard deviation is reasonably close to the theoretical value."
            : "The simulated standard deviation differs noticeably from the theoretical value, so increasing the number of simulations may improve convergence.";


    const tailInterpretation =
        result.tvar > result.var
            ? `TVaR is ${tailRelativeDifference.toFixed(2)}% higher than VaR. This is expected because TVaR measures the average loss once the aggregate loss has exceeded the VaR threshold.`
            : "TVaR is not greater than VaR, which would be unusual and should be investigated.";


    document
        .getElementById(
            "actuarial-interpretation"
        )
        .innerHTML = `

            <p>
                The theoretical aggregate loss mean is
                <strong>${money(result.theoretical_mean)}</strong>,
                while the simulated mean is
                <strong>${money(result.simulated_mean)}</strong>.
                Their relative difference is only
                <strong>${meanRelativeDifference.toFixed(2)}%</strong>.
                ${meanInterpretation}
            </p>

            <p>
                The theoretical aggregate loss standard deviation is
                <strong>${money(result.theoretical_standard_deviation)}</strong>,
                compared with a simulated value of
                <strong>${money(result.simulated_standard_deviation)}</strong>.
                The relative difference is
                <strong>${sdRelativeDifference.toFixed(2)}%</strong>.
                ${sdInterpretation}
            </p>

            <p>
                At the selected confidence level, VaR is
                <strong>${money(result.var)}</strong>.
                This represents a high quantile of the aggregate loss distribution:
                losses are expected to exceed this level only in the remaining
                tail probability.
            </p>

            <p>
                TVaR is
                <strong>${money(result.tvar)}</strong>.
                ${tailInterpretation}
                Therefore, TVaR provides additional information about the severity
                of extreme losses beyond the VaR threshold.
            </p>

            <p>
                Overall, the close agreement between the theoretical and simulated
                moments validates the Monte Carlo implementation of the compound
                Poisson model with lognormal claim severity.
            </p>
        `;
}

//http
async function postJson(url, data) {

    const response =
        await fetch(
            url,
            {
                method: "POST",

                headers: {
                    "Content-Type":
                        "application/json",
                },

                body:
                    JSON.stringify(data),
            }
        );


    if (!response.ok) {

        const message =
            await response.text();

        throw new Error(message);
    }


    return await response.json();
}



//parsing
function numberValue(id) {

    return Number(
        document
            .getElementById(id)
            .value
    );
}


function parseVector(text) {

    return text
        .split(",")
        .map(value =>
            Number(value.trim())
        );
}


function parseMatrix(text) {

    return text
        .trim()
        .split("\n")
        .map(row =>
            parseVector(row)
        );
}




//display
function setText(id, value) {

    document
        .getElementById(id)
        .textContent = value;
}


function number(value) {

    return Number(value)
        .toFixed(6);
}


function percent(value) {

    return (
        Number(value) * 100
    ).toFixed(4) + "%";
}


function money(value) {

    return Number(value)
        .toLocaleString(
            "en-US",
            {
                minimumFractionDigits: 2,
                maximumFractionDigits: 2,
            }
        );
}


function interval(lower, upper) {

    return (
        "[" +
        number(lower) +
        ", " +
        number(upper) +
        "]"
    );
}