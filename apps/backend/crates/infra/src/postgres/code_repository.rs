//! One-time codes.

use async_trait::async_trait;
use backend_domain::{
    accounts::{
        code::{COUNTED_FOR, CodePurpose, MAX_ATTEMPTS, MAX_CODES, RESEND_WAIT, StoredCode},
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
            r#"INSERT INTO "EmailCode" AS e (email, purpose, "codeHash", "expiresAt", "countedFrom")
               VALUES ($1, $2, $3, $4, $6)
               ON CONFLICT (email, purpose) DO UPDATE
               SET "codeHash" = excluded."codeHash", "expiresAt" = excluded."expiresAt", attempts = 0,
                   "sentCount" = CASE WHEN e."countedFrom" <= $7 THEN 1 ELSE e."sentCount" + 1 END,
                   "countedFrom" = CASE WHEN e."countedFrom" <= $7 THEN $6 ELSE e."countedFrom" END
               WHERE e."expiresAt" <= $5 AND (e."sentCount" < $8 OR e."countedFrom" <= $7)"#,
            email.as_str(),
            purpose.as_str(),
            code.code_hash,
            to_column(code.expires_at),
            to_column(code.expires_at - RESEND_WAIT),
            to_column(code.sent_at()),
            to_column(code.sent_at() - COUNTED_FOR),
            MAX_CODES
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
