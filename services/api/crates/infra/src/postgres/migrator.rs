//! Runs migrations, and takes over a database that Drizzle built.

use std::collections::BTreeSet;

use sqlx::{
    PgConnection, PgPool,
    migrate::{MigrateError, Migrator},
};

use super::is_transaction_pooler;

/// The first migration: the schema that Drizzle left.
const BASELINE: i64 = 1;
const FINGERPRINT: &str = include_str!("schema_fingerprint.sql");
const EXPECTED_SCHEMA: &str = include_str!("../../../../expected-schema.txt");
/// `created_at` of the eight Drizzle migrations.
const DRIZZLE_MIGRATIONS: [i64; 8] = [
    1_780_139_861_283,
    1_781_432_393_843,
    1_781_443_561_538,
    1_781_492_353_804,
    1_782_734_312_490,
    1_782_734_564_036,
    1_792_220_000_000,
    1_792_240_000_000,
];

/// Why a database was left as it was.
#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    /// Migrations hold a lock for a whole connection, which a transaction pooler cannot keep.
    #[error("use the direct address of the database, not the one with `-pooler`")]
    Pooled,
    /// The database has tables, but this tool does not know them yet.
    #[error("this database was built by Drizzle: run `migrate --check`, then `migrate --adopt`")]
    NotAdopted,
    /// Some Drizzle migrations never ran.
    #[error("Drizzle migrations are missing, by creation time: {0:?}")]
    DrizzleIncomplete(Vec<i64>),
    /// The schema is not the one the first migration describes.
    #[error("the schema differs from the expected one:\n{}", .0.join("\n"))]
    SchemaDiffers(Vec<String>),
    /// A migration failed.
    #[error(transparent)]
    Migrate(#[from] MigrateError),
    /// The database does not answer or refuses a query.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

fn migrations() -> Migrator {
    sqlx::migrate!("../../migrations")
}

/// Runs every migration that has not run yet.
///
/// # Errors
///
/// [`MigrationError::NotAdopted`] for a Drizzle database, or when a migration fails.
pub async fn run(pool: &PgPool) -> Result<(), MigrationError> {
    refuse_pooler(pool)?;
    let mut connection = pool.acquire().await?;
    if !is_adopted(&mut connection).await? && has_table(&mut connection, "public.\"user\"").await? {
        return Err(MigrationError::NotAdopted);
    }
    Ok(migrations().run(pool).await?)
}

/// Says whether [`adopt`] would work. Changes nothing.
///
/// # Errors
///
/// The difference that stands in the way.
pub async fn check(pool: &PgPool) -> Result<(), MigrationError> {
    let mut transaction = pool.begin().await?;
    sqlx::query("SET TRANSACTION READ ONLY")
        .execute(&mut *transaction)
        .await?;
    if is_adopted(&mut transaction).await? {
        return Ok(());
    }
    check_drizzle(&mut transaction).await?;
    check_schema(&mut transaction).await
}

/// Marks the first migration as done on a database that Drizzle built, without running it.
///
/// # Errors
///
/// The same as [`check`]. Nothing is changed then.
pub async fn adopt(pool: &PgPool) -> Result<(), MigrationError> {
    refuse_pooler(pool)?;
    check(pool).await?;
    Ok(migrations().skip(pool, Some(BASELINE)).await?)
}

fn refuse_pooler(pool: &PgPool) -> Result<(), MigrationError> {
    let is_pooled = is_transaction_pooler(pool.connect_options().get_host());
    if is_pooled {
        Err(MigrationError::Pooled)
    } else {
        Ok(())
    }
}

async fn is_adopted(connection: &mut PgConnection) -> Result<bool, sqlx::Error> {
    has_table(connection, "public._sqlx_migrations").await
}

async fn has_table(connection: &mut PgConnection, name: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(name)
        .fetch_one(connection)
        .await
}

async fn check_drizzle(connection: &mut PgConnection) -> Result<(), MigrationError> {
    let applied: Vec<i64> = if has_table(connection, "drizzle.__drizzle_migrations").await? {
        sqlx::query_scalar("SELECT created_at FROM drizzle.__drizzle_migrations")
            .fetch_all(connection)
            .await?
    } else {
        Vec::new()
    };
    let missing: Vec<i64> = DRIZZLE_MIGRATIONS
        .into_iter()
        .filter(|created_at| !applied.contains(created_at))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(MigrationError::DrizzleIncomplete(missing))
    }
}

async fn check_schema(connection: &mut PgConnection) -> Result<(), MigrationError> {
    let lines = fingerprint(connection).await?;
    let actual: BTreeSet<&str> = lines.iter().map(|line| line.trim_end()).collect();
    let expected: BTreeSet<&str> = EXPECTED_SCHEMA.lines().map(str::trim_end).collect();
    let missing = expected.difference(&actual).map(|line| format!("- {line}"));
    let unexpected = actual.difference(&expected).map(|line| format!("+ {line}"));
    let differences: Vec<String> = missing.chain(unexpected).collect();
    if differences.is_empty() {
        Ok(())
    } else {
        Err(MigrationError::SchemaDiffers(differences))
    }
}

/// One line for every column, constraint, index, enum, trigger and function of the schema.
///
/// # Errors
///
/// When the database does not answer.
pub async fn fingerprint(connection: &mut PgConnection) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(FINGERPRINT).fetch_all(connection).await
}
