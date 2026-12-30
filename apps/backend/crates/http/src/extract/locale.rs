//! The language that the visitor reads.

use std::{
    convert::Infallible,
    future::{Future, ready},
};

use axum::{extract::FromRequestParts, http::request::Parts};
use backend_domain::locale::Locale;
use url::form_urlencoded;
use utoipa::{
    IntoParams,
    openapi::{
        ObjectBuilder, Required, Type,
        path::{Parameter, ParameterBuilder, ParameterIn},
    },
};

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

impl IntoParams for RequestLocale {
    fn into_params(_: impl Fn() -> Option<ParameterIn>) -> Vec<Parameter> {
        let names = ObjectBuilder::new()
            .schema_type(Type::String)
            .enum_values(Some(["en", "vi"]));
        let locale = ParameterBuilder::new()
            .name("locale")
            .parameter_in(ParameterIn::Query)
            .required(Required::False)
            .description(Some(
                "The language of the answer. English when missing or unknown.",
            ))
            .schema(Some(names));
        vec![locale.build()]
    }
}
