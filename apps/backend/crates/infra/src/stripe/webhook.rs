//! Messages from Stripe: <https://docs.stripe.com/webhooks#verify-manually>.

use backend_domain::{enrollments::checkout::PaymentEvent, error::AppError};
use hmac::{Hmac, KeyInit, Mac};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use sha2::Sha256;
use time::{Duration, OffsetDateTime};

use super::session::Session;

/// An older message may be a copy that somebody sends again.
const MAX_AGE: Duration = Duration::minutes(5);

#[derive(Deserialize)]
struct EventKind {
    r#type: String,
}

#[derive(Deserialize)]
struct Event {
    data: EventData,
}

#[derive(Deserialize)]
struct EventData {
    object: Session,
}

/// Checks who signed the exact bytes of the message, and when.
pub(crate) fn check_signature(
    body: &[u8],
    header: &str,
    secret: &SecretString,
    now: OffsetDateTime,
) -> Result<(), AppError> {
    let parts = || header.split(',').filter_map(|part| part.split_once('='));
    let sent = parts()
        .find(|(name, _)| *name == "t")
        .map(|(_, value)| value);
    let seconds = sent.and_then(|sent| sent.parse().ok());
    let is_recent = seconds
        .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok())
        .is_some_and(|sent| now - sent <= MAX_AGE);
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.expose_secret().as_bytes())
        .map_err(AppError::internal)?;
    mac.update(sent.unwrap_or_default().as_bytes());
    mac.update(b".");
    mac.update(body);
    // While a secret is being replaced, Stripe signs with both.
    let is_signed = parts()
        .filter(|(name, _)| *name == "v1")
        .filter_map(|(_, value)| hex::decode(value).ok())
        .any(|signature| mac.clone().verify_slice(&signature).is_ok());
    if is_recent && is_signed {
        Ok(())
    } else {
        let detail = "The signature is wrong or too old";
        Err(AppError::invalid_input("INVALID_SIGNATURE", detail))
    }
}

/// Reads a message whose signature is right.
pub(crate) fn read_event(body: &[u8]) -> Result<PaymentEvent, AppError> {
    let kind: EventKind = serde_json::from_slice(body).map_err(invalid_event)?;
    match kind.r#type.as_str() {
        // The second one follows when a bank needs days to pay.
        "checkout.session.completed" | "checkout.session.async_payment_succeeded" => {
            let event: Event = serde_json::from_slice(body).map_err(invalid_event)?;
            Ok(PaymentEvent::CheckoutCompleted(event.data.object.into()))
        }
        _ => Ok(PaymentEvent::Ignored),
    }
}

fn invalid_event(error: serde_json::Error) -> AppError {
    AppError::invalid_input("INVALID_EVENT", "The event cannot be read").caused_by(error)
}
