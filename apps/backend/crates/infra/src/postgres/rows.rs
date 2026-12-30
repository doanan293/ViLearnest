//! Conversions that every repository needs.

use backend_domain::error::AppError;
use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};

/// The columns have no time zone and hold UTC.
pub(crate) fn to_column(moment: OffsetDateTime) -> PrimitiveDateTime {
    let moment = moment.to_offset(UtcOffset::UTC);
    PrimitiveDateTime::new(moment.date(), moment.time())
}

/// A failed query is our fault, or the database is not there.
pub(crate) fn database_error(error: sqlx::Error) -> AppError {
    match error {
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
            AppError::unavailable("DATABASE_UNAVAILABLE", "Try again in a moment").caused_by(error)
        }
        other => AppError::internal(other),
    }
}
