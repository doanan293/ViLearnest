//! Ports that every feature may need.

use time::OffsetDateTime;

/// Tells the time, so tests can choose it.
pub trait Clock: Send + Sync {
    /// The current time, in UTC.
    fn now(&self) -> OffsetDateTime;
}

/// Makes ids for new rows.
pub trait IdGenerator: Send + Sync {
    /// An id that no row has yet.
    fn new_id(&self) -> String;
}
