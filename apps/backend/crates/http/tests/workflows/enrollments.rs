//! Getting courses over HTTP, with a small server that plays Stripe.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    body::Body,
    extract::{Form, State},
    http::{Method, Request, StatusCode},
    routing::{get, post},
};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::PgPool;
use time::OffsetDateTime;
use tokio::net::TcpListener;

use crate::support::{Answer, Api, Browser, WEBHOOK_SECRET};

const COURSES: &str = r#"
    INSERT INTO "Course" (id, "titleEn", "titleVi", "fileKey", price, duration, level, category,
                          slug, status, "stripePriceId", "userId")
    SELECT c.id, 'Title', 'Tiêu đề', 'a.png', price, 1, 'Beginner', 'Dev', c.id, 'Published',
           'mock-' || c.id, u.id
    FROM (VALUES ('rust', 49), ('free', 0)) AS c (id, price), "user" u;
"#;

/// The one checkout that Stripe knows.
type Session = Arc<Mutex<Value>>;

async fn create(
    State(session): State<Session>,
    Form(fields): Form<BTreeMap<String, String>>,
) -> Json<Value> {
    let field = |name: &str| fields[name].clone();
    let amount: i64 = field("line_items[0][price_data][unit_amount]")
        .parse()
        .unwrap();
    let new = json!({
        "id": "cs_1", "url": "https://pay.example/cs_1", "payment_status": "unpaid",
        "amount_total": amount, "customer": field("customer"),
        "name": field("line_items[0][price_data][product_data][name]"),
        "metadata": {
            "userId": field("metadata[userId]"), "courseId": field("metadata[courseId]"),
            "enrollmentId": field("metadata[enrollmentId]"),
        },
    });
    session.lock().unwrap().clone_from(&new);
    Json(new)
}

async fn stripe() -> (String, Session) {
    let session = Session::default();
    let router = Router::new()
        .route(
            "/v1/customers",
            post(async || Json(json!({ "id": "cus_1" }))),
        )
        .route("/v1/checkout/sessions", post(create))
        .route(
            "/v1/checkout/sessions/{id}",
            get(async |State(session): State<Session>| Json(session.lock().unwrap().clone())),
        )
        .with_state(session.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await });
    (address, session)
}

/// An API with two courses, a learner who is signed in, and Stripe.
async fn shop(pool: PgPool) -> (Api, Browser, Session) {
    let (address, session) = stripe().await;
    let api = Api::with_provider(pool, &address);
    api.add_user().await;
    api.execute(COURSES).await;
    let mut browser = api.browser();
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    (api, browser, session)
}

async fn enroll(browser: &mut Browser, course: &str) -> Value {
    let body = json!({ "courseId": course, "locale": "vi" });
    let answer = browser.post("/api/v1/enrollments", body).await;
    answer.expect(StatusCode::OK).body
}

async fn confirm(browser: &mut Browser) -> Answer {
    let body = json!({ "sessionId": "cs_1" });
    browser.post("/api/v1/enrollments/confirm", body).await
}

/// Sends a message as Stripe does: signed, and without a cookie or an `Origin`.
async fn webhook(api: &Api, session: &Value, secret: &str) -> Answer {
    // The spaces show that the bytes are checked as they came.
    let event = json!({ "type": "checkout.session.completed", "data": { "object": session } });
    let body = format!("  {event}\n");
    let seconds = OffsetDateTime::now_utc().unix_timestamp();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{seconds}.{body}").as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/webhooks/stripe")
        .header("stripe-signature", format!("t={seconds},v1={signature}"))
        .body(Body::from(body))
        .unwrap();
    api.browser().send(request).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_learner_buys_a_course(pool: PgPool) {
    let (api, mut browser, session) = shop(pool).await;
    let expected = json!({ "status": "pending", "checkoutUrl": "https://pay.example/cs_1" });
    assert_eq!(enroll(&mut browser, "rust").await, expected);
    assert_eq!(session.lock().unwrap()["name"], "Tiêu đề");
    assert_eq!(session.lock().unwrap()["amount_total"], 4900);
    confirm(&mut browser)
        .await
        .expect_problem(400, "CHECKOUT_NOT_PAID");
    let mine = browser
        .get("/api/v1/enrollments")
        .await
        .expect(StatusCode::OK)
        .body;
    assert_eq!(mine, json!([]));

    session.lock().unwrap()["payment_status"] = json!("paid");
    for _ in 0..2 {
        confirm(&mut browser).await.expect(StatusCode::NO_CONTENT);
    }
    let path = "/api/v1/enrollments/courses/rust";
    let answer = browser.get(path).await.expect(StatusCode::OK).body;
    assert_eq!(answer, json!({ "enrolled": true }));
    let mine = browser.get("/api/v1/enrollments?locale=vi").await;
    let mine = mine.expect(StatusCode::OK).body;
    assert_eq!(
        (&mine[0]["slug"], &mine[0]["title"]),
        (&json!("rust"), &json!("Tiêu đề"))
    );
    assert_eq!(
        (&mine[0]["totalLessons"], &mine[0]["completedLessons"]),
        (&json!(0), &json!(0))
    );
    assert_eq!(
        enroll(&mut browser, "rust").await,
        json!({ "status": "active" })
    );
    let paid =
        r#"SELECT count(*) FROM "Enrollment" WHERE "amountMinor" = 4900 AND "checkoutId" = 'cs_1'"#;
    assert_eq!(api.count(paid).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_free_course_and_a_missing_one(pool: PgPool) {
    let (api, mut browser, _) = shop(pool).await;
    assert_eq!(
        enroll(&mut browser, "free").await,
        json!({ "status": "active" })
    );
    let missing = json!({ "courseId": "x" });
    let answer = browser.post("/api/v1/enrollments", missing.clone()).await;
    answer.expect_problem(404, "COURSE_NOT_FOUND");
    let mut stranger = api.browser();
    let answer = stranger.post("/api/v1/enrollments", missing).await;
    answer.expect_problem(401, "SESSION_REQUIRED");
    confirm(&mut stranger)
        .await
        .expect_problem(401, "SESSION_REQUIRED");
}

#[sqlx::test(migrations = "../../migrations")]
async fn stripe_reports_payments(pool: PgPool) {
    let (api, mut browser, session) = shop(pool).await;
    enroll(&mut browser, "rust").await;
    let active = r#"SELECT count(*) FROM "Enrollment" WHERE status = 'Active'"#;
    let mut paid = session.lock().unwrap().clone();
    webhook(&api, &paid, WEBHOOK_SECRET)
        .await
        .expect(StatusCode::OK);
    paid["payment_status"] = json!("paid");
    let forged = webhook(&api, &paid, "whsec_other").await;
    forged.expect_problem(400, "INVALID_SIGNATURE");
    assert_eq!(api.count(active).await, 0);
    // Once, again, from a second tab, and for an enrollment that is gone.
    for (id, enrollment) in [
        ("cs_1", None),
        ("cs_1", None),
        ("cs_2", None),
        ("cs_3", Some("x")),
    ] {
        paid["id"] = json!(id);
        if let Some(enrollment) = enrollment {
            paid["metadata"]["enrollmentId"] = json!(enrollment);
        }
        let answer = webhook(&api, &paid, WEBHOOK_SECRET).await;
        assert_eq!(
            answer.expect(StatusCode::OK).body,
            json!({ "received": true })
        );
        assert_eq!(api.count(active).await, 1);
    }
    api.execute(r#"ALTER TABLE "Enrollment" RENAME TO "Away""#)
        .await;
    webhook(&api, &paid, WEBHOOK_SECRET)
        .await
        .expect_problem(500, "INTERNAL_ERROR");
}
