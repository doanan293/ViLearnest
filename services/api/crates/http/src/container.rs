//! Builds everything the server needs. The only file that knows the `infra` crate.

use api_infra::postgres::{connect, migrator};
use secrecy::{ExposeSecret, SecretString};

pub use api_infra::postgres::migrator::MigrationError;

/// What the `migrate` command does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MigrateMode {
    /// Runs new migrations.
    Run,
    /// Says whether `Adopt` would work, and changes nothing.
    Check,
    /// Takes over a database that Drizzle built.
    Adopt,
}

/// Runs the `migrate` command.
///
/// # Errors
///
/// When the database does not answer, or is not in the state that `mode` needs.
pub async fn migrate(database_url: &SecretString, mode: MigrateMode) -> Result<(), MigrationError> {
    let pool = connect(database_url.expose_secret())?;
    match mode {
        MigrateMode::Run => migrator::run(&pool).await,
        MigrateMode::Check => migrator::check(&pool).await,
        MigrateMode::Adopt => migrator::adopt(&pool).await,
    }
}
