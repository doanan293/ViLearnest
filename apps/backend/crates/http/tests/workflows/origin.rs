//! Requests that come from another website.

use axum::{
    body::Body,
    http::{
        Request, StatusCode,
        header::{
            ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_ORIGIN,
            ACCESS_CONTROL_REQUEST_METHOD, ORIGIN,
        },
    },
};
use sqlx::PgPool;

use crate::support::{Answer, Api, Browser, WEB};

async fn sign_out_from(browser: &mut Browser, origin: Option<&str>) -> Answer {
    let mut request = Request::post("/api/v1/auth/sign-out");
    if let Some(origin) = origin {
        request = request.header(ORIGIN, origin);
    }
    browser.send(request.body(Body::empty()).unwrap()).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_change_with_a_cookie_needs_our_origin(pool: PgPool) {
    let api = Api::new(pool);
    api.add_user().await;
    let mut browser = api.browser();
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    for origin in [
        None,
        Some("https://evil.example"),
        Some("null"),
        Some("https://web.example.evil"),
    ] {
        let answer = sign_out_from(&mut browser, origin).await;
        answer.expect_problem(403, "ORIGIN_NOT_ALLOWED");
    }
    browser
        .get("/api/v1/auth/session")
        .await
        .expect(StatusCode::OK);
    sign_out_from(&mut browser, Some(WEB))
        .await
        .expect(StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_program_without_cookies_needs_no_origin(pool: PgPool) {
    let api = Api::new(pool);
    sign_out_from(&mut api.browser(), None)
        .await
        .expect(StatusCode::NO_CONTENT);
    let answer = sign_out_from(&mut api.browser(), Some("https://evil.example")).await;
    answer.expect_problem(403, "ORIGIN_NOT_ALLOWED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn browsers_may_read_answers_only_from_our_web_app(pool: PgPool) {
    let api = Api::new(pool);
    for (origin, is_allowed) in [(WEB, true), ("https://evil.example", false)] {
        let request = Request::options("/api/v1/auth/session")
            .header(ORIGIN, origin)
            .header(ACCESS_CONTROL_REQUEST_METHOD, "GET");
        let answer = api
            .browser()
            .send(request.body(Body::empty()).unwrap())
            .await;
        assert_eq!(
            answer.headers.contains_key(ACCESS_CONTROL_ALLOW_ORIGIN),
            is_allowed
        );
        assert_eq!(answer.headers[ACCESS_CONTROL_ALLOW_CREDENTIALS], "true");
    }
}
