//! Signing in with Google and GitHub, played by a small local server.

use std::{collections::HashMap, sync::Arc};

use axum::{
    Form, Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header::LOCATION},
    routing::{get, post},
};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::{net::TcpListener, sync::Mutex};
use url::Url;

use crate::support::{Answer, Api, Browser, EMAIL, WEB};

const START: &str = "/api/v1/auth/sign-in/social";

/// What the provider will say, and the PKCE challenge it was shown.
#[derive(Default)]
struct Provider {
    person: Mutex<Value>,
    challenge: Mutex<String>,
}

async fn token(
    State(provider): State<Arc<Provider>>,
    Form(form): Form<HashMap<String, String>>,
) -> (StatusCode, Json<Value>) {
    let proof = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(&form["code_verifier"]));
    let is_valid = form["code"] == "good"
        && form["client_secret"] == "client-secret"
        && proof == *provider.challenge.lock().await;
    if is_valid {
        (
            StatusCode::OK,
            Json(json!({ "access_token": "t", "token_type": "bearer" })),
        )
    } else {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_grant" })),
        )
    }
}

async fn person(State(provider): State<Arc<Provider>>, headers: HeaderMap) -> Json<Value> {
    assert_eq!(headers["authorization"], "Bearer t");
    Json(provider.person.lock().await.clone())
}

async fn emails(State(provider): State<Arc<Provider>>) -> Json<Value> {
    Json(provider.person.lock().await["emails"].clone())
}

struct World {
    api: Api,
    provider: Arc<Provider>,
}

impl World {
    async fn new(pool: PgPool) -> Self {
        let provider = Arc::new(Provider::default());
        let server = Router::new()
            .route("/{name}/token", post(token))
            .route("/{name}/user", get(person))
            .route("/{name}/user/emails", get(emails))
            .with_state(provider.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
        let world = Self {
            api: Api::with_provider(pool, &address),
            provider,
        };
        world.google_says(EMAIL, true).await;
        world
    }

    async fn google_says(&self, email: &str, is_verified: bool) {
        *self.provider.person.lock().await = json!({
            "sub": "42", "email": email, "email_verified": is_verified,
            "name": "An", "picture": "https://img.example/an.png",
        });
    }

    /// Starts in the browser and returns the state that the provider sends back.
    async fn start(&self, browser: &mut Browser, name: &str) -> String {
        let answer = browser
            .post(START, start_body(name))
            .await
            .expect(StatusCode::OK);
        let url = Url::parse(answer.body["url"].as_str().unwrap()).unwrap();
        let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(query["code_challenge_method"], "S256");
        assert_eq!(
            query["redirect_uri"],
            format!("{WEB}/api/auth/callback/{name}")
        );
        query["code_challenge"].clone_into(&mut *self.provider.challenge.lock().await);
        query["state"].clone()
    }

    async fn sign_in(&self, browser: &mut Browser, name: &str) -> String {
        let state = self.start(browser, name).await;
        come_back(browser, name, &format!("code=good&state={state}")).await
    }
}

fn start_body(provider: &str) -> Value {
    json!({
        "provider": provider,
        "returnTo": format!("{WEB}/vi/dashboard"),
        "errorReturnTo": format!("{WEB}/vi/login"),
    })
}

/// Where the browser lands.
async fn come_back(browser: &mut Browser, name: &str, query: &str) -> String {
    let answer = browser
        .get(&format!("/api/auth/callback/{name}?{query}"))
        .await;
    location(&answer.expect(StatusCode::SEE_OTHER))
}

fn location(answer: &Answer) -> String {
    answer.headers[LOCATION].to_str().unwrap().replace(WEB, "")
}

async fn is_signed_in(browser: &mut Browser) -> bool {
    browser.get("/api/v1/auth/session").await.status == StatusCode::OK
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_new_person_gets_an_account_and_keeps_it(pool: PgPool) {
    let world = World::new(pool).await;
    for _ in 0..2 {
        let mut browser = world.api.browser();
        assert_eq!(world.sign_in(&mut browser, "google").await, "/vi/dashboard");
        assert!(is_signed_in(&mut browser).await);
        assert_eq!(browser.cookies.len(), 1, "the cookie of the start is gone");
    }
    let sql = r#"SELECT count(*) FROM "user" WHERE "emailVerified" AND image IS NOT NULL"#;
    assert_eq!(world.api.count(sql).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn github_vouches_only_for_the_primary_checked_address(pool: PgPool) {
    let world = World::new(pool).await;
    let person = |is_verified: bool| {
        json!({
            "id": 7, "login": "an", "name": null, "avatar_url": null, "email": "shown@example.com",
            "emails": [
                { "email": "other@example.com", "primary": false, "verified": true },
                { "email": EMAIL, "primary": true, "verified": is_verified },
            ],
        })
    };
    *world.provider.person.lock().await = person(false);
    let landing = world.sign_in(&mut world.api.browser(), "github").await;
    assert_eq!(landing, "/vi/login?error=SOCIAL_EMAIL_NOT_VERIFIED");
    *world.provider.person.lock().await = person(true);
    assert_eq!(
        world.sign_in(&mut world.api.browser(), "github").await,
        "/vi/dashboard"
    );
    let sql = r#"SELECT count(*) FROM "user" WHERE email = 'an@example.com' AND name = 'an'"#;
    assert_eq!(world.api.count(sql).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_answer_must_belong_to_this_browser_and_works_once(pool: PgPool) {
    let world = World::new(pool).await;
    let expired = "/login?error=SOCIAL_SIGN_IN_EXPIRED";
    let mut victim = world.api.browser();
    let mut attacker = world.api.browser();
    let state = world.start(&mut attacker, "google").await;
    let query = format!("code=good&state={state}");
    assert_eq!(come_back(&mut victim, "google", &query).await, expired);
    world.start(&mut victim, "google").await;
    assert_eq!(come_back(&mut victim, "google", &query).await, expired);
    assert!(!is_signed_in(&mut victim).await);

    let mut browser = world.api.browser();
    let state = world.start(&mut browser, "google").await;
    let query = format!("code=good&state={state}");
    assert_eq!(
        come_back(&mut browser, "google", &query).await,
        "/vi/dashboard"
    );
    assert_eq!(come_back(&mut browser, "google", &query).await, expired);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_state_for_google_does_not_work_at_github(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.api.browser();
    let state = world.start(&mut browser, "google").await;
    let landing = come_back(&mut browser, "github", &format!("code=good&state={state}")).await;
    assert_eq!(landing, "/login?error=SOCIAL_SIGN_IN_EXPIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_return_address_must_be_ours(pool: PgPool) {
    let world = World::new(pool).await;
    for field in ["returnTo", "errorReturnTo"] {
        let mut body = start_body("google");
        body[field] = json!("https://evil.example/");
        let answer = world.api.browser().post(START, body).await;
        answer.expect_problem(400, "INVALID_RETURN_ADDRESS");
    }
    let mut browser = world.api.browser();
    let state = world.start(&mut browser, "google").await;
    for value in browser.cookies.values_mut() {
        *value = value.replace("web.example", "evil.example");
    }
    let landing = come_back(&mut browser, "google", &format!("code=good&state={state}")).await;
    assert_eq!(landing, "/login?error=SOCIAL_SIGN_IN_EXPIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_refusal_or_a_bad_code_leads_back_to_the_login_page(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.api.browser();
    let state = world.start(&mut browser, "google").await;
    let query = format!("error=access_denied&state={state}");
    let landing = come_back(&mut browser, "google", &query).await;
    assert_eq!(landing, "/vi/login?error=SOCIAL_SIGN_IN_DENIED");
    let state = world.start(&mut browser, "google").await;
    let landing = come_back(&mut browser, "google", &format!("code=bad&state={state}")).await;
    assert_eq!(landing, "/vi/login?error=SOCIAL_SIGN_IN_FAILED");
    browser
        .get("/api/auth/callback/evil")
        .await
        .expect_problem(404, "ROUTE_NOT_FOUND");
}

#[sqlx::test(migrations = "../../migrations")]
async fn linking_needs_a_checked_address_and_removes_an_unproven_password(pool: PgPool) {
    let world = World::new(pool).await;
    world.api.add_user().await;
    world
        .api
        .execute(r#"UPDATE "user" SET "emailVerified" = false"#)
        .await;
    world.google_says(EMAIL, false).await;
    let landing = world.sign_in(&mut world.api.browser(), "google").await;
    assert_eq!(landing, "/vi/login?error=SOCIAL_EMAIL_NOT_VERIFIED");
    world.google_says("AN@example.com", true).await;
    assert_eq!(
        world.sign_in(&mut world.api.browser(), "google").await,
        "/vi/dashboard"
    );
    world
        .api
        .browser()
        .sign_in()
        .await
        .expect_problem(401, "INVALID_CREDENTIALS");
    assert_eq!(world.api.count("SELECT count(*) FROM account").await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_account_that_better_auth_linked_still_works(pool: PgPool) {
    let world = World::new(pool).await;
    world.api.add_user().await;
    world
        .api
        .execute(
            r#"INSERT INTO account (id, "accountId", "providerId", "userId")
               SELECT 'old', '42', 'google', id FROM "user""#,
        )
        .await;
    world.google_says("moved@example.com", true).await;
    let mut browser = world.api.browser();
    assert_eq!(world.sign_in(&mut browser, "google").await, "/vi/dashboard");
    let session = browser.get("/api/v1/auth/session").await;
    assert_eq!(session.body["user"]["email"], EMAIL);
    browser = world.api.browser();
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
}
