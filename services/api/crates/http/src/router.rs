//! Builds the router.

use axum::{Router, http::StatusCode, routing::get};
use tower_http::trace::TraceLayer;

use crate::problem::{method_not_allowed, route_not_found};

/// Every route of the API.
pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(TraceLayer::new_for_http())
}

async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}
