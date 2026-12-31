//! `PostgreSQL` adapters.

pub mod code_repository;
pub mod course_importer;
pub mod course_reader;
pub mod course_writer;
pub mod customer_repository;
pub mod dashboard_reader;
pub mod enrollment_repository;
pub mod learning_repository;
pub mod migrator;
pub mod profile_repository;
mod rows;
pub mod session_repository;
pub mod storage_usage;
pub mod translation_store;
pub mod upload_log;
pub mod user_repository;

pub use sqlx::PgPool;

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;

const MAX_CONNECTIONS: u32 = 10;
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(10);

/// Opens a pool. Connections are made when they are first needed.
///
/// Statements keep their names, also behind the transaction pooler of Neon, which follows them from
/// one connection to the next. It cannot do that for a statement without a name.
///
/// # Errors
///
/// When the URL cannot be read. The error does not contain the URL.
pub fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect_lazy(database_url)
}

fn is_transaction_pooler(host: &str) -> bool {
    host.split('.')
        .next()
        .is_some_and(|name| name.ends_with("-pooler"))
}

#[cfg(test)]
mod tests {
    use super::{migrator::MigrationError, *};

    #[test]
    fn recognises_the_pooled_host_of_neon() {
        assert!(is_transaction_pooler(
            "ep-cool-name-pooler.eu-central-1.aws.neon.tech"
        ));
        assert!(!is_transaction_pooler(
            "ep-cool-name.eu-central-1.aws.neon.tech"
        ));
        assert!(!is_transaction_pooler("localhost"));
    }

    #[test]
    fn a_broken_url_is_not_repeated_in_the_error() {
        let error = connect("postgres://user:hunter2@[bad").unwrap_err();
        assert!(!error.to_string().contains("hunter2"));
    }

    #[tokio::test]
    async fn migrations_refuse_a_pooler() {
        let pool = connect("postgres://u@x-pooler.invalid/app").unwrap();
        assert!(matches!(
            migrator::run(&pool).await,
            Err(MigrationError::Pooled)
        ));
    }
}
