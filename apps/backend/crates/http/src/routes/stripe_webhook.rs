//! `/api/v1/webhooks/stripe`: messages from Stripe. The address is registered there.

use std::sync::Arc;

use axum::{Json, body::Bytes, extract::State, http::HeaderMap};
use serde::Serialize;

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{container::Container, problem::HttpResult};

/// The endpoint. It needs no session and no `Origin`: the signature says who is calling.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new().routes(routes!(receive_stripe_event))
}

#[derive(Serialize, ToSchema)]
#[schema(as = WebhookReceived)]
struct Received {
    received: bool,
}

/// Takes the bytes as they came, because the signature covers exactly those.
#[utoipa::path(
    post,
    path = "/api/v1/webhooks/stripe",
    responses((status = OK, body = Received), (status = 400, description = "The signature or the message is wrong")),
    security(())
)]
async fn receive_stripe_event(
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
