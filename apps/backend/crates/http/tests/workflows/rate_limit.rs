//! Too many requests from one address.

use axum::{
    body::Body,
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use backend_http::client_address::HEADER;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::support::{Answer, Api, SECRET};

async fn ask_from(api: &Api, address: &str, secret: &str) -> Answer {
    let signed = format!("{address} {}", OffsetDateTime::now_utc().unix_timestamp());
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(signed.as_bytes());
    let request = Request::post("/api/v1/auth/email-exists")
        .header(CONTENT_TYPE, "application/json")
        .header(
            HEADER,
            format!("{signed} {}", hex::encode(mac.finalize().into_bytes())),
        );
    api.browser()
        .send(request.body(Body::from(r#"{"email":"a@b.co"}"#)).unwrap())
        .await
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_eleventh_request_from_one_address_is_refused(pool: PgPool) {
    let api = Api::new(pool);
    for _ in 0..10 {
        ask_from(&api, "203.0.113.1", SECRET)
            .await
            .expect(StatusCode::OK);
    }
    ask_from(&api, "203.0.113.1", SECRET)
        .await
        .expect_problem(429, "TOO_MANY_REQUESTS");
    ask_from(&api, "203.0.113.2", SECRET)
        .await
        .expect(StatusCode::OK);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_made_up_address_does_not_help(pool: PgPool) {
    let api = Api::new(pool);
    for last in 0..10 {
        ask_from(&api, &format!("203.0.113.{last}"), "guessed")
            .await
            .expect(StatusCode::OK);
    }
    ask_from(&api, "203.0.113.99", "guessed")
        .await
        .expect_problem(429, "TOO_MANY_REQUESTS");
}

#[sqlx::test(migrations = "../../migrations")]
async fn asking_for_the_session_is_never_limited(pool: PgPool) {
    let api = Api::new(pool);
    let mut browser = api.browser();
    for _ in 0..30 {
        browser
            .get("/api/v1/auth/session")
            .await
            .expect_problem(401, "SESSION_REQUIRED");
    }
}
