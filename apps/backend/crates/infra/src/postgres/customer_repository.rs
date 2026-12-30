//! Who a learner is at the payment provider.

use async_trait::async_trait;
use backend_domain::{
    enrollments::ports::CustomerRepository, error::AppError, ids::UserId,
    profiles::profile::user_not_found,
};
use sqlx::PgPool;

use super::rows::database_error;

/// Works on the column `user.stripeCustomerId`.
#[derive(Clone, Debug)]
pub struct PgCustomerRepository {
    pool: PgPool,
}

impl PgCustomerRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CustomerRepository for PgCustomerRepository {
    async fn find(&self, user: &UserId) -> Result<Option<String>, AppError> {
        let id = sqlx::query_scalar!(
            r#"SELECT "stripeCustomerId" FROM "user" WHERE id = $1"#,
            user.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(id.flatten())
    }

    async fn remember(&self, user: &UserId, customer_id: &str) -> Result<String, AppError> {
        let id = sqlx::query_scalar!(
            r#"UPDATE "user" SET "stripeCustomerId" = COALESCE("stripeCustomerId", $2)
               WHERE id = $1 RETURNING "stripeCustomerId" AS "id!""#,
            user.as_str(),
            customer_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        id.ok_or_else(user_not_found)
    }
}
