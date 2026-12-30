//! Runs migrations.

use sqlx::{PgPool, migrate::MigrateError};

use super::is_transaction_pooler;

/// Why a database was left as it was.
#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    /// Migrations hold a lock for a whole connection, which a transaction pooler cannot keep.
    #[error("use the direct address of the database, not the one with `-pooler`")]
    Pooled,
    /// A migration failed.
    #[error(transparent)]
    Migrate(#[from] MigrateError),
    /// The address of the database cannot be read.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Runs every migration that has not run yet.
///
/// # Errors
///
/// When a migration fails, or for the address of a pooler.
pub async fn run(pool: &PgPool) -> Result<(), MigrationError> {
    if is_transaction_pooler(pool.connect_options().get_host()) {
        return Err(MigrationError::Pooled);
    }
    Ok(sqlx::migrate!("../../migrations").run(pool).await?)
}
