//! The totals on the dashboard.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    dashboard::{ports::DashboardReader, stats::DashboardStats},
    error::AppError,
};

/// Counts users, courses and lessons.
pub struct GetDashboardStats {
    dashboard: Arc<dyn DashboardReader>,
}

impl GetDashboardStats {
    /// Needs the numbers.
    pub fn new(dashboard: Arc<dyn DashboardReader>) -> Self {
        Self { dashboard }
    }

    /// The totals.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`.
    pub async fn execute(&self, actor: &Actor) -> Result<DashboardStats, AppError> {
        actor.require_admin()?;
        self.dashboard.totals().await
    }
}
