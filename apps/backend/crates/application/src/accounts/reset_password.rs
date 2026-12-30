//! Sets a new password with a code from an email.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        code::CodePurpose,
        email::Email,
        errors::invalid_code,
        password::Password,
        ports::{PasswordHasher, UserRepository},
    },
    error::AppError,
};
use secrecy::SecretString;

use crate::accounts::CodeChecker;

/// Replaces a forgotten password.
pub struct ResetPassword {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    codes: CodeChecker,
}

impl ResetPassword {
    /// Needs the stored users, password hashing and the code check.
    pub fn new(
        users: Arc<dyn UserRepository>,
        hasher: Arc<dyn PasswordHasher>,
        codes: CodeChecker,
    ) -> Self {
        Self {
            users,
            hasher,
            codes,
        }
    }

    /// Sets the password and ends every session of the user. The code also proves the address.
    ///
    /// # Errors
    ///
    /// `INVALID_PASSWORD` before the code is used, `INVALID_CODE` when it does not work.
    pub async fn execute(
        &self,
        email: &str,
        code: &SecretString,
        password: SecretString,
    ) -> Result<(), AppError> {
        let email = Email::parse(email)?;
        let password = Password::parse(password)?;
        self.codes
            .redeem(&email, CodePurpose::ResetPassword, code)
            .await?;
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or_else(invalid_code)?;
        let hash = self.hasher.hash(&password).await?;
        self.users.reset_password(&user.id, &hash).await
    }
}
