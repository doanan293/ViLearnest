//! Refuses requests that another website sends with our visitor's cookie.

use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::header::{COOKIE, ORIGIN},
    middleware::Next,
    response::Response,
};
use backend_domain::error::AppError;

use crate::{container::Container, problem::Problem};

/// Checks requests that change something. With a cookie they need a trusted `Origin`; without one
/// they may leave it out, as programs do, but may not name somebody else's.
///
/// # Errors
///
/// `ORIGIN_NOT_ALLOWED` with status 403.
pub async fn check_origin(
    State(app): State<Arc<Container>>,
    request: Request,
    next: Next,
) -> Result<Response, Problem> {
    let is_allowed = match request.headers().get(ORIGIN) {
        Some(origin) => origin
            .to_str()
            .is_ok_and(|origin| app.origins.contains(origin)),
        None => !request.headers().contains_key(COOKIE),
    };
    if request.method().is_safe() || is_allowed {
        Ok(next.run(request).await)
    } else {
        Err(AppError::forbidden("ORIGIN_NOT_ALLOWED", "This website may not do this").into())
    }
}
