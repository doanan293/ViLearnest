//! `/api/v1/auth`: signing up, in and out.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    middleware::from_fn_with_state,
    routing::{get, post},
};
use axum_extra::extract::cookie::CookieJar;
use backend_domain::{accounts::code::CodePurpose, accounts::user::User, actor::Role};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use crate::{
    container::Container,
    extract::json::ValidJson,
    problem::HttpResult,
    rate_limit::limit_requests,
    routes::social::start_social,
    session::{CurrentSession, sign_in},
};

type App = State<Arc<Container>>;
/// Nothing to say, except in the cookies.
type Signed = HttpResult<(CookieJar, StatusCode)>;

/// The endpoints below `/api/v1/auth`.
pub fn routes(app: &Arc<Container>) -> Router<Arc<Container>> {
    Router::new()
        .route("/sign-up", post(sign_up))
        .route("/codes", post(send_code))
        .route("/verify-email", post(verify_email))
        .route("/sign-in/password", post(sign_in_with_password))
        .route("/sign-in/code", post(sign_in_with_code))
        .route("/sign-in/social", post(start_social))
        .route("/reset-password", post(reset_password))
        .route("/email-exists", post(email_exists))
        .route_layer(from_fn_with_state(app.clone(), limit_requests))
        .route("/sign-out", post(sign_out))
        .route("/session", get(session))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignUpBody {
    name: String,
    email: String,
    password: SecretString,
}

async fn sign_up(
    State(app): App,
    ValidJson(body): ValidJson<SignUpBody>,
) -> HttpResult<StatusCode> {
    app.accounts
        .sign_up
        .execute(&body.name, &body.email, body.password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Purpose {
    VerifyEmail,
    SignIn,
    ResetPassword,
}

impl From<Purpose> for CodePurpose {
    fn from(purpose: Purpose) -> Self {
        match purpose {
            Purpose::VerifyEmail => Self::VerifyEmail,
            Purpose::SignIn => Self::SignIn,
            Purpose::ResetPassword => Self::ResetPassword,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SendCodeBody {
    email: String,
    purpose: Purpose,
}

async fn send_code(
    State(app): App,
    ValidJson(body): ValidJson<SendCodeBody>,
) -> HttpResult<StatusCode> {
    app.accounts
        .send_code
        .execute(&body.email, body.purpose.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CodeBody {
    email: String,
    code: SecretString,
}

async fn verify_email(
    State(app): App,
    ValidJson(body): ValidJson<CodeBody>,
) -> HttpResult<StatusCode> {
    app.accounts
        .verify_email
        .execute(&body.email, &body.code)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn sign_in_with_code(
    State(app): App,
    jar: CookieJar,
    ValidJson(body): ValidJson<CodeBody>,
) -> Signed {
    let session = app
        .accounts
        .sign_in_with_code
        .execute(&body.email, &body.code)
        .await?;
    Ok((sign_in(&app, jar, &session), StatusCode::NO_CONTENT))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PasswordBody {
    email: String,
    password: SecretString,
}

async fn sign_in_with_password(
    State(app): App,
    jar: CookieJar,
    ValidJson(body): ValidJson<PasswordBody>,
) -> Signed {
    let session = app
        .accounts
        .sign_in_with_password
        .execute(&body.email, body.password)
        .await?;
    Ok((sign_in(&app, jar, &session), StatusCode::NO_CONTENT))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResetPasswordBody {
    email: String,
    code: SecretString,
    password: SecretString,
}

async fn reset_password(
    State(app): App,
    ValidJson(body): ValidJson<ResetPasswordBody>,
) -> HttpResult<StatusCode> {
    app.accounts
        .reset_password
        .execute(&body.email, &body.code, body.password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmailBody {
    email: String,
}

#[derive(Serialize)]
struct EmailExists {
    exists: bool,
}

async fn email_exists(
    State(app): App,
    ValidJson(body): ValidJson<EmailBody>,
) -> HttpResult<Json<EmailExists>> {
    let exists = app.accounts.check_email_exists.execute(&body.email).await?;
    Ok(Json(EmailExists { exists }))
}

async fn sign_out(State(app): App, jar: CookieJar) -> Signed {
    if let Some(token) = app.cookies.read(&jar, "session") {
        app.accounts.sign_out.execute(&token).await?;
    }
    Ok((
        jar.add(app.cookies.forget("session")),
        StatusCode::NO_CONTENT,
    ))
}

#[derive(Serialize)]
struct SessionBody {
    user: SessionUser,
}

#[derive(Serialize)]
struct SessionUser {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: &'static str,
}

impl From<User> for SessionUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id.to_string(),
            name: user.name,
            email: user.email.to_string(),
            image: user.image,
            role: match user.role {
                Role::Admin => "admin",
                Role::User => "user",
            },
        }
    }
}

/// Also sends the cookie again, because using a session moves its end.
async fn session(
    State(app): App,
    jar: CookieJar,
    session: CurrentSession,
) -> (CookieJar, Json<SessionBody>) {
    let CurrentSession { active, token } = session;
    let cookie = app
        .cookies
        .session(&token, active.expires_at, app.clock.now());
    (
        jar.add(cookie),
        Json(SessionBody {
            user: active.user.into(),
        }),
    )
}
