//! Signing in with Google and GitHub: the way there and the way back.

use std::{collections::HashMap, sync::Arc};

use axum::{
    Json,
    extract::{Path, RawQuery, State},
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;
use backend_application::accounts::start_social_sign_in::StartedSignIn;
use backend_domain::accounts::social::ProviderName;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use time::Duration;
use url::{Url, form_urlencoded};

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container,
    extract::json::ValidJson,
    problem::{HttpResult, route_not_found},
    session::sign_in,
};

/// Remembers a started sign-in, in the browser that started it.
const COOKIE: &str = "social-sign-in";
const COOKIE_LIFETIME: Duration = Duration::minutes(10);

/// The way back. These addresses are registered at Google and GitHub and never change.
#[must_use]
pub fn callback_routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new().routes(routes!(finish_social))
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
#[schema(as = SocialProvider)]
enum Provider {
    Google,
    GitHub,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schema(as = SocialSignInBody)]
pub(super) struct StartBody {
    provider: Provider,
    return_to: String,
    error_return_to: String,
}

#[derive(Serialize, ToSchema)]
#[schema(as = SocialSignInStarted)]
pub(super) struct Started {
    url: String,
}

#[utoipa::path(
    post,
    path = "/sign-in/social",
    request_body = StartBody,
    responses((status = OK, body = Started)),
    security(())
)]
pub(super) async fn start_social(
    State(app): State<Arc<Container>>,
    jar: CookieJar,
    ValidJson(body): ValidJson<StartBody>,
) -> HttpResult<(CookieJar, Json<Started>)> {
    let provider = match body.provider {
        Provider::Google => ProviderName::Google,
        Provider::GitHub => ProviderName::GitHub,
    };
    let start = &app.accounts.start_social_sign_in;
    let started = start.execute(provider, &body.return_to, &body.error_return_to)?;
    let cookie = app
        .cookies
        .make(COOKIE, remember(provider, &started), COOKIE_LIFETIME);
    Ok((
        jar.add(cookie),
        Json(Started {
            url: started.authorize_url.into(),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/auth/callback/{provider}",
    responses((status = SEE_OTHER)),
    security(())
)]
async fn finish_social(
    State(app): State<Arc<Container>>,
    Path(provider): Path<String>,
    RawQuery(query): RawQuery,
    jar: CookieJar,
) -> Response {
    let provider = match provider.as_str() {
        "google" => ProviderName::Google,
        "github" => ProviderName::GitHub,
        _ => return route_not_found().await.into_response(),
    };
    let answer = parse(&query.unwrap_or_default());
    let cookie = app.cookies.read(&jar, COOKIE);
    let jar = jar.add(app.cookies.forget(COOKIE));
    let Some(pending) = cookie.and_then(|cookie| Pending::read(&app, provider, &cookie, &answer))
    else {
        return (jar, fail(login_page(&app), "SOCIAL_SIGN_IN_EXPIRED")).into_response();
    };
    let Some(code) = answer.get("code") else {
        return (jar, fail(pending.error_return_to, "SOCIAL_SIGN_IN_DENIED")).into_response();
    };
    let finish = &app.accounts.finish_social_sign_in;
    match finish
        .execute(provider, code.as_str().into(), pending.verifier)
        .await
    {
        Ok(session) => {
            let jar = sign_in(&app, jar, &session);
            (jar, Redirect::to(pending.return_to.as_str())).into_response()
        }
        Err(error) => {
            tracing::warn!(code = error.code, cause = ?error.source, "social sign-in failed");
            (jar, fail(pending.error_return_to, error.code)).into_response()
        }
    }
}

type Fields = HashMap<String, String>;

/// A sign-in that was started in this browser.
struct Pending {
    verifier: SecretString,
    return_to: Url,
    error_return_to: Url,
}

impl Pending {
    /// Reads the cookie, if it belongs to this answer. The addresses are checked again, because a
    /// cookie is input like any other.
    fn read(
        app: &Container,
        provider: ProviderName,
        cookie: &SecretString,
        answer: &Fields,
    ) -> Option<Self> {
        let fields = parse(cookie.expose_secret());
        let is_ours = fields.get("provider")? == provider.as_str()
            && fields.get("state")? == answer.get("state")?;
        is_ours.then_some(())?;
        Some(Self {
            verifier: fields.get("verifier")?.as_str().into(),
            return_to: app.origins.accept(fields.get("return_to")?)?,
            error_return_to: app.origins.accept(fields.get("error_return_to")?)?,
        })
    }
}

fn remember(provider: ProviderName, started: &StartedSignIn) -> String {
    form_urlencoded::Serializer::new(String::new())
        .append_pair("provider", provider.as_str())
        .append_pair("state", started.state.expose_secret())
        .append_pair("verifier", started.verifier.expose_secret())
        .append_pair("return_to", started.return_to.as_str())
        .append_pair("error_return_to", started.error_return_to.as_str())
        .finish()
}

fn parse(text: &str) -> Fields {
    form_urlencoded::parse(text.as_bytes())
        .into_owned()
        .collect()
}

/// The web app adds the visitor's language to this address.
fn login_page(app: &Container) -> Url {
    let mut url = app.web.clone();
    url.set_path("/login");
    url
}

fn fail(mut page: Url, code: &str) -> Redirect {
    page.query_pairs_mut().append_pair("error", code);
    Redirect::to(page.as_str())
}
