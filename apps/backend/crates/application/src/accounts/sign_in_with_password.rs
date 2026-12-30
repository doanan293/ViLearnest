//! Signs in with email and password.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        email::Email,
        errors::{email_not_verified, invalid_credentials},
        password::Password,
        ports::{Credentials, PasswordHasher, UserRepository},
        session::NewSession,
        user::User,
    },
    error::AppError,
};
use secrecy::SecretString;

use crate::accounts::SessionStarter;

/// Signs in with a password.
pub struct SignInWithPassword {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    sessions: SessionStarter,
}

impl SignInWithPassword {
    /// Needs the stored users, password hashing and new sessions.
    pub fn new(
        users: Arc<dyn UserRepository>,
        hasher: Arc<dyn PasswordHasher>,
        sessions: SessionStarter,
    ) -> Self {
        Self {
            users,
            hasher,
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
        let password = Password::parse(password).map_err(|_| invalid_credentials())?;
        let user = self
            .authenticate(&email, &password)
            .await?
            .ok_or_else(invalid_credentials)?;
        if !user.is_email_verified {
            return Err(email_not_verified());
        }
        self.sessions.start(&user).await
    }

    async fn authenticate(
        &self,
        email: &Email,
        password: &Password,
    ) -> Result<Option<User>, AppError> {
        let found = self.users.find_credentials(email).await?;
        let Some(Credentials {
            user,
            password_hash: Some(hash),
        }) = found
        else {
            self.hasher.hash(password).await?;
            return Ok(None);
        };
        Ok(self.hasher.verify(password, &hash).await?.then_some(user))
    }
}
