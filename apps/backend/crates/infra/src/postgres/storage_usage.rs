//! Where stored files are used.

use async_trait::async_trait;
use backend_domain::{error::AppError, storage::ports::StorageUsage};
use sqlx::PgPool;

use super::rows::database_error;

/// Looks for keys in the tables `Course`, `Lesson` and `user`.
#[derive(Clone, Debug)]
pub struct PgStorageUsage {
    pool: PgPool,
}

impl PgStorageUsage {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl StorageUsage for PgStorageUsage {
    async fn is_used_by_course_or_lesson(&self, key: &str) -> Result<bool, AppError> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM "Course" WHERE "fileKey" = $1)
                   OR EXISTS (SELECT FROM "Lesson" WHERE "thumbnailKey" = $1 OR "videoKey" = $1)
                   AS "is_used!""#,
            key
        )
        .fetch_one(&self.pool)
        .await
        .map_err(database_error)
    }

    async fn is_picture_of_user(&self, key: &str) -> Result<bool, AppError> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT FROM "user" WHERE image = $1) AS "is_used!""#,
            key
        )
        .fetch_one(&self.pool)
        .await
        .map_err(database_error)
    }
}
