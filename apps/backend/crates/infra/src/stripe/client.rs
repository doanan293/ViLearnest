//! Requests to Stripe.

use std::sync::Arc;

use async_trait::async_trait;
use backend_domain::{
    enrollments::{
        checkout::{Checkout, CheckoutRequest, PaymentEvent},
        errors::{checkout_not_found, payment_unavailable},
        ports::PaymentGateway,
    },
    error::AppError,
    ids::UserId,
    ports::Clock,
};
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use url::Url;
use uuid::Uuid;

use super::{
    session::{COURSE_ID, ENROLLMENT_ID, Session, USER_ID},
    webhook::{check_signature, read_event},
};

/// The version that the answers are written for. Stripe keeps old versions working.
const API_VERSION: &str = "2026-12-16.endive";

/// Our account at Stripe.
#[derive(Clone, Debug)]
pub struct StripeAccount {
    /// Proves to Stripe who we are.
    pub secret_key: SecretString,
    /// Proves to us that a message comes from Stripe.
    pub webhook_secret: SecretString,
    /// Stripe's address, which is its own except in tests.
    pub api: Url,
    /// The start page of the web app, where learners come back to.
    pub web: Url,
}

/// Takes payments with Stripe.
#[derive(Clone)]
pub struct Stripe {
    account: StripeAccount,
    http: Client,
    clock: Arc<dyn Clock>,
}

#[derive(Deserialize)]
struct Customer {
    id: String,
}

#[derive(Deserialize)]
struct Failure {
    error: FailureDetails,
}

#[derive(Deserialize)]
struct FailureDetails {
    r#type: String,
    code: Option<String>,
}

impl Stripe {
    /// Uses `account`.
    #[must_use]
    pub fn new(account: StripeAccount, http: Client, clock: Arc<dyn Clock>) -> Self {
        Self {
            account,
            http,
            clock,
        }
    }

    /// Stripe's own address.
    ///
    /// # Errors
    ///
    /// Never in practice: the address is fixed.
    pub fn api() -> Result<Url, AppError> {
        Url::parse("https://api.stripe.com").map_err(AppError::internal)
    }

    fn url(&self, path: &str) -> Result<Url, AppError> {
        self.account.api.join(path).map_err(AppError::internal)
    }

    fn page(&self, path: &str) -> String {
        let web = self.account.web.as_str().trim_end_matches('/');
        format!("{web}{path}")
    }

    /// Creates something. The key lets Stripe recognise the second try of the same request.
    async fn create(&self, path: &str, fields: &[(String, String)]) -> Result<Response, AppError> {
        let request = self.http.post(self.url(path)?).form(fields);
        self.send(request.header("Idempotency-Key", Uuid::new_v4().to_string()))
            .await
    }

    /// Sends a request, and once more when Stripe stumbles.
    async fn send(&self, request: RequestBuilder) -> Result<Response, AppError> {
        let request = request
            .bearer_auth(self.account.secret_key.expose_secret())
            .header("Stripe-Version", API_VERSION);
        let again = request.try_clone();
        let first = request.send().await;
        let has_stumbled = first.as_ref().map_or(true, |answer| {
            answer.status().is_server_error() || answer.status() == StatusCode::CONFLICT
        });
        let answer = match again {
            Some(again) if has_stumbled => again.send().await,
            _ => first,
        };
        answer.map_err(|error| payment_unavailable().caused_by(error))
    }
}

/// Reads a successful answer. Of a failure the log gets the kind, not the text, which may name the
/// key.
async fn read<T: for<'de> Deserialize<'de>>(answer: Response) -> Result<T, AppError> {
    let status = answer.status();
    let body = answer
        .bytes()
        .await
        .map_err(|error| payment_unavailable().caused_by(error))?;
    if status.is_success() {
        return serde_json::from_slice(&body)
            .map_err(|error| payment_unavailable().caused_by(error));
    }
    let kind = serde_json::from_slice::<Failure>(&body).map_or_else(
        |_| "unreadable".to_owned(),
        |Failure { error }| format!("{} {}", error.r#type, error.code.unwrap_or_default()),
    );
    Err(payment_unavailable().caused_by(format!("Stripe answered {status}: {kind}")))
}

fn metadata(name: &str, value: &str) -> (String, String) {
    (format!("metadata[{name}]"), value.to_owned())
}

/// What is sold: a price that Stripe knows, or a name and an amount.
fn line_item(request: &CheckoutRequest) -> Vec<(String, String)> {
    let field = |name: &str, value: String| (format!("line_items[0]{name}"), value);
    let mut fields = match &request.price_id {
        Some(price) => vec![field("[price]", price.clone())],
        None => vec![
            field("[price_data][currency]", "usd".to_owned()),
            field("[price_data][product_data][name]", request.title.clone()),
            field(
                "[price_data][unit_amount]",
                request.amount_minor.to_string(),
            ),
        ],
    };
    fields.push(field("[quantity]", "1".to_owned()));
    fields
}

/// Keeps anything out of the path that is not an id.
fn is_session_id(id: &str) -> bool {
    id.starts_with("cs_") && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[async_trait]
impl PaymentGateway for Stripe {
    async fn create_customer(
        &self,
        user: &UserId,
        email: &str,
        name: &str,
    ) -> Result<String, AppError> {
        let fields = [
            ("email".to_owned(), email.to_owned()),
            ("name".to_owned(), name.to_owned()),
            metadata(USER_ID, user.as_str()),
        ];
        let customer: Customer = read(self.create("/v1/customers", &fields).await?).await?;
        Ok(customer.id)
    }

    async fn create_checkout(&self, request: &CheckoutRequest) -> Result<Url, AppError> {
        let success = self.page("/payment/success?session_id={CHECKOUT_SESSION_ID}");
        let mut fields = line_item(request);
        fields.extend([
            ("customer".to_owned(), request.customer_id.clone()),
            ("mode".to_owned(), "payment".to_owned()),
            ("success_url".to_owned(), success),
            ("cancel_url".to_owned(), self.page("/payment/cancel")),
            metadata(USER_ID, request.user_id.as_str()),
            metadata(COURSE_ID, request.course_id.as_str()),
            metadata(ENROLLMENT_ID, request.enrollment_id.as_str()),
        ]);
        let session: Session = read(self.create("/v1/checkout/sessions", &fields).await?).await?;
        session
            .url
            .ok_or_else(|| payment_unavailable().caused_by("the checkout has no address"))
    }

    async fn get_checkout(&self, id: &str) -> Result<Checkout, AppError> {
        if !is_session_id(id) {
            return Err(checkout_not_found());
        }
        let url = self.url(&format!("/v1/checkout/sessions/{id}"))?;
        let answer = self.send(self.http.get(url)).await?;
        if answer.status() == StatusCode::NOT_FOUND {
            return Err(checkout_not_found());
        }
        read::<Session>(answer).await.map(Checkout::from)
    }

    fn parse_event(&self, body: &[u8], signature: &str) -> Result<PaymentEvent, AppError> {
        let secret = &self.account.webhook_secret;
        check_signature(body, signature, secret, self.clock.now())?;
        read_event(body)
    }
}
