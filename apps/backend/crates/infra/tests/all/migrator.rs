//! Migrations against a real database. Every test gets its own.

use backend_infra::postgres::migrator::run;
use sqlx::PgPool;

#[sqlx::test(migrations = false)]
async fn a_new_database_gets_the_schema_once(pool: PgPool) {
    run(&pool).await.unwrap();
    run(&pool).await.unwrap();
    let sessions: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "UserSession""#)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sessions, 0);
}

#[sqlx::test(migrations = false)]
async fn a_database_with_other_tables_is_left_as_it_was(pool: PgPool) {
    sqlx::raw_sql(r#"CREATE TABLE "user" (id text); INSERT INTO "user" VALUES ('an')"#)
        .execute(&pool)
        .await
        .unwrap();
    assert!(run(&pool).await.is_err());
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables WHERE schemaname = 'public' ORDER BY 1",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(tables, ["_sqlx_migrations", "user"]);
}
