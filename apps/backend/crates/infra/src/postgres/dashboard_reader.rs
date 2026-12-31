//! Counts for the admin dashboard.

use std::collections::BTreeMap;

use async_trait::async_trait;
use backend_domain::{
    dashboard::{ports::DashboardReader, stats::DashboardStats},
    error::AppError,
};
use sqlx::PgPool;
use time::Date;

use super::rows::database_error;

/// Counts rows.
#[derive(Clone, Debug)]
pub struct PgDashboardReader {
    pool: PgPool,
}

impl PgDashboardReader {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DashboardReader for PgDashboardReader {
    async fn totals(&self) -> Result<DashboardStats, AppError> {
        sqlx::query_as!(
            DashboardStats,
            r#"SELECT (SELECT count(*) FROM "user") AS "signups!",
                      (SELECT count(DISTINCT "userId") FROM "Enrollment" WHERE status = 'Active')
                          AS "customers!",
                      (SELECT count(*) FROM "Course") AS "courses!",
                      (SELECT count(*) FROM "Lesson") AS "lessons!""#
        )
        .fetch_one(&self.pool)
        .await
        .map_err(database_error)
    }

    async fn enrollments_by_day(&self, first: Date) -> Result<BTreeMap<Date, i64>, AppError> {
        let rows = sqlx::query!(
            r#"SELECT COALESCE("activatedAt", "createdAt")::date AS "day!",
                      count(*) AS "enrollments!"
               FROM "Enrollment"
               WHERE status = 'Active' AND COALESCE("activatedAt", "createdAt") >= $1::date
               GROUP BY 1"#,
            first
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(rows
            .into_iter()
            .map(|row| (row.day, row.enrollments))
            .collect())
    }
}
