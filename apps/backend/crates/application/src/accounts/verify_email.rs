//! Confirms an email address.

use std::sync::Arc;

use backend_domain::{
    accounts::{code::CodePurpose, email::Email, ports::UserRepository},
    error::AppError,
};
use secrecy::SecretString;

use crate::accounts::{CodeChecker, PasswordChecker};

/// Confirms the address of a new account.
pub struct VerifyEmail {
    users: Arc<dyn UserRepository>,
    passwords: PasswordChecker,
    codes: CodeChecker,
}

impl VerifyEmail {
    /// Needs the stored users and the checks of passwords and codes.
    pub fn new(
        users: Arc<dyn UserRepository>,
        passwords: PasswordChecker,
        codes: CodeChecker,
    ) -> Self {
        Self {
            users,
            passwords,
            codes,
        }
    }

    /// Confirms the address. It does not sign in. The password shows that the person who got the
    /// mail is the one who signed up: otherwise somebody could prepare an account with the address of
    /// another person, and keep a password for it.
    ///
    /// # Errors
    ///
    /// `INVALID_CREDENTIALS`, which leaves the code as it is, or `INVALID_CODE`.
    pub async fn execute(
        &self,
        email: &str,
        code: &SecretString,
        password: SecretString,
    ) -> Result<(), AppError> {
        let email = Email::parse(email)?;
        let user = self.passwords.check(&email, password).await?;
        self.codes
            .redeem(&email, CodePurpose::VerifyEmail, code)
            .await?;
        self.users.mark_email_verified(&user.id).await
    }
}
