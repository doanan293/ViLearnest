//! The chart on the dashboard.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    dashboard::{
        ports::DashboardReader,
        stats::{EnrollmentDay, fill_days, first_day},
    },
    error::AppError,
    ports::Clock,
};

/// Counts new enrollments day by day.
pub struct GetEnrollmentStats {
    dashboard: Arc<dyn DashboardReader>,
    clock: Arc<dyn Clock>,
}

impl GetEnrollmentStats {
    /// Needs the numbers and the time.
    pub fn new(dashboard: Arc<dyn DashboardReader>, clock: Arc<dyn Clock>) -> Self {
        Self { dashboard, clock }
    }

    /// The last 30 days in UTC, today included.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`.
    pub async fn execute(&self, actor: &Actor) -> Result<Vec<EnrollmentDay>, AppError> {
        actor.require_admin()?;
        let today = self.clock.now().date();
        let counts = self.dashboard.enrollments_by_day(first_day(today)).await?;
        Ok(fill_days(today, &counts))
    }
}
