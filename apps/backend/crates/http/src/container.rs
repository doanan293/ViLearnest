//! Builds everything the server needs. The only file that knows the `infra` crate.

use std::{error::Error, sync::Arc};

use backend_application::accounts::{
    CodeChecker, SessionStarter, SocialProviders, check_email_exists::CheckEmailExists,
    finish_social_sign_in::FinishSocialSignIn, get_session::GetSession,
    reset_password::ResetPassword, send_code::SendCode, sign_in_with_code::SignInWithCode,
    sign_in_with_password::SignInWithPassword, sign_out::SignOut, sign_up::SignUp,
    start_social_sign_in::StartSocialSignIn, verify_email::VerifyEmail,
};
use backend_domain::{
    accounts::{
        origin::TrustedOrigins,
        ports::{EmailSender, SocialProvider},
    },
    ports::Clock,
};
use backend_infra::{
    email::{
        log_sender::LogSender,
        smtp_sender::{SmtpSender, resend},
    },
    http_client,
    oauth::{OAuthApp, github::GitHub, google::Google},
    postgres::{
        PgPool, code_repository::PgCodeRepository, connect, migrator,
        session_repository::PgSessionRepository, user_repository::PgUserRepository,
    },
    security::{random::RandomSecrets, scrypt_hasher::ScryptHasher},
    system::{SystemClock, UuidGenerator},
};
use secrecy::{ExposeSecret, SecretString};
use url::Url;

pub use backend_infra::postgres::migrator::MigrationError;

use crate::{
    client_address::ClientAddresses,
    rate_limit::RateLimiter,
    session::Cookies,
    settings::{AppEnv, Settings},
};

/// Why the server cannot start.
pub type StartError = Box<dyn Error + Send + Sync>;

/// The parts that tests replace.
pub struct Adapters {
    /// The database.
    pub pool: PgPool,
    /// Sends mail.
    pub emails: Arc<dyn EmailSender>,
    /// Google and GitHub.
    pub social: SocialProviders,
    /// The time.
    pub clock: Arc<dyn Clock>,
}

/// Everything that handlers use.
pub struct Container {
    /// Signing up, in and out.
    pub accounts: Accounts,
    /// The time.
    pub clock: Arc<dyn Clock>,
    /// Which web addresses are ours.
    pub origins: TrustedOrigins,
    /// The start page of the web app.
    pub web: Url,
    /// How cookies are made.
    pub cookies: Cookies,
    /// Who a visitor is, by address.
    pub addresses: ClientAddresses,
    /// Absent in development, where tests sign in all the time.
    pub limiter: Option<RateLimiter>,
}

/// The use cases around accounts.
pub struct Accounts {
    /// Creates an account.
    pub sign_up: SignUp,
    /// Sends a code by email.
    pub send_code: SendCode,
    /// Confirms an address.
    pub verify_email: VerifyEmail,
    /// Signs in with a password.
    pub sign_in_with_password: SignInWithPassword,
    /// Signs in with a code.
    pub sign_in_with_code: SignInWithCode,
    /// Sends somebody to a provider.
    pub start_social_sign_in: StartSocialSignIn,
    /// Signs in somebody who comes back.
    pub finish_social_sign_in: FinishSocialSignIn,
    /// Sets a new password.
    pub reset_password: ResetPassword,
    /// Ends a session.
    pub sign_out: SignOut,
    /// Finds out who is asking.
    pub get_session: GetSession,
    /// Tells whether an address is taken.
    pub check_email_exists: CheckEmailExists,
}

impl Container {
    /// Builds the real server.
    ///
    /// # Errors
    ///
    /// When a setting cannot be used.
    pub fn build(settings: &Settings) -> Result<Self, StartError> {
        let adapters = Adapters {
            pool: connect(settings.database_url.expose_secret())?,
            emails: email_sender(settings)?,
            social: social_providers(settings)?,
            clock: Arc::new(SystemClock),
        };
        Self::with(settings, adapters)
    }

    /// Builds a server around the given adapters.
    ///
    /// # Errors
    ///
    /// When the limits for requests make no sense, which would be a bug.
    pub fn with(settings: &Settings, adapters: Adapters) -> Result<Self, StartError> {
        let is_production = settings.app_env == AppEnv::Production;
        let origins = TrustedOrigins::new(settings.trusted_origins());
        let limiter = RateLimiter::new().ok_or("the rate limit is not valid")?;
        Ok(Self {
            clock: adapters.clock.clone(),
            accounts: Accounts::new(adapters, origins.clone()),
            origins,
            web: settings.frontend_url.clone(),
            cookies: Cookies::new(is_production),
            addresses: ClientAddresses::new(settings.proxy_shared_secret.clone()),
            limiter: is_production.then_some(limiter),
        })
    }
}

impl Accounts {
    fn new(adapters: Adapters, origins: TrustedOrigins) -> Self {
        let Adapters {
            pool,
            emails,
            social,
            clock,
        } = adapters;
        let users = Arc::new(PgUserRepository::new(pool.clone()));
        let codes = Arc::new(PgCodeRepository::new(pool.clone()));
        let sessions = Arc::new(PgSessionRepository::new(pool));
        let secrets = Arc::new(RandomSecrets);
        let hasher = Arc::new(ScryptHasher::new());
        let ids = Arc::new(UuidGenerator);
        let checker = CodeChecker::new(codes.clone(), secrets.clone(), clock.clone());
        let starter = SessionStarter::new(sessions.clone(), secrets.clone(), clock.clone());
        Self {
            sign_up: SignUp::new(users.clone(), hasher.clone(), ids.clone()),
            send_code: SendCode::new(users.clone(), codes, secrets.clone(), emails, clock.clone()),
            verify_email: VerifyEmail::new(users.clone(), checker.clone()),
            sign_in_with_password: SignInWithPassword::new(
                users.clone(),
                hasher.clone(),
                starter.clone(),
            ),
            sign_in_with_code: SignInWithCode::new(users.clone(), checker.clone(), starter.clone()),
            start_social_sign_in: StartSocialSignIn::new(social.clone(), secrets.clone(), origins),
            finish_social_sign_in: FinishSocialSignIn::new(social, users.clone(), ids, starter),
            reset_password: ResetPassword::new(users.clone(), hasher, checker),
            sign_out: SignOut::new(sessions.clone(), secrets.clone()),
            get_session: GetSession::new(sessions, secrets, clock),
            check_email_exists: CheckEmailExists::new(users),
        }
    }
}

fn email_sender(settings: &Settings) -> Result<Arc<dyn EmailSender>, StartError> {
    if settings.resend_api_key.expose_secret().starts_with("mock-") {
        return Ok(Arc::new(LogSender));
    }
    Ok(Arc::new(SmtpSender::new(
        resend(&settings.resend_api_key)?,
        &settings.email_from,
    )?))
}

fn social_providers(settings: &Settings) -> Result<SocialProviders, StartError> {
    let http = http_client::build()?;
    let app = |client_id: &str, client_secret: &SecretString, path| {
        Ok::<_, StartError>(OAuthApp {
            client_id: client_id.to_owned(),
            client_secret: client_secret.clone(),
            redirect_url: settings.api_base_url.join(path)?,
        })
    };
    let google = app(
        &settings.auth_google_client_id,
        &settings.auth_google_client_secret,
        "/api/auth/callback/google",
    )?;
    let github = app(
        &settings.auth_github_client_id,
        &settings.auth_github_client_secret,
        "/api/auth/callback/github",
    )?;
    let google: Arc<dyn SocialProvider> =
        Arc::new(Google::new(google, Google::endpoints()?, http.clone()));
    Ok(SocialProviders {
        google,
        github: Arc::new(GitHub::new(github, GitHub::endpoints()?, http)),
    })
}

/// What the `migrate` command does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MigrateMode {
    /// Runs new migrations.
    Run,
    /// Says whether `Adopt` would work, and changes nothing.
    Check,
    /// Takes over a database that Drizzle built.
    Adopt,
}

/// Runs the `migrate` command.
///
/// # Errors
///
/// When the database does not answer, or is not in the state that `mode` needs.
pub async fn migrate(database_url: &SecretString, mode: MigrateMode) -> Result<(), MigrationError> {
    let pool = connect(database_url.expose_secret())?;
    match mode {
        MigrateMode::Run => migrator::run(&pool).await,
        MigrateMode::Check => migrator::check(&pool).await,
        MigrateMode::Adopt => migrator::adopt(&pool).await,
    }
}
