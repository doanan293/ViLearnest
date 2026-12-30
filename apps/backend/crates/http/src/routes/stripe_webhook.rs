//! `/api/v1/webhooks/stripe`: messages from Stripe. The address is registered there.

use std::sync::Arc;

use axum::{Json, Router, body::Bytes, extract::State, http::HeaderMap, routing::post};
use serde::Serialize;

use crate::{container::Container, problem::HttpResult};

/// The endpoint. It needs no session and no `Origin`: the signature says who is calling.
pub fn routes() -> Router<Arc<Container>> {
    Router::new().route("/api/v1/webhooks/stripe", post(receive))
}

#[derive(Serialize)]
struct Received {
    received: bool,
}

/// Takes the bytes as they came, because the signature covers exactly those.
async fn receive(
    State(app): State<Arc<Container>>,
    headers: HeaderMap,
    body: Bytes,
) -> HttpResult<Json<Received>> {
    let signature = headers
        .get("stripe-signature")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let handle = &app.enrollments.handle_payment_event;
    handle.execute(&body, signature).await?;
    Ok(Json(Received { received: true }))
}
