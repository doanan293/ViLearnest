//! The one error type of business rules, use cases and ports.

use std::error::Error;

/// What went wrong, in terms a caller can act on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// The input breaks a rule.
    InvalidInput,
    /// Nobody is signed in, or the credentials are wrong.
    Unauthenticated,
    /// The signed-in user may not do this.
    Forbidden,
    /// The thing does not exist, or the user may not know that it does.
    NotFound,
    /// The current state does not allow this.
    Conflict,
    /// Too many tries.
    RateLimited,
    /// Another service does not answer.
    Unavailable,
    /// A bug or a broken database. The cause is logged, never shown.
    Internal,
}

/// An error with a stable code that clients translate.
#[derive(Debug, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct AppError {
    /// Decides the HTTP status.
    pub kind: ErrorKind,
    /// Stable `UPPER_SNAKE_CASE` name.
    pub code: &'static str,
    /// Explanation in English, safe to show.
    pub detail: String,
    /// What caused it, for the log only.
    pub source: Option<Box<dyn Error + Send + Sync>>,
}

macro_rules! constructor {
    ($name:ident, $kind:ident) => {
        #[doc = concat!("An error of kind [`ErrorKind::", stringify!($kind), "`].")]
        pub fn $name(code: &'static str, detail: impl Into<String>) -> Self {
            Self {
                kind: ErrorKind::$kind,
                code,
                detail: detail.into(),
                source: None,
            }
        }
    };
}

impl AppError {
    constructor!(invalid_input, InvalidInput);
    constructor!(unauthenticated, Unauthenticated);
    constructor!(forbidden, Forbidden);
    constructor!(not_found, NotFound);
    constructor!(conflict, Conflict);
    constructor!(rate_limited, RateLimited);
    constructor!(unavailable, Unavailable);

    /// A failure on our side. Clients see only the code.
    pub fn internal(cause: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self {
            kind: ErrorKind::Internal,
            code: "INTERNAL_ERROR",
            detail: "Something went wrong".to_owned(),
            source: Some(cause.into()),
        }
    }

    /// Adds the cause, for the log.
    #[must_use]
    pub fn caused_by(mut self, cause: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        self.source = Some(cause.into());
        self
    }
}
