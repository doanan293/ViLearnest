//! Signs in with email and password.

use backend_domain::{
    accounts::{email::Email, errors::email_not_verified, session::NewSession},
    error::AppError,
};
use secrecy::SecretString;

use crate::accounts::{PasswordChecker, SessionStarter};

/// Signs in with a password.
pub struct SignInWithPassword {
    passwords: PasswordChecker,
    sessions: SessionStarter,
}

impl SignInWithPassword {
    /// Needs the password check and new sessions.
    #[must_use]
    pub fn new(passwords: PasswordChecker, sessions: SessionStarter) -> Self {
        Self {
            passwords,
            sessions,
        }
    }

    /// Signs in. An unknown address takes as long as a wrong password.
    ///
    /// # Errors
    ///
    /// `INVALID_CREDENTIALS`, or for the right password `EMAIL_NOT_VERIFIED` or `USER_BANNED`.
    pub async fn execute(
        &self,
        email: &str,
        password: SecretString,
    ) -> Result<NewSession, AppError> {
        let email = Email::parse(email)?;
        let user = self.passwords.check(&email, password).await?;
        if !user.is_email_verified {
            return Err(email_not_verified());
        }
        self.sessions.start(&user).await
    }
}
