//! `/api/v1/auth`: signing up, in and out.

use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::CookieJar;
use backend_domain::{accounts::code::CodePurpose, accounts::user::User};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container,
    extract::json::ValidJson,
    problem::HttpResult,
    routes::{profile::RoleName, social::__path_start_social, social::start_social},
    session::{CurrentSession, sign_in},
};

type App = State<Arc<Container>>;
/// Nothing to say, except in the cookies.
type Signed = HttpResult<(CookieJar, StatusCode)>;

/// The endpoints below `/api/v1/auth` that somebody could use to guess passwords or codes.
#[must_use]
pub fn limited_routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(sign_up))
        .routes(routes!(send_code))
        .routes(routes!(verify_email))
        .routes(routes!(sign_in_with_password))
        .routes(routes!(sign_in_with_code))
        .routes(routes!(start_social))
        .routes(routes!(reset_password))
        .routes(routes!(email_exists))
}

/// The other endpoints below `/api/v1/auth`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(sign_out))
        .routes(routes!(get_session))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct SignUpBody {
    name: String,
    email: String,
    #[schema(value_type = String)]
    password: SecretString,
}

#[utoipa::path(
    post,
    path = "/sign-up",
    request_body = SignUpBody,
    responses((status = NO_CONTENT)),
    security(())
)]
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

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(as = CodePurpose)]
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

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct SendCodeBody {
    email: String,
    purpose: Purpose,
}

#[utoipa::path(
    post,
    path = "/codes",
    request_body = SendCodeBody,
    responses((status = NO_CONTENT)),
    security(())
)]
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

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct CodeBody {
    email: String,
    #[schema(value_type = String)]
    code: SecretString,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct VerifyEmailBody {
    email: String,
    #[schema(value_type = String)]
    code: SecretString,
    /// The one from the sign-up.
    #[schema(value_type = String)]
    password: SecretString,
}

#[utoipa::path(
    post,
    path = "/verify-email",
    request_body = VerifyEmailBody,
    responses((status = NO_CONTENT)),
    security(())
)]
async fn verify_email(
    State(app): App,
    ValidJson(body): ValidJson<VerifyEmailBody>,
) -> HttpResult<StatusCode> {
    app.accounts
        .verify_email
        .execute(&body.email, &body.code, body.password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/sign-in/code",
    request_body = CodeBody,
    responses((status = NO_CONTENT)),
    security(())
)]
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

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = PasswordSignInBody)]
struct PasswordBody {
    email: String,
    #[schema(value_type = String)]
    password: SecretString,
}

#[utoipa::path(
    post,
    path = "/sign-in/password",
    request_body = PasswordBody,
    responses((status = NO_CONTENT), (status = 401, description = "The email or the password is wrong")),
    security(())
)]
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

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct ResetPasswordBody {
    email: String,
    #[schema(value_type = String)]
    code: SecretString,
    #[schema(value_type = String)]
    password: SecretString,
}

#[utoipa::path(
    post,
    path = "/reset-password",
    request_body = ResetPasswordBody,
    responses((status = NO_CONTENT)),
    security(())
)]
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

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct EmailBody {
    email: String,
}

#[derive(Serialize, ToSchema)]
struct EmailExists {
    exists: bool,
}

#[utoipa::path(
    post,
    path = "/email-exists",
    request_body = EmailBody,
    responses((status = OK, body = EmailExists)),
    security(())
)]
async fn email_exists(
    State(app): App,
    ValidJson(body): ValidJson<EmailBody>,
) -> HttpResult<Json<EmailExists>> {
    let exists = app.accounts.check_email_exists.execute(&body.email).await?;
    Ok(Json(EmailExists { exists }))
}

#[utoipa::path(
    post,
    path = "/sign-out",
    responses((status = NO_CONTENT)),
    security(())
)]
async fn sign_out(State(app): App, jar: CookieJar) -> Signed {
    if let Some(token) = app.cookies.read(&jar, "session") {
        app.accounts.sign_out.execute(&token).await?;
    }
    Ok((
        jar.add(app.cookies.forget("session")),
        StatusCode::NO_CONTENT,
    ))
}

#[derive(Serialize, ToSchema)]
#[schema(as = Session)]
struct SessionBody {
    user: SessionUser,
}

#[derive(Serialize, ToSchema)]
struct SessionUser {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: RoleName,
}

impl From<User> for SessionUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id.to_string(),
            name: user.name,
            email: user.email.to_string(),
            image: user.image,
            role: user.role.into(),
        }
    }
}

/// Also sends the cookie again, because using a session moves its end.
#[utoipa::path(
    get,
    path = "/session",
    responses((status = OK, body = SessionBody))
)]
async fn get_session(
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
