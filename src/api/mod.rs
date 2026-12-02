pub mod actuarial;
pub mod derivatives;
pub mod health;
pub mod risk;

use axum::{
    Router,
    routing::{get, post},
};

use tower_http::services::{ServeDir, ServeFile};

pub fn create_router() -> Router {
    let static_files = ServeDir::new("static");

    Router::new()
        .route("/health", get(health::health))
        .route("/api/derivatives", post(derivatives::analyze_derivatives))
        .route("/api/risk", post(risk::analyze_risk))
        .route("/api/actuarial", post(actuarial::analyze_actuarial))
        .route_service("/", ServeFile::new("static/index.html"))
        .nest_service("/static", static_files)
}
