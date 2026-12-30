//! The language that the visitor reads.

use std::{
    convert::Infallible,
    future::{Future, ready},
};

use axum::{extract::FromRequestParts, http::request::Parts};
use backend_domain::locale::Locale;
use url::form_urlencoded;

/// Reads `?locale=`. A missing or unknown language is English, never an error.
#[derive(Clone, Copy, Debug)]
pub struct RequestLocale(
    /// The language.
    pub Locale,
);

impl<S: Send + Sync> FromRequestParts<S> for RequestLocale {
    type Rejection = Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let query = parts.uri.query().unwrap_or_default();
        let value = form_urlencoded::parse(query.as_bytes()).find(|(name, _)| name == "locale");
        let locale = Locale::parse(value.as_ref().map(|(_, value)| value.as_ref()));
        ready(Ok(Self(locale)))
    }
}
