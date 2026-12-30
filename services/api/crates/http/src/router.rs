//! Builds the router.

use axum::{Router, http::StatusCode, routing::get};
use tower_http::trace::TraceLayer;

/// Every route of the API.
pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http())
}

async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}
