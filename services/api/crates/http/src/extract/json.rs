//! A JSON body that is checked before the handler sees it.

use api_domain::error::AppError;
use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;
use validator::{Validate, ValidationErrors};

use crate::problem::Problem;

const CODE: &str = "VALIDATION_ERROR";

/// Reads a request type and runs its rules. The type itself refuses unknown fields with
/// `#[serde(deny_unknown_fields)]`.
#[derive(Debug)]
pub struct ValidJson<T>(
    /// The checked body.
    pub T,
);

impl<S, T> FromRequest<S> for ValidJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = Problem;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(body) = Json::<T>::from_request(request, state)
            .await
            .map_err(|rejection| AppError::invalid_input(CODE, rejection.body_text()))?;
        body.validate()
            .map_err(|errors| AppError::invalid_input(CODE, describe(&errors)))?;
        Ok(Self(body))
    }
}

/// Names the fields only: the library's own text repeats the values, passwords included.
fn describe(errors: &ValidationErrors) -> String {
    let mut fields: Vec<&str> = errors.errors().keys().map(AsRef::as_ref).collect();
    fields.sort_unstable();
    format!("Not valid: {}", fields.join(", "))
}
