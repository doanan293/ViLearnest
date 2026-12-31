//! The one place that turns errors into responses.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use backend_domain::error::{AppError, ErrorKind};
use serde::Serialize;
use utoipa::{
    ToSchema,
    openapi::{Object, ObjectBuilder, Type},
};

const PROBLEM_JSON: HeaderValue = HeaderValue::from_static("application/problem+json");

/// Every code that an error can have. The document lists them, so a client can tell them apart.
pub const CODES: &[&str] = &[
    "ADMIN_REQUIRED",
    "AVATAR_NOT_ALLOWED",
    "CHAPTER_NOT_FOUND",
    "CHECKOUT_INVALID",
    "CHECKOUT_NOT_FOUND",
    "CHECKOUT_NOT_PAID",
    "CHECKOUT_NOT_YOURS",
    "COURSE_HAS_ENROLLMENTS",
    "COURSE_NOT_FOUND",
    "COURSE_SLUG_TAKEN",
    "DATABASE_UNAVAILABLE",
    "EMAIL_NOT_SENT",
    "EMAIL_NOT_VERIFIED",
    "ENROLLMENT_NOT_FOUND",
    "FILE_EMPTY",
    "FILE_IN_USE",
    "FILE_MISSING",
    "FILE_NOT_YOURS",
    "FILE_TOO_LARGE",
    "FILE_TYPE_NOT_ALLOWED",
    "INTERNAL_ERROR",
    "INVALID_CODE",
    "INVALID_COURSE",
    "INVALID_CREDENTIALS",
    "INVALID_EMAIL",
    "INVALID_EVENT",
    "INVALID_NAME",
    "INVALID_ORDER",
    "INVALID_PASSWORD",
    "INVALID_PRICE",
    "INVALID_PROFILE",
    "INVALID_RETURN_ADDRESS",
    "INVALID_SIGNATURE",
    "LESSON_NOT_FOUND",
    "METHOD_NOT_ALLOWED",
    "NOT_ENROLLED",
    "ORIGIN_NOT_ALLOWED",
    "PAYMENT_UNAVAILABLE",
    "ROUTE_NOT_FOUND",
    "SESSION_REQUIRED",
    "SOCIAL_EMAIL_NOT_VERIFIED",
    "SOCIAL_SIGN_IN_DENIED",
    "SOCIAL_SIGN_IN_EXPIRED",
    "SOCIAL_SIGN_IN_FAILED",
    "STORAGE_UNAVAILABLE",
    "TITLE_REQUIRED",
    "TOO_MANY_REQUESTS",
    "TOO_MANY_UPLOADS",
    "USER_BANNED",
    "USER_NOT_FOUND",
    "VALIDATION_ERROR",
];

/// An error response, as RFC 9457 describes it.
#[derive(Debug)]
pub struct Problem {
    status: StatusCode,
    code: &'static str,
    detail: String,
}

/// What handlers return.
pub type HttpResult<T> = Result<T, Problem>;

/// What an error answer contains.
#[derive(Serialize, ToSchema)]
#[schema(as = Problem)]
pub struct ProblemBody<'a> {
    r#type: &'static str,
    title: &'static str,
    status: u16,
    detail: &'a str,
    #[schema(schema_with = code_schema)]
    code: &'static str,
}

fn code_schema() -> Object {
    ObjectBuilder::new()
        .schema_type(Type::String)
        .enum_values(Some(CODES.iter().copied()))
        .build()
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
