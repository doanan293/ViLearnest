//! Sessions.

use async_trait::async_trait;
use backend_domain::{
    accounts::{ports::SessionRepository, session::Session, user::User},
    error::AppError,
};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::{
    rows::{database_error, to_column},
    user_repository::UserRow,
};

/// Reads and writes the table `UserSession`.
#[derive(Clone, Debug)]
pub struct PgSessionRepository {
    pool: PgPool,
}

impl PgSessionRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SessionRepository for PgSessionRepository {
    /// Also removes the user's sessions that have ended, so the table does not grow for ever.
    async fn create(&self, session: &Session) -> Result<(), AppError> {
        sqlx::query!(
            r#"WITH ended AS (
                   DELETE FROM "UserSession" WHERE "userId" = $2 AND "expiresAt" < now()
               )
               INSERT INTO "UserSession" ("idHash", "userId", "expiresAt") VALUES ($1, $2, $3)"#,
            session.id_hash,
            session.user_id.as_str(),
            to_column(session.expires_at)
        )
        .execute(&self.pool)
        .await
        .map(drop)
        .map_err(database_error)
    }

    async fn find(&self, id_hash: &str) -> Result<Option<(Session, User)>, AppError> {
        let row = sqlx::query!(
            r#"SELECT s."expiresAt" AS expires_at, u.id, u.name, u.email,
                      u."emailVerified" AS email_verified, u.image, u.role, u.banned,
                      u."banExpires" AS ban_expires
               FROM "UserSession" s JOIN "user" u ON u.id = s."userId"
               WHERE s."idHash" = $1"#,
            id_hash
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let user = User::try_from(UserRow {
            id: row.id,
            name: row.name,
            email: row.email,
            email_verified: row.email_verified,
            image: row.image,
            role: row.role,
            banned: row.banned,
            ban_expires: row.ban_expires,
        })?;
        let session = Session {
            id_hash: id_hash.to_owned(),
            user_id: user.id.clone(),
            expires_at: row.expires_at.assume_utc(),
        };
        Ok(Some((session, user)))
    }

    async fn extend(&self, id_hash: &str, expires_at: OffsetDateTime) -> Result<(), AppError> {
        sqlx::query!(
            r#"UPDATE "UserSession" SET "expiresAt" = $2 WHERE "idHash" = $1"#,
            id_hash,
            to_column(expires_at)
        )
        .execute(&self.pool)
        .await
        .map(drop)
        .map_err(database_error)
    }

    async fn delete(&self, id_hash: &str) -> Result<(), AppError> {
        sqlx::query!(r#"DELETE FROM "UserSession" WHERE "idHash" = $1"#, id_hash)
            .execute(&self.pool)
            .await
            .map(drop)
            .map_err(database_error)
    }
}
