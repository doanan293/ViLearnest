//! Tells the sign-up form whether an address is taken.

use std::sync::Arc;

use backend_domain::{
    accounts::{email::Email, ports::UserRepository},
    error::AppError,
};

/// Looks up an address.
pub struct CheckEmailExists {
    users: Arc<dyn UserRepository>,
}

impl CheckEmailExists {
    /// Needs the stored users.
    pub fn new(users: Arc<dyn UserRepository>) -> Self {
        Self { users }
    }

    /// Whether somebody has an account with this address.
    ///
    /// # Errors
    ///
    /// When the text is not an email address.
    pub async fn execute(&self, email: &str) -> Result<bool, AppError> {
        Ok(self
            .users
            .find_by_email(&Email::parse(email)?)
            .await?
            .is_some())
    }
}
