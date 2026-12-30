//! What the dashboard needs from the outside.

use std::collections::BTreeMap;

use async_trait::async_trait;
use time::Date;

use super::stats::DashboardStats;
use crate::error::AppError;

/// Counts things.
#[async_trait]
pub trait DashboardReader: Send + Sync {
    /// The totals of today.
    async fn totals(&self) -> Result<DashboardStats, AppError>;

    /// Active enrollments that began on `first` or later, for each day in UTC that has any.
    async fn enrollments_by_day(&self, first: Date) -> Result<BTreeMap<Date, i64>, AppError>;
}
