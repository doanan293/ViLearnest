//! Accounts in a real database. Every test gets its own.

use backend_domain::{
    accounts::{
        code::{COUNTED_FOR, CodePurpose, MAX_CODES, RESEND_WAIT, StoredCode},
        email::Email,
        ports::{CodeRepository, NewUser, SecretGenerator, SessionRepository, UserRepository},
        session::Session,
        user::Ban,
    },
    actor::Role,
    ids::UserId,
};
use backend_infra::{
    postgres::{
        code_repository::PgCodeRepository, session_repository::PgSessionRepository,
        user_repository::PgUserRepository,
    },
    security::random::RandomSecrets,
};
use secrecy::ExposeSecret;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use tokio::task::JoinSet;

const PURPOSE: CodePurpose = CodePurpose::SignIn;

fn email() -> Email {
    Email::parse("an@example.com").unwrap()
}

fn soon() -> OffsetDateTime {
    let soon = OffsetDateTime::now_utc() + Duration::minutes(5);
    soon.replace_nanosecond(0).unwrap()
}

async fn add_user(pool: &PgPool) -> UserId {
    let id = UserId::new("u1");
    let new = NewUser {
        id: id.clone(),
        name: "An".to_owned(),
        email: email(),
        password_hash: "first".to_owned(),
    };
    assert!(
        PgUserRepository::new(pool.clone())
            .create_with_password(&new)
            .await
            .unwrap()
    );
    id
}

async fn add_social_link(pool: &PgPool) {
    execute(
        pool,
        r#"INSERT INTO account (id, "accountId", "providerId", "userId") VALUES ('g', '42', 'google', 'u1')"#,
    )
    .await;
}

async fn add_session(pool: &PgPool, id_hash: &str, expires_at: OffsetDateTime) {
    let session = Session {
        id_hash: id_hash.to_owned(),
        user_id: UserId::new("u1"),
        expires_at,
    };
    PgSessionRepository::new(pool.clone())
        .create(&session)
        .await
        .unwrap();
}

async fn execute(pool: &PgPool, sql: &'static str) {
    sqlx::raw_sql(sql).execute(pool).await.unwrap();
}

async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_user_is_stored_like_better_auth_did(pool: PgPool) {
    let id = add_user(&pool).await;
    let users = PgUserRepository::new(pool.clone());
    let found = users.find_credentials(&email()).await.unwrap().unwrap();
    assert_eq!((found.user.id, found.user.role), (id, Role::User));
    assert!(!found.user.is_email_verified && found.user.ban.is_none());
    assert_eq!(found.password_hash.as_deref(), Some("first"));
    let sql =
        r#"SELECT count(*) FROM account WHERE "accountId" = 'u1' AND "providerId" = 'credential'"#;
    assert_eq!(count(&pool, sql).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_taken_address_changes_nothing(pool: PgPool) {
    add_user(&pool).await;
    let users = PgUserRepository::new(pool.clone());
    let second = NewUser {
        id: UserId::new("u2"),
        name: "B".to_owned(),
        email: email(),
        password_hash: "second".to_owned(),
    };
    assert!(!users.create_with_password(&second).await.unwrap());
    let found = users.find_credentials(&email()).await.unwrap().unwrap();
    assert_eq!(found.password_hash.as_deref(), Some("first"));
    assert_eq!(count(&pool, "SELECT count(*) FROM account").await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn role_and_ban_are_read(pool: PgPool) {
    add_user(&pool).await;
    execute(
        &pool,
        r#"UPDATE "user" SET role = 'admin', banned = true, "banExpires" = '2030-01-02 03:04:05'"#,
    )
    .await;
    let user = PgUserRepository::new(pool)
        .find_by_email(&email())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(user.role, Role::Admin);
    let until = OffsetDateTime::from_unix_timestamp(1_893_553_445).unwrap();
    assert_eq!(user.ban, Some(Ban { until: Some(until) }));
}

#[sqlx::test(migrations = "../../migrations")]
async fn claiming_an_unproven_account_removes_what_others_prepared(pool: PgPool) {
    let id = add_user(&pool).await;
    add_social_link(&pool).await;
    add_session(&pool, "s", soon()).await;
    let users = PgUserRepository::new(pool.clone());
    users.claim(&id).await.unwrap();
    assert!(
        users
            .find_by_email(&email())
            .await
            .unwrap()
            .unwrap()
            .is_email_verified
    );
    assert_eq!(count(&pool, "SELECT count(*) FROM account").await, 0);
    assert_eq!(
        count(&pool, r#"SELECT count(*) FROM "UserSession""#).await,
        0
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn claiming_a_proven_account_changes_nothing(pool: PgPool) {
    let id = add_user(&pool).await;
    add_social_link(&pool).await;
    add_session(&pool, "s", soon()).await;
    let users = PgUserRepository::new(pool.clone());
    users.mark_email_verified(&id).await.unwrap();
    users.claim(&id).await.unwrap();
    assert_eq!(count(&pool, "SELECT count(*) FROM account").await, 2);
    assert_eq!(
        count(&pool, r#"SELECT count(*) FROM "UserSession""#).await,
        1
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_password_ends_sessions_and_keeps_proven_links(pool: PgPool) {
    let id = add_user(&pool).await;
    add_social_link(&pool).await;
    add_session(&pool, "s", soon()).await;
    let users = PgUserRepository::new(pool.clone());
    users.mark_email_verified(&id).await.unwrap();
    users.reset_password(&id, "second").await.unwrap();
    let found = users.find_credentials(&email()).await.unwrap().unwrap();
    assert_eq!(found.password_hash.as_deref(), Some("second"));
    assert_eq!(count(&pool, "SELECT count(*) FROM account").await, 2);
    assert_eq!(
        count(&pool, r#"SELECT count(*) FROM "UserSession""#).await,
        0
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_password_on_an_unproven_account_removes_links(pool: PgPool) {
    let id = add_user(&pool).await;
    add_social_link(&pool).await;
    let users = PgUserRepository::new(pool.clone());
    users.reset_password(&id, "second").await.unwrap();
    assert!(
        users
            .find_by_email(&email())
            .await
            .unwrap()
            .unwrap()
            .is_email_verified
    );
    assert_eq!(count(&pool, "SELECT count(*) FROM account").await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ten_guesses_at_once_use_exactly_three_attempts(pool: PgPool) {
    let codes = PgCodeRepository::new(pool.clone());
    let code = StoredCode {
        code_hash: "h".to_owned(),
        expires_at: soon(),
    };
    codes.save(&email(), PURPOSE, &code).await.unwrap();
    let mut guesses = JoinSet::new();
    for _ in 0..10 {
        let codes = codes.clone();
        guesses.spawn(async move { codes.take_attempt(&email(), PURPOSE).await.unwrap() });
    }
    let allowed: Vec<_> = guesses.join_all().await.into_iter().flatten().collect();
    assert_eq!(allowed, vec![code.clone(); 3]);
    for (wait, is_saved) in [(RESEND_WAIT - Duration::SECOND, false), (RESEND_WAIT, true)] {
        let next = StoredCode {
            code_hash: "next".to_owned(),
            expires_at: code.expires_at + wait,
        };
        let saved = codes.save(&email(), PURPOSE, &next).await.unwrap();
        assert_eq!(saved, is_saved);
    }
    assert!(
        codes
            .take_attempt(&email(), PURPOSE)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        codes
            .take_attempt(&email(), CodePurpose::ResetPassword)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_address_gets_ten_codes_a_day(pool: PgPool) {
    let codes = PgCodeRepository::new(pool);
    let first = soon();
    let ask = async |later: Duration| {
        let code = StoredCode {
            code_hash: "h".to_owned(),
            expires_at: first + later,
        };
        codes.save(&email(), PURPOSE, &code).await.unwrap()
    };
    for number in 0..MAX_CODES {
        assert!(ask(RESEND_WAIT * number).await, "code {number}");
    }
    assert!(!ask(COUNTED_FOR - Duration::SECOND).await);
    assert!(ask(COUNTED_FOR).await);
    assert!(ask(COUNTED_FOR + RESEND_WAIT).await);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_code_used_twice_at_once_works_once(pool: PgPool) {
    let codes = PgCodeRepository::new(pool);
    let code = StoredCode {
        code_hash: "h".to_owned(),
        expires_at: soon(),
    };
    codes.save(&email(), PURPOSE, &code).await.unwrap();
    assert!(!codes.consume(&email(), PURPOSE, "replaced").await.unwrap());
    let mut uses = JoinSet::new();
    for _ in 0..5 {
        let codes = codes.clone();
        uses.spawn(async move { codes.consume(&email(), PURPOSE, "h").await.unwrap() });
    }
    let successes = uses
        .join_all()
        .await
        .into_iter()
        .filter(|success| *success)
        .count();
    assert_eq!(successes, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_session_is_found_extended_and_deleted(pool: PgPool) {
    let id = add_user(&pool).await;
    let sessions = PgSessionRepository::new(pool.clone());
    let token = RandomSecrets.new_token();
    let id_hash = RandomSecrets.digest(&token);
    let end = soon();
    add_session(&pool, &id_hash, end).await;
    let (session, user) = sessions.find(&id_hash).await.unwrap().unwrap();
    assert_eq!((session.expires_at, user.id), (end, id));
    assert!(
        sessions
            .find(token.expose_secret())
            .await
            .unwrap()
            .is_none()
    );
    let later = end + Duration::DAY;
    sessions.extend(&id_hash, later).await.unwrap();
    assert_eq!(
        sessions.find(&id_hash).await.unwrap().unwrap().0.expires_at,
        later
    );
    sessions.delete(&id_hash).await.unwrap();
    assert!(sessions.find(&id_hash).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_session_clears_away_ended_ones(pool: PgPool) {
    add_user(&pool).await;
    add_session(&pool, "ended", OffsetDateTime::now_utc() - Duration::DAY).await;
    add_session(&pool, "current", soon()).await;
    add_session(&pool, "newest", soon()).await;
    assert_eq!(
        count(&pool, r#"SELECT count(*) FROM "UserSession""#).await,
        2
    );
}
