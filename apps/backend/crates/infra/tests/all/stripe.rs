//! Stripe, against a small local server. The expected requests are those that Stripe's own library
//! for Node sends.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri},
};
use backend_domain::{
    enrollments::{
        checkout::{CheckoutRequest, PaymentEvent},
        ports::PaymentGateway,
    },
    ids::{CourseId, EnrollmentId, UserId},
    ports::Clock,
};
use backend_infra::{
    http_client,
    stripe::client::{Stripe, StripeAccount},
};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use time::OffsetDateTime;
use tokio::net::TcpListener;
use url::form_urlencoded;

const NOW: i64 = 1_700_000_000;
const SECRET: &str = "whsec_test";
const SESSION: &str = r#"{"id":"cs_1","url":"https://pay.example/cs_1","payment_status":"paid",
    "amount_total":4900,"customer":"cus_1",
    "metadata":{"userId":"u","courseId":"c","enrollmentId":"e"}}"#;

struct Fixed;

impl Clock for Fixed {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(NOW).unwrap()
    }
}

struct Seen {
    line: String,
    headers: HeaderMap,
    fields: BTreeMap<String, String>,
}

/// Gives the prepared answers, the last one first, and keeps the requests.
#[derive(Clone, Default)]
struct Server {
    answers: Arc<Mutex<Vec<(u16, &'static str)>>>,
    seen: Arc<Mutex<Vec<Seen>>>,
}

async fn answer(
    State(server): State<Server>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, &'static str) {
    let fields = form_urlencoded::parse(&body).into_owned().collect();
    let line = format!("{method} {uri}");
    server.seen.lock().unwrap().push(Seen {
        line,
        headers,
        fields,
    });
    let (status, body) = server.answers.lock().unwrap().pop().unwrap();
    (StatusCode::from_u16(status).unwrap(), body)
}

fn stripe(api: &str) -> Stripe {
    let account = StripeAccount {
        secret_key: "sk_test_fake".into(),
        webhook_secret: SECRET.into(),
        api: api.parse().unwrap(),
        web: "https://web.example".parse().unwrap(),
    };
    Stripe::new(account, http_client::build().unwrap(), Arc::new(Fixed))
}

async fn start(answers: &[(u16, &'static str)]) -> (Stripe, Server) {
    let server = Server::default();
    server.answers.lock().unwrap().extend(answers.iter().rev());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let router = Router::new().fallback(answer).with_state(server.clone());
    tokio::spawn(async move { axum::serve(listener, router).await });
    (stripe(&address), server)
}

fn request(price_id: Option<&str>) -> CheckoutRequest {
    CheckoutRequest {
        customer_id: "cus_1".to_owned(),
        price_id: price_id.map(str::to_owned),
        title: "Rust & Axum".to_owned(),
        amount_minor: 4900,
        user_id: UserId::new("u"),
        course_id: CourseId::new("c"),
        enrollment_id: EnrollmentId::new("e"),
    }
}

fn fields(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
    owned.collect()
}

#[tokio::test]
async fn a_customer_is_created_like_the_official_library_does() {
    let (stripe, server) = start(&[(200, r#"{"id":"cus_1"}"#)]).await;
    let user = UserId::new("u");
    let id = stripe
        .create_customer(&user, "a@b.co", "An Nguyễn")
        .await
        .unwrap();
    assert_eq!(id, "cus_1");
    let seen = server.seen.lock().unwrap();
    assert_eq!(seen[0].line, "POST /v1/customers");
    assert_eq!(seen[0].headers["stripe-version"], "2026-12-16.endive");
    assert_eq!(seen[0].headers["authorization"], "Bearer sk_test_fake");
    assert_eq!(
        seen[0].headers["content-type"],
        "application/x-www-form-urlencoded"
    );
    let expected = [
        ("email", "a@b.co"),
        ("name", "An Nguyễn"),
        ("metadata[userId]", "u"),
    ];
    assert_eq!(seen[0].fields, fields(&expected));
}

#[tokio::test]
async fn a_checkout_sells_a_known_price_or_a_named_amount() {
    let (stripe, server) = start(&[(200, SESSION), (200, SESSION)]).await;
    for price in [Some("price_1"), None] {
        let url = stripe.create_checkout(&request(price)).await.unwrap();
        assert_eq!(url.as_str(), "https://pay.example/cs_1");
    }
    let common = [
        ("customer", "cus_1"),
        ("line_items[0][quantity]", "1"),
        ("mode", "payment"),
        (
            "success_url",
            "https://web.example/payment/success?session_id={CHECKOUT_SESSION_ID}",
        ),
        ("cancel_url", "https://web.example/payment/cancel"),
        ("metadata[userId]", "u"),
        ("metadata[courseId]", "c"),
        ("metadata[enrollmentId]", "e"),
    ];
    let known = [("line_items[0][price]", "price_1")];
    let named = [
        ("line_items[0][price_data][currency]", "usd"),
        (
            "line_items[0][price_data][product_data][name]",
            "Rust & Axum",
        ),
        ("line_items[0][price_data][unit_amount]", "4900"),
    ];
    let seen = server.seen.lock().unwrap();
    assert_eq!(seen[0].line, "POST /v1/checkout/sessions");
    assert_eq!(seen[0].fields, fields(&[&common[..], &known].concat()));
    assert_eq!(seen[1].fields, fields(&[&common[..], &named].concat()));
    let key = |index: usize| seen[index].headers["idempotency-key"].clone();
    assert_ne!(key(0), key(1));
}

#[tokio::test]
async fn a_stumble_is_retried_once_with_the_same_key() {
    let (stripe, server) = start(&[(500, ""), (200, SESSION), (503, ""), (503, "")]).await;
    stripe.create_checkout(&request(None)).await.unwrap();
    let error = stripe.create_checkout(&request(None)).await.unwrap_err();
    assert_eq!(error.code, "PAYMENT_UNAVAILABLE");
    let seen = server.seen.lock().unwrap();
    assert_eq!(seen.len(), 4);
    let key = |index: usize| &seen[index].headers["idempotency-key"];
    assert_eq!(key(0), key(1));
}

#[tokio::test]
async fn a_checkout_is_read_by_its_id_only() {
    let missing = r#"{"error":{"type":"invalid_request_error","code":"resource_missing"}}"#;
    let (stripe, server) = start(&[(200, SESSION), (404, missing)]).await;
    let checkout = stripe
        .get_checkout("cs_1")
        .await
        .unwrap()
        .into_paid()
        .unwrap();
    assert_eq!(
        (checkout.id.as_str(), checkout.amount_minor),
        ("cs_1", 4900)
    );
    assert_eq!(checkout.enrollment_id, EnrollmentId::new("e"));
    for id in [
        "cs_2",
        "cs_1/../../customers",
        "../customers/cus_1",
        "cs_1?expand[]=x",
        "",
    ] {
        assert_eq!(
            stripe.get_checkout(id).await.unwrap_err().code,
            "CHECKOUT_NOT_FOUND"
        );
    }
    let seen = server.seen.lock().unwrap();
    let lines: Vec<&str> = seen.iter().map(|seen| seen.line.as_str()).collect();
    assert_eq!(
        lines,
        [
            "GET /v1/checkout/sessions/cs_1",
            "GET /v1/checkout/sessions/cs_2"
        ]
    );
}

#[tokio::test]
async fn a_failure_does_not_repeat_what_stripe_says_about_the_key() {
    let refused = r#"{"error":{"type":"invalid_request_error","message":"Bad key sk_test_fake"}}"#;
    let (stripe, _) = start(&[(401, refused)]).await;
    let error = stripe.get_checkout("cs_1").await.unwrap_err();
    assert_eq!(error.code, "PAYMENT_UNAVAILABLE");
    let cause = error.source.unwrap().to_string();
    assert!(
        cause.contains("401") && !cause.contains("sk_test_fake"),
        "{cause}"
    );
}

fn sign(secret: &str, seconds: i64, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{seconds}.{body}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

fn event(kind: &str) -> String {
    format!(r#"{{"type":"{kind}","data":{{"object":{SESSION}}}}}"#)
}

#[test]
fn only_messages_that_stripe_signed_lately_are_read() {
    let stripe = stripe("http://127.0.0.1:1");
    let body = event("checkout.session.completed");
    let good = sign(SECRET, NOW, &body);
    let bad = sign("other", NOW, &body);
    let code = |body: &str, header: &str| {
        stripe
            .parse_event(body.as_bytes(), header)
            .map_err(|error| error.code)
    };
    for header in [
        format!("t={NOW},v1={good}"),
        format!("t={NOW},v1={bad},v1={good},v0=x"),
        format!("t={},v1={}", NOW - 300, sign(SECRET, NOW - 300, &body)),
    ] {
        let event = code(&body, &header).unwrap();
        assert!(matches!(event, PaymentEvent::CheckoutCompleted(checkout) if checkout.is_paid));
    }
    for header in [
        format!("t={NOW},v1={bad}"),
        format!("t={NOW},v0={good}"),
        format!("t={},v1={good}", NOW - 1),
        format!("t={},v1={}", NOW - 301, sign(SECRET, NOW - 301, &body)),
        format!("v1={good}"),
        format!("t=soon,v1={}", sign(SECRET, NOW, &body)),
        String::new(),
    ] {
        assert_eq!(code(&body, &header), Err("INVALID_SIGNATURE"), "{header}");
    }
    let changed = body.replace("4900", "1");
    assert_eq!(
        code(&changed, &format!("t={NOW},v1={good}")),
        Err("INVALID_SIGNATURE")
    );
}

#[test]
fn messages_are_read_by_their_type() {
    let stripe = stripe("http://127.0.0.1:1");
    let read = |body: &str| {
        let header = format!("t={NOW},v1={}", sign(SECRET, NOW, body));
        stripe
            .parse_event(body.as_bytes(), &header)
            .map_err(|error| error.code)
    };
    let late = read(&event("checkout.session.async_payment_succeeded"));
    assert!(matches!(late, Ok(PaymentEvent::CheckoutCompleted(_))));
    assert_eq!(
        read(r#"{"type":"invoice.paid","data":{}}"#),
        Ok(PaymentEvent::Ignored)
    );
    for body in [
        "{}",
        "no",
        r#"{"type":"checkout.session.completed","data":{"object":{}}}"#,
    ] {
        assert_eq!(read(body), Err("INVALID_EVENT"), "{body}");
    }
    // Made by Stripe's library for Node.
    let header = "t=1700000000,v1=38877139021993b830af32feea6e18a8da83eb2f6e49ee50bd9e4cf4ca4d3789";
    let error = stripe.parse_event(br#"{"a":1}"#, header).unwrap_err();
    assert_eq!(error.code, "INVALID_EVENT");
}
