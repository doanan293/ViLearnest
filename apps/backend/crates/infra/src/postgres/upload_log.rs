//! Which uploads were allowed.

use async_trait::async_trait;
use backend_domain::{
    error::AppError,
    storage::{ports::UploadLog, upload::UploadRecord},
};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::rows::{database_error, to_column};

/// Reads and writes the table `Upload`.
#[derive(Clone, Debug)]
pub struct PgUploadLog {
    pool: PgPool,
}

impl PgUploadLog {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UploadLog for PgUploadLog {
    async fn record(&self, upload: &UploadRecord) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        // Requests of one user wait for each other here, so that many at once cannot all be the last.
        sqlx::query!(
            r#"SELECT id FROM "user" WHERE id = $1 FOR UPDATE"#,
            upload.user.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        let (max, since) = upload.quota.map_or((None, upload.at), |quota| {
            (Some(quota.max), upload.at - quota.period)
        });
        let saved = sqlx::query!(
            r#"INSERT INTO "Upload" (key, "userId", "createdAt")
               SELECT $1, $2, $3
               WHERE $4::bigint IS NULL OR $4 > (
                   SELECT count(*) FROM "Upload" WHERE "userId" = $2 AND "createdAt" > $5
               )"#,
            upload.key,
            upload.user.as_str(),
            to_column(upload.at),
            max,
            to_column(since)
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(saved.rows_affected() == 1)
    }

    async fn oldest_before(
        &self,
        moment: OffsetDateTime,
        count: i64,
    ) -> Result<Vec<String>, AppError> {
        sqlx::query_scalar!(
            r#"SELECT key FROM "Upload" WHERE "createdAt" < $1 ORDER BY "createdAt" LIMIT $2"#,
            to_column(moment),
            count
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)
    }

    async fn forget(&self, key: &str) -> Result<(), AppError> {
        sqlx::query!(r#"DELETE FROM "Upload" WHERE key = $1"#, key)
            .execute(&self.pool)
            .await
            .map_err(database_error)?;
        Ok(())
    }
}
