//! A JSON body that is checked before the handler sees it.

use axum::{
    Json,
    extract::{FromRequest, Request},
};
use backend_domain::error::AppError;
use serde::de::DeserializeOwned;

use crate::problem::Problem;

/// Reads a request type and answers `VALIDATION_ERROR` when the body does not have its form. The
/// type refuses unknown fields with `#[serde(deny_unknown_fields)]`. Limits belong to the domain,
/// which checks them for every caller.
#[derive(Debug)]
pub struct ValidJson<T>(
    /// The body.
    pub T,
);

impl<S, T> FromRequest<S> for ValidJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = Problem;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(body) = Json::<T>::from_request(request, state)
            .await
            .map_err(|rejection| {
                AppError::invalid_input("VALIDATION_ERROR", rejection.body_text())
            })?;
        Ok(Self(body))
    }
}
