//! The session cookie, and who a request comes from.
//!
//! Plain cookies instead of `tower-sessions`: its store sees one opaque bag of data per session, while
//! ours needs the user's id in a column of its own, only the hash of the id, and rules on bans.

use std::sync::Arc;

use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::request::Parts,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use backend_application::accounts::get_session::ActiveSession;
use backend_domain::{accounts::session::NewSession, actor::Actor, error::AppError};
use secrecy::{ExposeSecret, SecretString};
use time::{Duration, OffsetDateTime};

use crate::{container::Container, problem::Problem};

/// Makes cookies that scripts cannot read and other sites cannot send along.
#[derive(Clone, Copy, Debug)]
pub struct Cookies {
    is_secure: bool,
}

impl Cookies {
    /// `is_secure` is off only for work on a local computer without HTTPS.
    #[must_use]
    pub fn new(is_secure: bool) -> Self {
        Self { is_secure }
    }

    /// The cookie that holds a session until it ends.
    #[must_use]
    pub fn session(
        self,
        token: &SecretString,
        end: OffsetDateTime,
        now: OffsetDateTime,
    ) -> Cookie<'static> {
        self.make("session", token.expose_secret().to_owned(), end - now)
    }

    /// A cookie of any name that lasts for `max_age`.
    #[must_use]
    pub fn make(self, name: &str, value: String, max_age: Duration) -> Cookie<'static> {
        Cookie::build((self.full_name(name), value))
            .path("/")
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(self.is_secure)
            .max_age(max_age)
            .build()
    }

    /// Makes the browser forget a cookie.
    #[must_use]
    pub fn forget(self, name: &str) -> Cookie<'static> {
        self.make(name, String::new(), Duration::ZERO)
    }

    /// Reads a cookie.
    #[must_use]
    pub fn read(self, jar: &CookieJar, name: &str) -> Option<SecretString> {
        jar.get(&self.full_name(name))
            .map(|cookie| cookie.value().into())
    }

    /// Browsers accept the prefix `__Host-` only from the site itself, not from a subdomain.
    fn full_name(self, name: &str) -> String {
        if self.is_secure {
            format!("__Host-{name}")
        } else {
            name.to_owned()
        }
    }
}

/// Adds the cookie of a new session.
pub fn sign_in(app: &Container, jar: CookieJar, session: &NewSession) -> CookieJar {
    jar.add(
        app.cookies
            .session(&session.token, session.expires_at, app.clock.now()),
    )
}

/// The session of a request, if it has one that works.
#[derive(Clone, Debug)]
pub struct CurrentSession {
    /// The user and the end of the session.
    pub active: ActiveSession,
    /// The token from the cookie.
    pub token: SecretString,
}

/// The signed-in user. As `Option<CurrentActor>` for pages that visitors may see too.
#[derive(Clone, Debug)]
pub struct CurrentActor(
    /// Goes to the use cases.
    pub Actor,
);

async fn find_session(parts: &Parts, app: &Container) -> Result<Option<CurrentSession>, Problem> {
    let jar = CookieJar::from_headers(&parts.headers);
    let Some(token) = app.cookies.read(&jar, "session") else {
        return Ok(None);
    };
    let active = app.accounts.get_session.execute(&token).await?;
    Ok(active.map(|active| CurrentSession { active, token }))
}

fn session_required() -> Problem {
    AppError::unauthenticated("SESSION_REQUIRED", "Sign in first").into()
}

impl FromRequestParts<Arc<Container>> for CurrentSession {
    type Rejection = Problem;

    async fn from_request_parts(
        parts: &mut Parts,
        app: &Arc<Container>,
    ) -> Result<Self, Self::Rejection> {
        find_session(parts, app).await?.ok_or_else(session_required)
    }
}

impl FromRequestParts<Arc<Container>> for CurrentActor {
    type Rejection = Problem;

    async fn from_request_parts(
        parts: &mut Parts,
        app: &Arc<Container>,
    ) -> Result<Self, Self::Rejection> {
        let session = find_session(parts, app)
            .await?
            .ok_or_else(session_required)?;
        Ok(Self(session.active.user.as_actor()))
    }
}

impl OptionalFromRequestParts<Arc<Container>> for CurrentActor {
    type Rejection = Problem;

    async fn from_request_parts(
        parts: &mut Parts,
        app: &Arc<Container>,
    ) -> Result<Option<Self>, Self::Rejection> {
        let session = find_session(parts, app).await?;
        Ok(session.map(|session| Self(session.active.user.as_actor())))
    }
}
