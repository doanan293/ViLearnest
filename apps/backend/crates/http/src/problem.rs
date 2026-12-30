//! The one place that turns errors into responses.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use backend_domain::error::{AppError, ErrorKind};
use serde::Serialize;

const PROBLEM_JSON: HeaderValue = HeaderValue::from_static("application/problem+json");

/// An error response, as RFC 9457 describes it.
#[derive(Debug)]
pub struct Problem {
    status: StatusCode,
    code: &'static str,
    detail: String,
}

/// What handlers return.
pub type HttpResult<T> = Result<T, Problem>;

#[derive(Serialize)]
struct ProblemBody<'a> {
    r#type: &'static str,
    title: &'static str,
    status: u16,
    detail: &'a str,
    code: &'static str,
}

impl From<AppError> for Problem {
    fn from(error: AppError) -> Self {
        let status = status_of(error.kind);
        if status.is_server_error() {
            tracing::error!(code = error.code, cause = ?error.source, "{}", error.detail);
        }
        Self {
            status,
            code: error.code,
            detail: error.detail,
        }
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let body = ProblemBody {
            r#type: "about:blank",
            title: self.status.canonical_reason().unwrap_or("Error"),
            status: self.status.as_u16(),
            detail: &self.detail,
            code: self.code,
        };
        (self.status, [(CONTENT_TYPE, PROBLEM_JSON)], Json(body)).into_response()
    }
}

/// Answers a path that does not exist.
pub async fn route_not_found() -> Problem {
    AppError::not_found("ROUTE_NOT_FOUND", "There is nothing at this address").into()
}

/// Answers a path that exists, but not for this method.
pub async fn method_not_allowed() -> Problem {
    Problem {
        status: StatusCode::METHOD_NOT_ALLOWED,
        code: "METHOD_NOT_ALLOWED",
        detail: "This address does not accept this method".to_owned(),
    }
}

fn status_of(kind: ErrorKind) -> StatusCode {
    match kind {
        ErrorKind::InvalidInput => StatusCode::BAD_REQUEST,
        ErrorKind::Unauthenticated => StatusCode::UNAUTHORIZED,
        ErrorKind::Forbidden => StatusCode::FORBIDDEN,
        ErrorKind::NotFound => StatusCode::NOT_FOUND,
        ErrorKind::Conflict => StatusCode::CONFLICT,
        ErrorKind::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        ErrorKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        ErrorKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
