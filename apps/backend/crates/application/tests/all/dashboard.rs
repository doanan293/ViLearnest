//! Numbers for admins.

use std::{collections::BTreeMap, sync::Arc};

use async_trait::async_trait;
use backend_application::dashboard::{
    get_dashboard_stats::GetDashboardStats, get_enrollment_stats::GetEnrollmentStats,
};
use backend_domain::{
    actor::Role,
    dashboard::{ports::DashboardReader, stats::DashboardStats},
    error::AppError,
};
use time::Date;

use crate::{courses::actor, fakes::FakeClock};

struct FakeDashboard;

#[async_trait]
impl DashboardReader for FakeDashboard {
    async fn totals(&self) -> Result<DashboardStats, AppError> {
        Ok(DashboardStats {
            signups: 7,
            ..DashboardStats::default()
        })
    }

    async fn enrollments_by_day(&self, first: Date) -> Result<BTreeMap<Date, i64>, AppError> {
        Ok(BTreeMap::from([(first, 2)]))
    }
}

#[tokio::test]
async fn admins_see_the_numbers_and_learners_do_not() {
    let stats = GetDashboardStats::new(Arc::new(FakeDashboard));
    let chart = GetEnrollmentStats::new(Arc::new(FakeDashboard), Arc::new(FakeClock::new()));
    let (admin, learner) = (actor("a", Role::Admin), actor("b", Role::User));
    assert_eq!(stats.execute(&admin).await.unwrap().signups, 7);
    let days = chart.execute(&admin).await.unwrap();
    assert_eq!((days.len(), days[0].enrollments), (30, 2));
    assert_eq!(days[29].date.to_string(), "1970-01-01");
    assert_eq!(
        stats.execute(&learner).await.unwrap_err().code,
        "ADMIN_REQUIRED"
    );
    assert_eq!(
        chart.execute(&learner).await.unwrap_err().code,
        "ADMIN_REQUIRED"
    );
}
