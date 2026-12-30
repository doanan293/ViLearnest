//! Signing up, signing in and out.

pub mod check_email_exists;
pub mod finish_social_sign_in;
pub mod get_session;
pub mod reset_password;
pub mod send_code;
pub mod sign_in_with_code;
pub mod sign_in_with_password;
pub mod sign_out;
pub mod sign_up;
pub mod start_social_sign_in;
pub mod verify_email;

use std::sync::Arc;

use backend_domain::{
    accounts::{
        code::CodePurpose,
        email::Email,
        errors::{invalid_code, invalid_credentials, user_banned},
        password::Password,
        ports::{
            CodeRepository, Credentials, PasswordHasher, SecretGenerator, SessionRepository,
            SocialProvider, UserRepository,
        },
        session::{NewSession, Session},
        social::ProviderName,
        user::User,
    },
    error::AppError,
    ports::Clock,
};
use secrecy::SecretString;

/// The services that people can sign in with.
#[derive(Clone)]
pub struct SocialProviders {
    /// Google.
    pub google: Arc<dyn SocialProvider>,
    /// GitHub.
    pub github: Arc<dyn SocialProvider>,
}

impl SocialProviders {
    fn get(&self, name: ProviderName) -> &dyn SocialProvider {
        match name {
            ProviderName::Google => self.google.as_ref(),
            ProviderName::GitHub => self.github.as_ref(),
        }
    }
}

/// Checks passwords for the use cases that ask for one.
#[derive(Clone)]
pub struct PasswordChecker {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl PasswordChecker {
    /// Needs the stored users and password hashing.
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { users, hasher }
    }

    /// The user behind an address and a password. An unknown address takes as long as a wrong
    /// password, and gives the same error.
    async fn check(&self, email: &Email, password: SecretString) -> Result<User, AppError> {
        let password = Password::parse(password).map_err(|_| invalid_credentials())?;
        let found = self.users.find_credentials(email).await?;
        let Some(Credentials {
            user,
            password_hash: Some(hash),
        }) = found
        else {
            self.hasher.hash(&password).await?;
            return Err(invalid_credentials());
        };
        if self.hasher.verify(&password, &hash).await? {
            Ok(user)
        } else {
            Err(invalid_credentials())
        }
    }
}

/// Checks codes for the use cases that accept one.
#[derive(Clone)]
pub struct CodeChecker {
    codes: Arc<dyn CodeRepository>,
    secrets: Arc<dyn SecretGenerator>,
    clock: Arc<dyn Clock>,
}

impl CodeChecker {
    /// Needs the stored codes, the way they are hashed and the time.
    pub fn new(
        codes: Arc<dyn CodeRepository>,
        secrets: Arc<dyn SecretGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            codes,
            secrets,
            clock,
        }
    }

    /// Uses up a code. Every call costs a try.
    async fn redeem(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code: &SecretString,
    ) -> Result<(), AppError> {
        let code_hash = self.secrets.digest(code);
        let stored = self
            .codes
            .take_attempt(email, purpose)
            .await?
            .ok_or_else(invalid_code)?;
        if stored.accepts(&code_hash, self.clock.now())
            && self.codes.consume(email, purpose, &code_hash).await?
        {
            Ok(())
        } else {
            Err(invalid_code())
        }
    }
}

/// Starts sessions for the use cases that sign somebody in.
#[derive(Clone)]
pub struct SessionStarter {
    sessions: Arc<dyn SessionRepository>,
    secrets: Arc<dyn SecretGenerator>,
    clock: Arc<dyn Clock>,
}

impl SessionStarter {
    /// Needs the stored sessions, a source of tokens and the time.
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        secrets: Arc<dyn SecretGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            sessions,
            secrets,
            clock,
        }
    }

    /// Signs `user` in with a new token, unless they are banned.
    async fn start(&self, user: &User) -> Result<NewSession, AppError> {
        let now = self.clock.now();
        if user.is_banned(now) {
            return Err(user_banned());
        }
        let token = self.secrets.new_token();
        let expires_at = Session::end_from(now);
        let id_hash = self.secrets.digest(&token);
        self.sessions
            .create(&Session {
                id_hash,
                user_id: user.id.clone(),
                expires_at,
            })
            .await?;
        Ok(NewSession { token, expires_at })
    }
}
