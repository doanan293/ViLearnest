//! Signs in with a code from an email.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        code::CodePurpose, email::Email, errors::invalid_code, ports::UserRepository,
        session::NewSession,
    },
    error::AppError,
};
use secrecy::SecretString;

use crate::accounts::{CodeChecker, SessionStarter};

/// Signs in with a code. It never creates an account.
pub struct SignInWithCode {
    users: Arc<dyn UserRepository>,
    codes: CodeChecker,
    sessions: SessionStarter,
}

impl SignInWithCode {
    /// Needs the stored users, the code check and new sessions.
    pub fn new(
        users: Arc<dyn UserRepository>,
        codes: CodeChecker,
        sessions: SessionStarter,
    ) -> Self {
        Self {
            users,
            codes,
            sessions,
        }
    }

    /// Signs in. The code also proves the address. If nobody proved it before, somebody else may
    /// have prepared the account, so its password and links are removed.
    ///
    /// # Errors
    ///
    /// `INVALID_CODE` when the code does not work, `USER_BANNED` for a banned user.
    pub async fn execute(&self, email: &str, code: &SecretString) -> Result<NewSession, AppError> {
        let email = Email::parse(email)?;
        self.codes.redeem(&email, CodePurpose::SignIn, code).await?;
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or_else(invalid_code)?;
        if !user.is_email_verified {
            self.users.claim(&user.id).await?;
        }
        self.sessions.start(&user).await
    }
}
