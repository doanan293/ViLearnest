//! Migrations against a real database. Every test gets its own.

#![cfg(test)]

use api_infra::postgres::migrator::{MigrationError, adopt, check, fingerprint, run};
use sqlx::PgPool;

const DRIZZLE: [(i64, &str); 8] = [
    (
        1_780_139_861_283,
        include_str!("fixtures/drizzle/0000_shocking_micromax.sql"),
    ),
    (
        1_781_432_393_843,
        include_str!("fixtures/drizzle/0001_cloudy_toro.sql"),
    ),
    (
        1_781_443_561_538,
        include_str!("fixtures/drizzle/0002_silky_squirrel_girl.sql"),
    ),
    (
        1_781_492_353_804,
        include_str!("fixtures/drizzle/0003_flimsy_black_bolt.sql"),
    ),
    (
        1_782_734_312_490,
        include_str!("fixtures/drizzle/0004_repair_enrollment_updated_at_default.sql"),
    ),
    (
        1_782_734_564_036,
        include_str!("fixtures/drizzle/0005_db_owned_updated_at.sql"),
    ),
    (
        1_792_220_000_000,
        include_str!("fixtures/drizzle/0006_bilingual_content.sql"),
    ),
    (
        1_792_240_000_000,
        include_str!("fixtures/drizzle/0007_drop_legacy_course_text.sql"),
    ),
];

/// Builds the database the way the old API did.
async fn build_with_drizzle(pool: &PgPool) {
    execute(pool, "CREATE SCHEMA drizzle").await;
    execute(
        pool,
        "CREATE TABLE drizzle.__drizzle_migrations (hash text, created_at bigint)",
    )
    .await;
    for (created_at, sql) in DRIZZLE {
        execute(pool, sql).await;
        sqlx::query("INSERT INTO drizzle.__drizzle_migrations VALUES ('hash', $1)")
            .bind(created_at)
            .execute(pool)
            .await
            .unwrap();
    }
}

async fn execute(pool: &PgPool, sql: &'static str) {
    sqlx::raw_sql(sql).execute(pool).await.unwrap();
}

async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn schema(pool: &PgPool) -> Vec<String> {
    fingerprint(&mut pool.acquire().await.unwrap())
        .await
        .unwrap()
}

#[sqlx::test(migrations = false)]
async fn a_new_database_gets_every_migration(pool: PgPool) {
    run(&pool).await.unwrap();
    run(&pool).await.unwrap();
    assert_eq!(
        count(&pool, r#"SELECT count(*) FROM "UserSession""#).await,
        0
    );
    assert!(check(&pool).await.is_ok());
}

#[sqlx::test(migrations = false)]
async fn a_drizzle_database_is_refused_until_it_is_adopted(pool: PgPool) {
    build_with_drizzle(&pool).await;
    assert!(matches!(run(&pool).await, Err(MigrationError::NotAdopted)));
    check(&pool).await.unwrap();
    assert!(
        matches!(run(&pool).await, Err(MigrationError::NotAdopted)),
        "check changes nothing"
    );
    adopt(&pool).await.unwrap();
    adopt(&pool).await.unwrap();
    run(&pool).await.unwrap();
    assert_eq!(
        count(&pool, "SELECT count(*) FROM _sqlx_migrations").await,
        2
    );
}

#[sqlx::test(migrations = false)]
async fn both_ways_lead_to_the_same_schema(pool: PgPool) {
    build_with_drizzle(&pool).await;
    adopt(&pool).await.unwrap();
    run(&pool).await.unwrap();
    let from_drizzle = schema(&pool).await;
    execute(&pool, "DROP SCHEMA public CASCADE; CREATE SCHEMA public").await;
    run(&pool).await.unwrap();
    assert_eq!(schema(&pool).await, from_drizzle);
}

#[sqlx::test(migrations = false)]
async fn a_missing_drizzle_migration_stops_adoption(pool: PgPool) {
    build_with_drizzle(&pool).await;
    execute(
        &pool,
        "DELETE FROM drizzle.__drizzle_migrations WHERE created_at = 1792240000000",
    )
    .await;
    let Err(MigrationError::DrizzleIncomplete(missing)) = adopt(&pool).await else {
        panic!("adoption must be refused")
    };
    assert_eq!(missing, [1_792_240_000_000]);
    assert!(matches!(run(&pool).await, Err(MigrationError::NotAdopted)));
}

#[sqlx::test(migrations = false)]
async fn a_different_column_stops_adoption_and_is_named(pool: PgPool) {
    build_with_drizzle(&pool).await;
    execute(
        &pool,
        r#"ALTER TABLE "Course" ALTER COLUMN price DROP NOT NULL"#,
    )
    .await;
    let Err(MigrationError::SchemaDiffers(lines)) = adopt(&pool).await else {
        panic!("adoption must be refused")
    };
    assert_eq!(
        lines,
        [
            "- column Course.price integer not null default none",
            "+ column Course.price integer default none",
        ]
    );
    assert!(matches!(run(&pool).await, Err(MigrationError::NotAdopted)));
}

#[sqlx::test(migrations = false)]
async fn existing_rows_survive(pool: PgPool) {
    build_with_drizzle(&pool).await;
    execute(
        &pool,
        r#"
        INSERT INTO "user" (id, name, email) VALUES ('u1', 'An', 'an@example.com');
        INSERT INTO "Course" (id, "titleEn", "fileKey", price, duration, "stripePriceId", category, slug, "userId")
            VALUES ('c1', 'Rust', 'k', 99, 1, 'p', 'x', 'rust', 'u1');
        INSERT INTO "Enrollment" (id, amount, status, "courseId", "userId")
            VALUES ('e1', 9900, 'Active', 'c1', 'u1');
        "#,
    )
    .await;
    adopt(&pool).await.unwrap();
    run(&pool).await.unwrap();
    let row: (i32, Option<i32>, Option<String>) =
        sqlx::query_as(r#"SELECT amount, "amountMinor", "checkoutId" FROM "Enrollment""#)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row, (9900, None, None));
}
