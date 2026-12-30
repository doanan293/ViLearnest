//! Users and their ways to sign in.

use async_trait::async_trait;
use backend_domain::{
    accounts::{
        email::Email,
        ports::{Credentials, NewUser, UserRepository},
        social::SocialIdentity,
        user::{Ban, User},
    },
    actor::Role,
    error::AppError,
    ids::UserId,
};
use sqlx::{PgConnection, PgPool};
use time::PrimitiveDateTime;

use super::rows::database_error;

/// Marks the row in `account` that holds a password.
const PASSWORD_PROVIDER: &str = "credential";

/// Reads and writes the tables `user` and `account`.
#[derive(Clone, Debug)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// The columns of `user` that the account rules need.
pub(crate) struct UserRow {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) email: String,
    pub(crate) email_verified: bool,
    pub(crate) image: Option<String>,
    pub(crate) role: Option<String>,
    pub(crate) banned: Option<bool>,
    pub(crate) ban_expires: Option<PrimitiveDateTime>,
}

impl TryFrom<UserRow> for User {
    type Error = AppError;

    fn try_from(row: UserRow) -> Result<Self, AppError> {
        let ban = Ban {
            until: row.ban_expires.map(PrimitiveDateTime::assume_utc),
        };
        Ok(Self {
            id: UserId::new(row.id),
            name: row.name,
            email: Email::parse(&row.email).map_err(AppError::internal)?,
            is_email_verified: row.email_verified,
            image: row.image,
            role: Role::parse(row.role.as_deref()),
            ban: row.banned.unwrap_or(false).then_some(ban),
        })
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, AppError> {
        let row = sqlx::query_as!(
            UserRow,
            r#"SELECT id, name, email, "emailVerified" AS email_verified, image, role, banned,
                      "banExpires" AS ban_expires
               FROM "user" WHERE email = $1"#,
            email.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        row.map(User::try_from).transpose()
    }

    async fn find_credentials(&self, email: &Email) -> Result<Option<Credentials>, AppError> {
        let Some(user) = self.find_by_email(email).await? else {
            return Ok(None);
        };
        let password_hash = sqlx::query_scalar!(
            r#"SELECT password FROM account WHERE "userId" = $1 AND "providerId" = $2"#,
            user.id.as_str(),
            PASSWORD_PROVIDER
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?
        .flatten();
        Ok(Some(Credentials {
            user,
            password_hash,
        }))
    }

    async fn create_with_password(&self, user: &NewUser) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let created = sqlx::query!(
            r#"INSERT INTO "user" (id, name, email) VALUES ($1, $2, $3)
               ON CONFLICT (email) DO NOTHING"#,
            user.id.as_str(),
            user.name,
            user.email.as_str()
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        if created.rows_affected() == 0 {
            return Ok(false);
        }
        insert_password(&mut transaction, &user.id, &user.password_hash).await?;
        transaction.commit().await.map_err(database_error)?;
        Ok(true)
    }

    async fn find_by_social(&self, identity: &SocialIdentity) -> Result<Option<User>, AppError> {
        let row = sqlx::query_as!(
            UserRow,
            r#"SELECT u.id, u.name, u.email, u."emailVerified" AS email_verified, u.image, u.role,
                      u.banned, u."banExpires" AS ban_expires
               FROM account a JOIN "user" u ON u.id = a."userId"
               WHERE a."providerId" = $1 AND a."accountId" = $2
               ORDER BY a."createdAt" LIMIT 1"#,
            identity.provider.as_str(),
            identity.account_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        row.map(User::try_from).transpose()
    }

    async fn create_with_social(
        &self,
        id: &UserId,
        email: &Email,
        identity: &SocialIdentity,
    ) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let created = sqlx::query!(
            r#"INSERT INTO "user" (id, name, email, "emailVerified", image)
               VALUES ($1, $2, $3, true, $4) ON CONFLICT (email) DO NOTHING"#,
            id.as_str(),
            identity.display_name(email),
            email.as_str(),
            identity.image
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        if created.rows_affected() == 0 {
            return Ok(false);
        }
        insert_link(&mut transaction, id, identity).await?;
        transaction.commit().await.map_err(database_error)?;
        Ok(true)
    }

    async fn link_social(&self, id: &UserId, identity: &SocialIdentity) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        if prove_email(&mut transaction, id).await? {
            remove_access(&mut transaction, id).await?;
        }
        insert_link(&mut transaction, id, identity).await?;
        transaction.commit().await.map_err(database_error)
    }

    async fn mark_email_verified(&self, id: &UserId) -> Result<(), AppError> {
        sqlx::query!(
            r#"UPDATE "user" SET "emailVerified" = true WHERE id = $1"#,
            id.as_str()
        )
        .execute(&self.pool)
        .await
        .map(drop)
        .map_err(database_error)
    }

    async fn claim(&self, id: &UserId) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        if prove_email(&mut transaction, id).await? {
            remove_access(&mut transaction, id).await?;
        }
        transaction.commit().await.map_err(database_error)
    }

    async fn reset_password(&self, id: &UserId, password_hash: &str) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let was_unproven = prove_email(&mut transaction, id).await?;
        sqlx::query!(
            r#"DELETE FROM account WHERE "userId" = $1 AND ("providerId" = $2 OR $3)"#,
            id.as_str(),
            PASSWORD_PROVIDER,
            was_unproven
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        insert_password(&mut transaction, id, password_hash).await?;
        end_sessions(&mut transaction, id).await?;
        transaction.commit().await.map_err(database_error)
    }
}

/// Marks the address as proven, locks the user and says whether it was unproven before.
async fn prove_email(connection: &mut PgConnection, id: &UserId) -> Result<bool, AppError> {
    let was_verified = sqlx::query_scalar!(
        r#"SELECT "emailVerified" FROM "user" WHERE id = $1 FOR UPDATE"#,
        id.as_str()
    )
    .fetch_one(&mut *connection)
    .await
    .map_err(database_error)?;
    sqlx::query!(
        r#"UPDATE "user" SET "emailVerified" = true WHERE id = $1"#,
        id.as_str()
    )
    .execute(connection)
    .await
    .map_err(database_error)?;
    Ok(!was_verified)
}

/// Removes every password, link and session.
async fn remove_access(connection: &mut PgConnection, id: &UserId) -> Result<(), AppError> {
    sqlx::query!(r#"DELETE FROM account WHERE "userId" = $1"#, id.as_str())
        .execute(&mut *connection)
        .await
        .map_err(database_error)?;
    end_sessions(connection, id).await
}

/// The caller holds a lock on the user, so two sign-ins at once make one link.
async fn insert_link(
    connection: &mut PgConnection,
    id: &UserId,
    identity: &SocialIdentity,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"INSERT INTO account (id, "accountId", "providerId", "userId")
           SELECT gen_random_uuid()::text, $1, $2, $3
           WHERE NOT EXISTS (
               SELECT FROM account WHERE "accountId" = $1 AND "providerId" = $2
           )"#,
        identity.account_id,
        identity.provider.as_str(),
        id.as_str()
    )
    .execute(connection)
    .await
    .map(drop)
    .map_err(database_error)
}

/// Better Auth uses the user's id as the account id of a password.
async fn insert_password(
    connection: &mut PgConnection,
    id: &UserId,
    password_hash: &str,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"INSERT INTO account (id, "accountId", "providerId", "userId", password)
           VALUES (gen_random_uuid()::text, $1, $2, $1, $3)"#,
        id.as_str(),
        PASSWORD_PROVIDER,
        password_hash
    )
    .execute(connection)
    .await
    .map(drop)
    .map_err(database_error)
}

/// Ends the sessions of this API and of the old one, which may still run next to it.
async fn end_sessions(connection: &mut PgConnection, id: &UserId) -> Result<(), AppError> {
    sqlx::query!(
        r#"DELETE FROM "UserSession" WHERE "userId" = $1"#,
        id.as_str()
    )
    .execute(&mut *connection)
    .await
    .map_err(database_error)?;
    sqlx::query!(r#"DELETE FROM session WHERE "userId" = $1"#, id.as_str())
        .execute(connection)
        .await
        .map(drop)
        .map_err(database_error)
}
