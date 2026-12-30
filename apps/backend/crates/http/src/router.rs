//! Builds the router.

use std::sync::Arc;

use axum::{
    Router,
    extract::Request,
    http::{HeaderValue, Method, StatusCode, header::CONTENT_TYPE},
    middleware::from_fn_with_state,
    routing::get,
};
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::{Level, Span};

use crate::{
    container::Container,
    origin::check_origin,
    problem::{method_not_allowed, route_not_found},
    routes::{
        accounts, admin_courses, admin_dashboard, admin_users, courses, enrollments, lessons,
        profile, social, storage, stripe_webhook,
    },
};

/// Every route of the API.
pub fn router(container: Container) -> Router {
    let app = Arc::new(container);
    let api = Router::new()
        .nest("/api/v1/auth", accounts::routes(&app))
        .nest("/api/v1/courses", courses::routes())
        .nest("/api/v1/enrollments", enrollments::routes())
        .nest("/api/v1/lessons", lessons::routes())
        .nest("/api/v1/profile", profile::routes())
        .nest("/api/v1/storage", storage::routes())
        .nest("/api/v1/admin", admin_courses::routes())
        .nest("/api/v1/admin/users", admin_users::routes())
        .nest("/api/v1/admin/dashboard", admin_dashboard::routes())
        .merge(social::callback_routes())
        .layer(from_fn_with_state(app.clone(), check_origin));
    Router::new()
        .route("/health", get(health))
        .merge(api)
        .merge(stripe_webhook::routes())
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        // Outside the fallbacks, or the browser's question before a request would end there.
        .layer(cors(&app))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(app)
}

async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}

/// Leaves out the query, which can hold a sign-in code.
fn request_span(request: &Request) -> Span {
    tracing::info_span!("request", method = %request.method(), path = request.uri().path())
}

/// During development the web app has another port, so the browser asks before each request.
fn cors(app: &Container) -> CorsLayer {
    let origins = app.origins.as_slice().iter();
    CorsLayer::new()
        .allow_origin(
            origins
                .filter_map(|origin| origin.parse().ok())
                .collect::<Vec<HeaderValue>>(),
        )
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([CONTENT_TYPE])
        .allow_credentials(true)
}
