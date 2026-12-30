//! One-time codes.

use async_trait::async_trait;
use backend_domain::{
    accounts::{
        code::{CodePurpose, MAX_ATTEMPTS, RESEND_WAIT, StoredCode},
        email::Email,
        ports::CodeRepository,
    },
    error::AppError,
};
use sqlx::PgPool;

use super::rows::{database_error, to_column};

/// Reads and writes the table `EmailCode`.
#[derive(Clone, Debug)]
pub struct PgCodeRepository {
    pool: PgPool,
}

impl PgCodeRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CodeRepository for PgCodeRepository {
    async fn save(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code: &StoredCode,
    ) -> Result<bool, AppError> {
        let saved = sqlx::query!(
            r#"INSERT INTO "EmailCode" AS e (email, purpose, "codeHash", "expiresAt")
               VALUES ($1, $2, $3, $4)
               ON CONFLICT (email, purpose) DO UPDATE
               SET "codeHash" = excluded."codeHash", "expiresAt" = excluded."expiresAt", attempts = 0
               WHERE e."expiresAt" <= $5"#,
            email.as_str(),
            purpose.as_str(),
            code.code_hash,
            to_column(code.expires_at),
            to_column(code.expires_at - RESEND_WAIT)
        )
        .execute(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(saved.rows_affected() == 1)
    }

    async fn take_attempt(
        &self,
        email: &Email,
        purpose: CodePurpose,
    ) -> Result<Option<StoredCode>, AppError> {
        let row = sqlx::query!(
            r#"UPDATE "EmailCode" SET attempts = attempts + 1
               WHERE email = $1 AND purpose = $2 AND attempts < $3
               RETURNING "codeHash" AS code_hash, "expiresAt" AS expires_at"#,
            email.as_str(),
            purpose.as_str(),
            MAX_ATTEMPTS
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(row.map(|row| StoredCode {
            code_hash: row.code_hash,
            expires_at: row.expires_at.assume_utc(),
        }))
    }

    async fn consume(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code_hash: &str,
    ) -> Result<bool, AppError> {
        let deleted = sqlx::query!(
            r#"DELETE FROM "EmailCode" WHERE email = $1 AND purpose = $2 AND "codeHash" = $3"#,
            email.as_str(),
            purpose.as_str(),
            code_hash
        )
        .execute(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(deleted.rows_affected() == 1)
    }
}
