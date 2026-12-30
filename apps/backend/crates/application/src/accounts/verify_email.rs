//! Confirms an email address.

use std::sync::Arc;

use backend_domain::{
    accounts::{code::CodePurpose, email::Email, errors::invalid_code, ports::UserRepository},
    error::AppError,
};
use secrecy::SecretString;

use crate::accounts::CodeChecker;

/// Confirms the address of a new account.
pub struct VerifyEmail {
    users: Arc<dyn UserRepository>,
    codes: CodeChecker,
}

impl VerifyEmail {
    /// Needs the stored users and the code check.
    pub fn new(users: Arc<dyn UserRepository>, codes: CodeChecker) -> Self {
        Self { users, codes }
    }

    /// Confirms the address. It does not sign in.
    ///
    /// # Errors
    ///
    /// `INVALID_CODE` when the code does not work.
    pub async fn execute(&self, email: &str, code: &SecretString) -> Result<(), AppError> {
        let email = Email::parse(email)?;
        self.codes
            .redeem(&email, CodePurpose::VerifyEmail, code)
            .await?;
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or_else(invalid_code)?;
        self.users.mark_email_verified(&user.id).await
    }
}
