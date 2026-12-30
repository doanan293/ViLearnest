//! Signing up, in and out over HTTP.

use axum::http::{StatusCode, header::SET_COOKIE};
use serde_json::json;
use sqlx::PgPool;

use crate::support::{Api, EMAIL, PASSWORD};

const SESSION: &str = "/api/v1/auth/session";

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_user_signs_up_confirms_and_signs_in(pool: PgPool) {
    let api = Api::new(pool);
    let mut browser = api.browser();
    let body = json!({ "name": "An", "email": "An@Example.com", "password": PASSWORD });
    browser
        .post("/api/v1/auth/sign-up", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    browser
        .sign_in()
        .await
        .expect_problem(403, "EMAIL_NOT_VERIFIED");
    let body = json!({ "email": EMAIL, "purpose": "verify-email" });
    browser
        .post("/api/v1/auth/codes", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    let body = json!({ "email": EMAIL, "code": api.code(), "password": PASSWORD });
    browser
        .post("/api/v1/auth/verify-email", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    browser
        .get(SESSION)
        .await
        .expect_problem(401, "SESSION_REQUIRED");
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    let session = browser.get(SESSION).await.expect(StatusCode::OK).body;
    let user = &session["user"];
    assert_eq!(
        *user,
        json!({ "id": user["id"], "name": "An", "email": EMAIL, "image": null, "role": "user" })
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_cookie_is_locked_down_and_new_at_every_sign_in(pool: PgPool) {
    let api = Api::new(pool);
    api.add_user().await;
    let mut browser = api.browser();
    let answer = browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    let cookie = answer.headers[SET_COOKIE].to_str().unwrap();
    for part in [
        "__Host-session=",
        "HttpOnly",
        "SameSite=Lax",
        "Secure",
        "Path=/",
        "Max-Age=604",
    ] {
        assert!(cookie.contains(part), "{part} is missing in {cookie}");
    }
    let first = browser.cookies.clone();
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    assert_ne!(browser.cookies, first);
    let token = &first["__Host-session"];
    let found: i64 =
        sqlx::query_scalar(r#"SELECT count(*) FROM "UserSession" s WHERE s::text LIKE $1"#)
            .bind(format!("%{token}%"))
            .fetch_one(&api.pool)
            .await
            .unwrap();
    assert_eq!(found, 0, "the token itself is in the database");
}

#[sqlx::test(migrations = "../../migrations")]
async fn signing_out_ends_the_session_in_the_database(pool: PgPool) {
    let api = Api::new(pool);
    api.add_user().await;
    let mut browser = api.browser();
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    let stolen = browser.cookies.clone();
    browser
        .post("/api/v1/auth/sign-out", json!({}))
        .await
        .expect(StatusCode::NO_CONTENT);
    assert!(browser.cookies.is_empty());
    assert_eq!(api.count(r#"SELECT count(*) FROM "UserSession""#).await, 0);
    browser.cookies = stolen;
    browser
        .get(SESSION)
        .await
        .expect_problem(401, "SESSION_REQUIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn codes_sign_in_and_reset_the_password(pool: PgPool) {
    let api = Api::new(pool);
    api.add_user().await;
    let mut browser = api.browser();
    let body = json!({ "email": EMAIL, "purpose": "sign-in" });
    browser
        .post("/api/v1/auth/codes", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    let body = json!({ "email": EMAIL, "code": api.code() });
    browser
        .post("/api/v1/auth/sign-in/code", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    browser.get(SESSION).await.expect(StatusCode::OK);

    let body = json!({ "email": EMAIL, "purpose": "reset-password" });
    browser
        .post("/api/v1/auth/codes", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    let body = json!({ "email": EMAIL, "code": api.code(), "password": "a new password" });
    browser
        .post("/api/v1/auth/reset-password", body)
        .await
        .expect(StatusCode::NO_CONTENT);
    browser
        .get(SESSION)
        .await
        .expect_problem(401, "SESSION_REQUIRED");
    browser
        .sign_in()
        .await
        .expect_problem(401, "INVALID_CREDENTIALS");
    let body = json!({ "email": EMAIL, "password": "a new password" });
    browser
        .post("/api/v1/auth/sign-in/password", body)
        .await
        .expect(StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn bad_requests_are_named(pool: PgPool) {
    let api = Api::new(pool);
    let mut browser = api.browser();
    let body = json!({ "email": EMAIL, "purpose": "become-admin" });
    browser
        .post("/api/v1/auth/codes", body)
        .await
        .expect_problem(400, "VALIDATION_ERROR");
    let body = json!({ "name": "An", "email": EMAIL, "password": PASSWORD, "role": "admin" });
    browser
        .post("/api/v1/auth/sign-up", body)
        .await
        .expect_problem(400, "VALIDATION_ERROR");
    let body = json!({ "email": "an" });
    browser
        .post("/api/v1/auth/email-exists", body)
        .await
        .expect_problem(400, "INVALID_EMAIL");
    let body = json!({ "email": EMAIL });
    let answer = browser
        .post("/api/v1/auth/email-exists", body)
        .await
        .expect(StatusCode::OK);
    assert_eq!(answer.body, json!({ "exists": false }));
}
